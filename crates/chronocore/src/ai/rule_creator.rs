//! Emergent time-laws — the world writes its own rules.
//!
//! This is the boldest idea in the design doc ("نظام يسمح للـ AI بإنشاء قوانين
//! جديدة، تخزين القوانين في قاعدة بيانات داخل اللعبة"). Rather than hard-coding
//! every interaction, we give the Director a small grammar of *conditions* and
//! *consequences* and let it compose brand-new laws at runtime, then store them
//! in a living rulebook. Because generation is seeded, a given playthrough's
//! laws are reproducible — but two players rarely meet the same world.

use crate::ai::player_model::PlayerStyle;
use crate::fractures::FractureType;
use crate::math::Rng;

/// The left-hand side of a law: *when does it fire?*
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// The player used any time ability.
    OnTimeAbility,
    /// The player killed an enemy.
    OnKill,
    /// The player stood still too long.
    OnLoiter,
    /// A groundhog loop wrapped.
    OnLoopWrap,
    /// The player entered a chaotic zone.
    OnEnterChaos,
}

/// The right-hand side: *what happens?*
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Consequence {
    /// Crack time near the player.
    SpawnFracture(FractureType),
    /// Drain some of the player's chrono-energy — time fights back.
    DrainEnergy(f32),
    /// Refund energy — a merciful law.
    GrantEnergy(f32),
    /// Nudge global time speed.
    ShiftGlobalSpeed(f32),
    /// Age every enemy on the map at once.
    AgeAllEnemies(f32),
}

/// One emergent law.
#[derive(Clone, Debug)]
pub struct TimeLaw {
    pub id: u32,
    pub condition: Condition,
    pub consequence: Consequence,
    /// Human-facing Arabic description, shown when the law is "discovered".
    pub description: String,
}

/// The living rulebook. Owns every law the world has invented this run.
#[derive(Clone, Debug, Default)]
pub struct RuleBook {
    pub laws: Vec<TimeLaw>,
    next_id: u32,
}

impl RuleBook {
    pub fn new() -> Self {
        Self::default()
    }

    /// All laws that fire on a given condition.
    pub fn laws_for(&self, condition: Condition) -> impl Iterator<Item = &TimeLaw> {
        self.laws.iter().filter(move |l| l.condition == condition)
    }

    fn contains(&self, condition: Condition, consequence: &Consequence) -> bool {
        self.laws
            .iter()
            .any(|l| l.condition == condition && &l.consequence == consequence)
    }
}

/// Invents laws in response to how the player is behaving.
#[derive(Clone, Debug)]
pub struct RuleCreator {
    rng: Rng,
}

impl RuleCreator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
        }
    }

    /// Maybe invent a new law appropriate to `style`, appending it to `book`.
    /// Returns the freshly-minted law (for a "New time-law discovered!" toast)
    /// or `None` if it declined / would duplicate an existing law.
    ///
    /// `pressure` (0..1) is how badly the Director wants to escalate — higher
    /// pressure makes creation more likely and harsher.
    pub fn maybe_create(
        &mut self,
        style: PlayerStyle,
        pressure: f32,
        book: &mut RuleBook,
    ) -> Option<TimeLaw> {
        if self.rng.f32() > pressure.clamp(0.0, 1.0) {
            return None;
        }

        let (condition, consequence) = self.compose(style, pressure);
        if book.contains(condition, &consequence) {
            return None;
        }

        let id = book.next_id;
        book.next_id += 1;
        let law = TimeLaw {
            id,
            condition,
            consequence,
            description: describe(condition, consequence),
        };
        book.laws.push(law.clone());
        Some(law)
    }

    /// Pick a condition/consequence pair biased by the player's style. An
    /// aggressive player gets punished for kills; a temporal player gets their
    /// own powers turned into liabilities; and so on.
    fn compose(&mut self, style: PlayerStyle, pressure: f32) -> (Condition, Consequence) {
        let condition = match style {
            PlayerStyle::Aggressive => Condition::OnKill,
            PlayerStyle::Stealth => Condition::OnLoiter,
            PlayerStyle::Temporal => Condition::OnTimeAbility,
            PlayerStyle::Balanced => {
                let picks = [
                    Condition::OnKill,
                    Condition::OnLoopWrap,
                    Condition::OnEnterChaos,
                ];
                picks[(self.rng.f32() * picks.len() as f32) as usize]
            }
        };

        let harsh = pressure > 0.5;
        let consequence = match (style, harsh) {
            (PlayerStyle::Aggressive, true) => Consequence::SpawnFracture(FractureType::Haste),
            (PlayerStyle::Aggressive, false) => Consequence::AgeAllEnemies(3.0),
            (PlayerStyle::Stealth, true) => Consequence::SpawnFracture(FractureType::Chaos),
            (PlayerStyle::Stealth, false) => Consequence::SpawnFracture(FractureType::Loop),
            (PlayerStyle::Temporal, true) => Consequence::DrainEnergy(20.0),
            (PlayerStyle::Temporal, false) => Consequence::ShiftGlobalSpeed(0.5),
            (PlayerStyle::Balanced, _) => {
                if self.rng.f32() < 0.5 {
                    Consequence::SpawnFracture(FractureType::Reverse)
                } else {
                    Consequence::GrantEnergy(10.0)
                }
            }
        };

        (condition, consequence)
    }
}

fn describe(condition: Condition, consequence: Consequence) -> String {
    let when = match condition {
        Condition::OnTimeAbility => "عند استخدام قدرة زمنية",
        Condition::OnKill => "عند قتل عدو",
        Condition::OnLoiter => "عند التوقف طويلاً",
        Condition::OnLoopWrap => "عند انغلاق حلقة زمنية",
        Condition::OnEnterChaos => "عند دخول منطقة فوضوية",
    };
    let then = match consequence {
        Consequence::SpawnFracture(k) => {
            return format!("{when}: يظهر كسر زمني ({}).", k.name_ar())
        }
        Consequence::DrainEnergy(v) => format!("يُستنزف {v:.0} من طاقتك"),
        Consequence::GrantEnergy(v) => format!("تكسب {v:.0} من الطاقة"),
        Consequence::ShiftGlobalSpeed(v) => format!("تتغيّر سرعة الزمن العام إلى {v:.2}x"),
        Consequence::AgeAllEnemies(v) => format!("يشيخ كل الأعداء {v:.0} ثوانٍ دفعة واحدة"),
    };
    format!("{when}: {then}.")
}
