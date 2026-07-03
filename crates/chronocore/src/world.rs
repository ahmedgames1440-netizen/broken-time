//! `SimWorld` — the deterministic heart that stitches every subsystem together.
//!
//! One call, [`SimWorld::step`], advances the entire game by `real_dt` seconds:
//! it drives the engine, samples the time field per-entity, moves enemies, runs
//! the Director, resolves combat, applies emergent laws, and records a rewind
//! snapshot. The Bevy front-end and the web demo are both just *renderers* of
//! this world; all the truth lives here, and it runs headless in tests.

use crate::abilities::{apply_to_engine, Ability, AbilityKind};
use crate::ai::player_model::PlayerBehaviorModel;
use crate::ai::rule_creator::{Condition, Consequence, RuleBook};
use crate::ai::world_ai::{Directive, WorldAI};
use crate::config::Config;
use crate::enemies::Enemy;
use crate::field::{self, LocalTime};
use crate::fractures::{FractureType, TimeFracture};
use crate::math::{Rng, Vec2};
use crate::player::Player;
use crate::rewind::RewindBuffer;
use crate::time_engine::TimeEngine;
use crate::zones::{TimeZone, TimeZoneType};

/// Everything a frame of input can ask the world to do.
#[derive(Clone, Debug, Default)]
pub struct PlayerInput {
    /// Desired movement direction (need not be normalized).
    pub move_dir: Vec2,
    /// Abilities the player pressed this frame.
    pub abilities: Vec<AbilityKind>,
    /// Holding the rewind key streams history back.
    pub rewind_held: bool,
}

/// A cheap, restorable snapshot of the mutable world — the unit of rewind.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub fractures: Vec<TimeFracture>,
    pub engine: TimeEngine,
}

pub struct SimWorld {
    pub config: Config,
    pub engine: TimeEngine,
    pub player: Player,
    pub abilities: Vec<Ability>,
    pub enemies: Vec<Enemy>,
    pub zones: Vec<TimeZone>,
    pub fractures: Vec<TimeFracture>,

    pub model: PlayerBehaviorModel,
    pub director: WorldAI,
    pub rulebook: RuleBook,

    rng: Rng,
    rewind: RewindBuffer<Snapshot>,

    /// Rolling on-screen log of what the world is doing.
    pub log: Vec<String>,
    /// Total real seconds simulated.
    pub elapsed: f32,
    /// Kills this run — feeds the Director and emergent laws.
    pub kills: u32,
    /// Real seconds the player has stood still (loiter detection).
    loiter: f32,
}

impl SimWorld {
    pub fn new(config: Config) -> Self {
        let mut world = Self {
            config,
            engine: TimeEngine::default(),
            player: Player::default(),
            abilities: vec![
                Ability::new(AbilityKind::FreezeTime),
                Ability::new(AbilityKind::ReverseKill),
                Ability::new(AbilityKind::LoopTrap),
                Ability::new(AbilityKind::Bullet),
                Ability::new(AbilityKind::AgeShift),
                Ability::new(AbilityKind::Rewind),
            ],
            enemies: Vec::new(),
            zones: Vec::new(),
            fractures: Vec::new(),
            model: PlayerBehaviorModel::new(config.world_half_extent),
            director: WorldAI::new(config.seed),
            rulebook: RuleBook::new(),
            rng: Rng::new(config.seed),
            rewind: RewindBuffer::new(config.rewind_history_secs, config.rewind_sample_interval),
            log: Vec::new(),
            elapsed: 0.0,
            kills: 0,
            loiter: 0.0,
        };
        world.seed_world();
        world
    }

    /// Lay down a starter set of zones so the map has character from frame one.
    fn seed_world(&mut self) {
        let e = self.config.world_half_extent;
        self.zones
            .push(TimeZone::new(TimeZoneType::Stable, Vec2::ZERO, 7.0));
        self.zones.push(TimeZone::new(
            TimeZoneType::Broken,
            Vec2::new(e * 0.5, e * 0.5),
            8.0,
        ));
        self.zones.push(TimeZone::new(
            TimeZoneType::Chaotic,
            Vec2::new(-e * 0.55, -e * 0.4),
            7.0,
        ));
    }

    fn ability(&mut self, kind: AbilityKind) -> Option<&mut Ability> {
        self.abilities.iter_mut().find(|a| a.kind == kind)
    }

    pub fn ability_ref(&self, kind: AbilityKind) -> Option<&Ability> {
        self.abilities.iter().find(|a| a.kind == kind)
    }

    /// Spawn an enemy at the world edge, heading in.
    pub fn spawn_enemy(&mut self, position: Vec2) {
        self.enemies.push(Enemy::new(position, 3.0));
    }

    fn log_line(&mut self, msg: impl Into<String>) {
        self.log.push(msg.into());
        // Keep the log bounded — it's a HUD ticker, not a journal.
        let overflow = self.log.len().saturating_sub(50);
        if overflow > 0 {
            self.log.drain(0..overflow);
        }
    }

