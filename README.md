<div align="center">

# ⏳ الزمن المكسور · Broken Time

**لعبة تلاعب بالزمن مبنية على Rust — الزمن ليس خطاً، بل مادة تُشكّلها.**
*A time-bending action game built in Rust, where time is a material you shape.*

[![CI](https://github.com/ahmedgames1440-netizen/broken-time/actions/workflows/ci.yml/badge.svg)](https://github.com/ahmedgames1440-netizen/broken-time/actions/workflows/ci.yml)
[![Pages](https://github.com/ahmedgames1440-netizen/broken-time/actions/workflows/pages.yml/badge.svg)](https://github.com/ahmedgames1440-netizen/broken-time/actions/workflows/pages.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-cyan.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/core-Rust%20·%20zero--deps-orange.svg)](crates/chronocore)

### ▶ **[العب الآن في المتصفح — Play in your browser](https://ahmedgames1440-netizen.github.io/broken-time/)**

</div>

---

## الفكرة · The idea

في مدينة انكسر فيها الزمن، أنت **وكيل زمني** يملك القدرة على تجميد الزمن وعكسه وحبس أعدائه
في حلقات لا نهائية واسترجاع آخر لحظاته. لكن العالم ليس ساكناً: **ذكاء اصطناعي (المدير)** يراقب
أسلوب لعبك ويعيد تشكيل قوانين الزمن ضدّك — بل ويخترع قوانين جديدة لم يبرمجها أحد.

> You are a **chrono-agent** in a city where time itself has fractured. Freeze it, reverse it,
> trap enemies in loops, rewind your own mistakes — while an **AI Director** studies how you
> play and rewrites the laws of time to counter you.

---

## ✦ ماذا يميّزها · What makes it special

| النظام | الوصف |
|---|---|
| 🕰️ **حقل الزمن المحلي** | لكل نقطة في العالم *تدفّق زمني خاص* = المحرك العام ⊕ المناطق ⊕ الكسور. عدوّان متجاوران قد يعيشان بسرعتين مختلفتين. |
| ⏪ **استرجاع حقيقي** | مخزن حلقي للّقطات — استرجع آخر ٤ ثوانٍ فعلياً، لا مجرد "خدعة". |
| 🧠 **ذكاء يعيد كتابة القوانين** | المدير يصنّف أسلوبك (هجومي/متخفٍّ/زمنيّ) ويولّد **قوانين زمنية جديدة** ويخزّنها في كتاب قوانين حيّ. |
| 👴 **أعداء يشيخون** | الأعداء يتأثرون بالزمن المحلي: يتجمّدون، يتسارعون حتى يموتون هرماً، أو يعودون أطفالاً في الزمن المعكوس. |
| ⚡ **طاقة زمنية** | كل قدرة تكلّف طاقة تتجدد — إدارة مورد، لا زرّ فوز. |
| 🎯 **حتمية كاملة** | النواة حتمية بالكامل (RNG مبذور خاص)، فالاسترجاع يعيد نفس ما رأيته تماماً — ويجعلها قابلة للاختبار بلا GPU. |

---

## 🎮 القدرات · Abilities

| المفتاح | القدرة | الأثر |
|:--:|---|---|
| `SPACE` | 🧊 تجميد الزمن | يوقف الزمن للجميع مؤقتاً |
| `Q` | 🗡️ قتل عكسي | يعكس الزمن ويمحو الأعداء القريبين من الوجود |
| `E` | 🌀 فخ الحلقة | يحبس منطقة في حلقة زمنية |
| `SHIFT` | 🐢 زمن الرصاصة | إبطاء شديد للعالم بينما تتحرك أنت |
| `F` | ⏳ إزاحة العمر | صغير = أسرع وأهشّ · كبير = أبطأ وأقوى طاقةً |
| `R` (استمرار) | ⏪ استرجاع | يعيد الزمن للخلف من مخزن اللقطات |
| `WASD` / الأسهم | — | الحركة (وأزرار اللمس على الجوال) |

---

## 🏗️ المعمارية · Architecture

المبدأ الأساسي: **فصل عقل اللعبة عن عرضها.** كل الحقيقة تعيش في نواة Rust خالصة، حتمية،
بلا اعتماديات وبلا GPU — والواجهات (Bevy للسطح، JavaScript للويب) مجرد *راسمين* لما تحسبه النواة.

```
                 input ──▶ ┌──────────────┐ ──▶ snapshot (render / rewind)
                          │  SimWorld    │
                          └──────┬───────┘
                                 │ لكل كيان: "كم سرعة الزمن هنا؟"
                          ┌──────▼───────┐
                          │  TimeField   │ = TimeEngine ⊕ Zones ⊕ Fractures
                          └──────────────┘
```

```
broken-time/
├─ crates/
│  ├─ chronocore/          ← 🧠 نواة المحاكاة (Rust خالص، صفر اعتماديات، مُختبَرة)
│  │  ├─ src/
│  │  │  ├─ time_engine.rs     محرك الزمن العام
│  │  │  ├─ zones.rs           المناطق الزمنية (مستقرة/مكسورة/فوضوية)
│  │  │  ├─ fractures.rs       الكسور الزمنية (عكس/تجميد/حلقة/فوضى/إبطاء/تسارع)
│  │  │  ├─ field.rs           دمج تدفّق الزمن المحلي عند أي نقطة
│  │  │  ├─ enemies.rs         أعداء يتأثرون بالزمن
│  │  │  ├─ player.rs          اللاعب + طاقة الزمن
│  │  │  ├─ abilities.rs       القدرات الزمنية
│  │  │  ├─ rewind.rs          مخزن اللقطات الحلقي (استرجاع حقيقي)
│  │  │  ├─ ai/
│  │  │  │  ├─ player_model.rs   نموذج يتعلّم أسلوب اللاعب
│  │  │  │  ├─ world_ai.rs       المدير الذكي
│  │  │  │  └─ rule_creator.rs   مولّد القوانين الزمنية الناشئة
│  │  │  └─ world.rs           SimWorld — يربط كل شيء
│  │  └─ tests/               25 اختباراً (محرك/ذكاء/محاكاة كاملة + حتمية)
│  └─ broken-time-bevy/       ← 🖥️ واجهة Bevy (رسم + إدخال)، تعتمد على chronocore
├─ docs/                      ← 🌐 نسخة الويب القابلة للّعب (GitHub Pages)
├─ config/                    ← ملفات ضبط TOML (زمن/عالم/ذكاء)
└─ .github/workflows/         ← CI (اختبارات) + نشر Pages
```

---

## 🚀 التشغيل · Getting started

### النواة + الاختبارات (سريع، بلا GPU)
```bash
cargo test -p chronocore        # يشغّل كامل منطق اللعبة headless في أقل من ثانية
cargo doc  -p chronocore --open # توثيق المعمارية
```
> على ويندوز بدون أدوات MSVC للـC++، استخدم سلسلة GNU المكتفية ذاتياً:
> `rustup toolchain install stable-x86_64-pc-windows-gnu` ثم
> `cargo +stable-x86_64-pc-windows-gnu test -p chronocore`.

### واجهة Bevy (سطح المكتب، تحتاج GPU)
```bash
cargo run -p broken-time-bevy --release
```

### نسخة الويب محلياً
```bash
npx serve docs      # ثم افتح الرابط الظاهر
```

---

## 🗺️ خريطة الطريق · Roadmap

- [x] **المرحلة 1** — نواة الزمن (سرعة/اتجاه/تجميد/تكرار) + ECS منطقي حتمي
- [x] **المرحلة 2** — العالم والمناطق والكسور الزمنية + حقل الزمن المحلي
- [x] **المرحلة 3** — الذكاء الزمني (نموذج اللاعب + المدير + مولّد القوانين)
- [x] **المرحلة 4 (نواة)** — القدرات، الأعداء المتأثرون بالزمن، الاسترجاع، الطاقة
- [x] نسخة ويب قابلة للّعب فوراً + CI + نشر آلي
- [ ] ربط فيزياء Rapier في واجهة Bevy
- [ ] قصة ديناميكية ونظام مهام متغيّر النهايات
- [ ] حفظ كتاب القوانين بين الجلسات + أطوار (Endless / Story)
- [ ] صوت وموسيقى تفاعلية مع حالة الزمن

---

## 🙌 نبذة

بُذرة الفكرة والتصميم من **أحمد**. وُسِّعت النواة الأصلية إلى معمارية حتمية مفصولة عن العرض،
مع أفكار جديدة: حقل الزمن المحلي، الاسترجاع الحقيقي، طاقة الزمن، القوانين الناشئة، ونسخة ويب
قابلة للّعب. مبنيّة بـ Rust 🦀.

<div align="center"><sub>MIT © 2026 · صُنعت لتكسر الزمن.</sub></div>