    /// The one true update. Advance the whole simulation by `real_dt` seconds.
    pub fn step(&mut self, real_dt: f32, input: &PlayerInput) {
        self.elapsed += real_dt;

        // 0) Rewind short-circuits normal simulation — you're un-living time.
        if input.rewind_held {
            if let Some(a) = self.ability(AbilityKind::Rewind) {
                if a.is_ready() || a.cooldown_left < a.kind.cooldown() {
                    // Rewinding costs energy per second; stops when you're broke.
                    let cost = AbilityKind::Rewind.cost() * real_dt;
                    if self.player.try_spend(cost) {
                        self.apply_rewind();
                        // Cooldowns still tick during rewind.
                        for ab in &mut self.abilities {
                            ab.tick(real_dt);
                        }
                        return;
                    }
                }
            }
        }

        // 1) Global clocks.
        self.engine.update(real_dt);
        if self.engine.loop_wrapped() {
            self.log_line("🔁 حلقة زمنية انغلقت — عاد الزمن إلى نقطته.");
            self.fire_laws(Condition::OnLoopWrap);
        }

        // 2) Player: energy + cooldowns regen in real time.
        self.player.regen(real_dt);
        for ab in &mut self.abilities {
            ab.tick(real_dt);
        }

        // 3) Player intent.
        self.handle_movement(real_dt, input);
        let requested: Vec<AbilityKind> = input.abilities.clone();
        for kind in requested {
            self.try_use_ability(kind);
        }

        // 4) Move enemies by their *local* time and resolve contact damage.
        self.update_enemies(real_dt);

        // 5) Age out dead fractures.
        self.fractures.retain_mut(|f| f.tick(real_dt));

        // 6) The Director watches and reshapes.
        self.model.observe(self.player.position, real_dt);
        let mut directives = Vec::new();
        self.director
            .think(&self.model, &mut self.rulebook, real_dt, &mut directives);
        self.apply_directives(directives);

        // 7) Loiter law hook.
        if self.player.velocity.length() < 0.05 {
            self.loiter += real_dt;
            if self.loiter > 3.0 {
                self.loiter = 0.0;
                self.fire_laws(Condition::OnLoiter);
            }
        } else {
            self.loiter = 0.0;
        }

        // 8) Remember this instant so we can undo it later.
        let snap = self.snapshot();
        self.rewind.record(real_dt, || snap);
    }

    fn handle_movement(&mut self, real_dt: f32, input: &PlayerInput) {
        // The player moves in real time (you are the anchor time bends around),
        // but the *local* field still nudges your feel of speed.
        let local = self.sample_at(self.player.position);
        let world_feel = if local.frozen {
            0.35
        } else {
            local.rate.abs().max(0.35)
        };
        let dir = input.move_dir.normalized();
        self.player.velocity = dir * (self.player.speed * world_feel.min(1.5));
        self.player.position = self.player.position + self.player.velocity * real_dt;

        // Keep the player inside the square playfield.
        let e = self.config.world_half_extent;
        self.player.position.x = self.player.position.x.clamp(-e, e);
        self.player.position.y = self.player.position.y.clamp(-e, e);
    }

    fn try_use_ability(&mut self, kind: AbilityKind) {
        // Ready + affordable?
        let ready = self
            .ability_ref(kind)
            .map(|a| a.is_ready())
            .unwrap_or(false);
        if !ready {
            return;
        }
        if !self.player.try_spend(kind.cost()) {
            self.log_line(format!("⚡ طاقة غير كافية لـ{}.", kind.name_ar()));
            return;
        }
        if let Some(a) = self.ability(kind) {
            a.trigger_cooldown();
        }

        // Engine-level effect (freeze/reverse/loop/bullet).
        apply_to_engine(kind, &mut self.engine);

        // World-level effects.
        match kind {
            AbilityKind::ReverseKill => {
                self.reverse_kill();
                self.model.record_time_ability();
            }
            AbilityKind::LoopTrap => {
                let p = self.player.position;
                self.fractures
                    .push(TimeFracture::new(FractureType::Loop, p, 5.0, 0.9));
                self.model.record_time_ability();
            }
            AbilityKind::AgeShift => {
                self.age_shift();
                self.model.record_time_ability();
            }
            AbilityKind::FreezeTime | AbilityKind::Bullet => {
                self.model.record_time_ability();
            }
            AbilityKind::Rewind => { /* handled by rewind_held path */ }
        }

        self.log_line(format!("✦ {}", kind.name_ar()));
        self.fire_laws(Condition::OnTimeAbility);
    }

    fn reverse_kill(&mut self) {
        let center = self.player.position;
        let r = self.config.reverse_kill_radius;
        let mut killed = 0;
        for enemy in &mut self.enemies {
            if enemy.is_alive() && enemy.position.distance(center) <= r {
                enemy.state = crate::enemies::EnemyState::Dead;
                killed += 1;
            }
        }
        if killed > 0 {
            self.kills += killed;
            self.director.escalate(0.08 * killed as f32);
            self.log_line(format!("🗡️ قتل عكسي: أزيل {killed} من الأعداء من الزمن."));
            for _ in 0..killed {
                self.fire_laws(Condition::OnKill);
            }
        }
    }

    fn age_shift(&mut self) {
        // Toggle between youthful (fast, fragile) and elder (slow, tough).
        if self.player.apparent_age < 40.0 {
            self.player.apparent_age = 60.0;
            self.player.speed = 4.0;
            self.player.max_energy = 130.0;
            self.log_line("👴 إزاحة العمر: صرت أكبر — أبطأ لكن أقوى طاقةً.");
        } else {
            self.player.apparent_age = 22.0;
            self.player.speed = 7.5;
            self.player.max_energy = 90.0;
            self.log_line("🧒 إزاحة العمر: صرت أصغر — أسرع لكن أهشّ.");
        }
    }

    fn update_enemies(&mut self, real_dt: f32) {
        let target = self.player.position;
        let contact = self.config.enemy_contact_radius;
        let mut damage = 0.0f32;

        for i in 0..self.enemies.len() {
            let pos = self.enemies[i].position;
            let local = self.sample_at(pos);
            self.enemies[i].step(local, real_dt, target);

            if self.enemies[i].is_alive() && self.enemies[i].position.distance(target) <= contact {
                // Contact damage scales with the enemy's own local time.
                damage += self.config.enemy_dps * real_dt * local.rate.abs().max(0.2);
            }
        }

        // Clear the dead (aged out / un-born by reverse time).
        let before = self.enemies.len();
        self.enemies.retain(|e| e.is_alive());
        let natural_deaths = before - self.enemies.len();
        if natural_deaths > 0 {
            self.kills += natural_deaths as u32;
        }

        if damage > 0.0 {
            self.player.health = (self.player.health - damage).max(0.0);
            self.director.relieve(0.05);
        }
    }

    /// Execute the Director's directives against the world.
    fn apply_directives(&mut self, directives: Vec<Directive>) {
        for d in directives {
            match d {
                Directive::SpawnZone {
                    kind,
                    position,
                    radius,
                } => {
                    self.zones.push(TimeZone::new(kind, position, radius));
                    // Don't let zones pile up forever.
                    if self.zones.len() > 12 {
                        self.zones.remove(0);
                    }
                }
                Directive::SpawnFracture {
                    kind,
                    position,
                    radius,
                    intensity,
                } => {
                    self.fractures
                        .push(TimeFracture::new(kind, position, radius, intensity));
                }
                Directive::Announce(msg) => self.log_line(msg),
            }
        }
    }

    /// Fire every emergent law bound to `condition`.
    fn fire_laws(&mut self, condition: Condition) {
        // Collect first to avoid borrowing the rulebook while mutating self.
        let consequences: Vec<Consequence> = self
            .rulebook
            .laws_for(condition)
            .map(|l| l.consequence)
            .collect();

        for c in consequences {
            match c {
                Consequence::SpawnFracture(kind) => {
                    let p = self.model.favourite_spot();
                    self.fractures.push(TimeFracture::new(kind, p, 4.0, 0.85));
                }
                Consequence::DrainEnergy(v) => {
                    self.player.energy = (self.player.energy - v).max(0.0);
                }
                Consequence::GrantEnergy(v) => {
                    self.player.energy = (self.player.energy + v).min(self.player.max_energy);
                }
                Consequence::ShiftGlobalSpeed(v) => self.engine.set_speed(v),
                Consequence::AgeAllEnemies(v) => {
                    for e in &mut self.enemies {
                        e.age += v;
                    }
                }
            }
        }
    }

    /// Sample the resolved flow of time at `point`.
    pub fn sample_at(&self, point: Vec2) -> LocalTime {
        // Clone the RNG so sampling is a read-only operation from the caller's
        // perspective yet still deterministic per-frame.
        let mut rng = self.rng.clone();
        field::sample(point, &self.engine, &self.zones, &self.fractures, &mut rng)
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            player: self.player.clone(),
            enemies: self.enemies.clone(),
            fractures: self.fractures.clone(),
            engine: self.engine.clone(),
        }
    }

    fn restore(&mut self, snap: Snapshot) {
        self.player = snap.player;
        self.enemies = snap.enemies;
        self.fractures = snap.fractures;
        self.engine = snap.engine;
    }

    /// Consume recorded history to visibly step time backward.
    fn apply_rewind(&mut self) {
        if let Some(snap) = self.rewind.rewind_one() {
            self.restore(snap);
        } else {
            self.log_line("⏳ لا مزيد من الماضي لاسترجاعه.");
        }
    }

    pub fn is_game_over(&self) -> bool {
        !self.player.is_alive()
    }
}
