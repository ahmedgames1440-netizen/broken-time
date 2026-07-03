/* ============================================================================
 * الزمن المكسور — Broken Time  (playable web demo)
 * A faithful JavaScript port of the `chronocore` simulation: a world where time
 * is a material. Global time engine ⊕ zones ⊕ fractures resolve into a LOCAL
 * flow of time sampled per-entity, an AI Director profiles your style and
 * rewrites the world, and you can freeze / reverse / loop / rewind time.
 * No frameworks — just Canvas2D and a fixed-step deterministic simulation.
 * ==========================================================================*/
'use strict';

/* ------------------------------ math + rng ------------------------------ */
const TAU = Math.PI * 2;
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const lerp = (a, b, t) => a + (b - a) * clamp(t, 0, 1);
const dist = (ax, ay, bx, by) => Math.hypot(ax - bx, ay - by);
const rand = (a, b) => a + Math.random() * (b - a);
/** '#rrggbb' + alpha → 'rgba(r,g,b,a)'. */
function hexA(hex, a) {
  const n = parseInt(hex.slice(1), 16);
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${a})`;
}

/* ------------------------------- config -------------------------------- */
const CFG = {
  worldExtent: 42,          // half-width of the square arena, in world units
  pxPerUnit: 15,            // rendering scale
  enemyContact: 1.3,
  enemyDps: 16,
  reverseKillRadius: 6.5,
  rewindSeconds: 4.5,
  energyRegen: 13,
};

/* ============================= TIME ENGINE ============================== */
class TimeEngine {
  constructor() {
    this.speed = 1;               // 0..8
    this.dir = 1;                 // +1 forward, -1 backward
    this.frozen = false;
    this.loopEnabled = false;
    this.loopDur = 5;
    this.loopTimer = 0;
    this.loopJustWrapped = false;
    // "reverse" and "bullet" are timed states triggered by abilities
    this.reverseTimer = 0;
    this.bulletTimer = 0;
    this.freezeTimer = 0;
  }
  effectiveDelta(dt) { return this.frozen ? 0 : dt * this.speed * this.dir; }
  update(dt) {
    this.loopJustWrapped = false;
    // timed ability states decay in REAL time
    if (this.reverseTimer > 0) { this.reverseTimer -= dt; if (this.reverseTimer <= 0) this.dir = 1; }
    if (this.bulletTimer > 0)  { this.bulletTimer  -= dt; if (this.bulletTimer  <= 0) this.speed = 1; }
    if (this.freezeTimer > 0)  { this.freezeTimer  -= dt; if (this.freezeTimer  <= 0) this.frozen = false; }
    if (this.frozen || !this.loopEnabled) return;
    this.loopTimer += dt;
    if (this.loopTimer >= this.loopDur) { this.loopTimer -= this.loopDur; this.loopJustWrapped = true; }
  }
  loopProgress() { return this.loopEnabled ? clamp(this.loopTimer / this.loopDur, 0, 1) : 0; }
}

/* =========================== ZONES & FRACTURES ========================= */
const ZONE = { STABLE: 'stable', BROKEN: 'broken', CHAOTIC: 'chaotic' };
const ZONE_AR = { stable: 'مستقرة', broken: 'مكسورة', chaotic: 'فوضوية' };

class Zone {
  constructor(kind, x, y, r) { this.kind = kind; this.x = x; this.y = y; this.r = r; }
  influence(x, y) { const d = dist(this.x, this.y, x, y); return d >= this.r ? 0 : 1 - d / this.r; }
  targetSpeed() {
    if (this.kind === ZONE.STABLE) return 1;
    if (this.kind === ZONE.BROKEN) return 0.5;
    return rand(0, 4); // chaotic
  }
}

const FR = { REVERSE:'reverse', FREEZE:'freeze', LOOP:'loop', CHAOS:'chaos', SLOW:'slow', HASTE:'haste' };
const FR_AR = { reverse:'عكس', freeze:'تجميد', loop:'حلقة', chaos:'فوضى', slow:'إبطاء', haste:'تسارع' };
const FR_COLOR = { reverse:'#9a6bff', freeze:'#4fe0ff', loop:'#3ce0a0', chaos:'#ff4d8d', slow:'#7b9bff', haste:'#ffb347' };
const FR_TTL = { reverse:4, freeze:3, loop:8, chaos:6, slow:5, haste:5 };

class Fracture {
  constructor(kind, x, y, r, intensity) {
    this.kind = kind; this.x = x; this.y = y; this.r = r;
    this.intensity = clamp(intensity, 0, 1); this.ttl = FR_TTL[kind]; this.age = 0;
  }
  influence(x, y) { const d = dist(this.x, this.y, x, y); if (d >= this.r) return 0; const t = 1 - d / this.r; return this.intensity * t * t; }
  targetSpeed() {
    switch (this.kind) {
      case FR.REVERSE: return 1; case FR.FREEZE: return 0; case FR.LOOP: return 1;
      case FR.CHAOS: return rand(0, 4); case FR.SLOW: return 0.25; case FR.HASTE: return 3;
    }
  }
  tick(dt) { this.age += dt; this.ttl -= dt; return this.ttl > 0; }
}

/* Resolve the LOCAL flow of time at a point: global ⊕ zones ⊕ fractures. */
function sampleField(x, y, eng, zones, fractures) {
  let speed = eng.frozen ? 0 : eng.speed;
  let dir = eng.dir, frozen = eng.frozen, looping = eng.loopEnabled;
  for (const z of zones) { const w = z.influence(x, y); if (w > 0) speed = lerp(speed, z.targetSpeed(), w); }
  let best = null, bestW = 0;
  for (const f of fractures) { const w = f.influence(x, y); if (w > bestW) { bestW = w; best = f; } }
  if (best) {
    speed = lerp(speed, best.targetSpeed(), bestW);
    if (best.kind === FR.REVERSE) dir = -1;
    else if (best.kind === FR.FREEZE) { frozen = true; speed = 0; }
    else if (best.kind === FR.LOOP) looping = true;
  }
  const rate = frozen ? 0 : speed * dir;
  return { rate, dir, frozen: frozen || Math.abs(speed) < 1e-4, looping };
}

/* ============================== ENTITIES =============================== */
class Player {
  constructor() {
    this.x = 0; this.y = 0; this.vx = 0; this.vy = 0;
    this.speed = 7; this.health = 100; this.maxHealth = 100;
    this.energy = 100; this.maxEnergy = 100;
    this.age = 25; this.face = 0;
  }
  energyFrac() { return clamp(this.energy / this.maxEnergy, 0, 1); }
  trySpend(c) { if (this.energy + 1e-4 >= c) { this.energy -= c; return true; } return false; }
}

class Enemy {
  constructor(x, y, kind = 'chaser') {
    this.x = x; this.y = y; this.age = rand(6, 16); this.lifespan = 60;
    this.baseSpeed = kind === 'brute' ? 2.0 : 3.4; this.kind = kind;
    this.state = 'alive'; this.hp = kind === 'brute' ? 2 : 1; this.wob = rand(0, TAU);
  }
  alive() { return this.state !== 'dead'; }
  step(local, dt, tx, ty) {
    if (this.state === 'dead') return;
    if (local.frozen) { this.state = 'frozen'; return; }
    this.state = 'alive';
    const gdt = local.rate * dt;            // signed game-seconds
    this.age += gdt;
    if (this.age <= 0 || this.age >= this.lifespan) { this.state = 'dead'; return; }
    this.wob += dt * 3;
    const dx = tx - this.x, dy = ty - this.y, len = Math.hypot(dx, dy) || 1;
    const step = this.baseSpeed * Math.abs(gdt);
    this.x += (dx / len) * step; this.y += (dy / len) * step;
  }
  ageFrac() { return clamp(this.age / this.lifespan, 0, 1); }
}

/* ========================= AI: player model =========================== */
const STYLE = { AGGR:'aggressive', STEALTH:'stealth', TEMPORAL:'temporal', BALANCED:'balanced' };
const STYLE_AR = { aggressive:'هجومي', stealth:'متخفٍّ', temporal:'زمنيّ', balanced:'متوازن' };

class PlayerModel {
  constructor(extent) {
    this.aRec = 0; this.sRec = 0; this.tRec = 0; this.extent = extent;
    this.heat = Array.from({ length: 4 }, () => [0, 0, 0, 0]);
  }
  recordAggressive() { this.aRec += 1; }
  recordStealth() { this.sRec += 1; }
  recordTemporal() { this.tRec += 1; }
  observe(px, py, dt, moving) {
    const decay = Math.pow(0.5, dt / 5);
    this.aRec *= decay; this.sRec *= decay; this.tRec *= decay;
    if (!moving) this.sRec += dt * 0.4;         // hiding/lurking reads as stealth
    const gx = clamp(((px + this.extent) / (2 * this.extent)) * 4 | 0, 0, 3);
    const gy = clamp(((py + this.extent) / (2 * this.extent)) * 4 | 0, 0, 3);
    this.heat[gy][gx] += dt;
  }
  style() {
    const a = this.aRec, s = this.sRec, t = this.tRec, m = Math.max(a, s, t);
    if (m < 0.6) return STYLE.BALANCED;
    if (a >= s && a >= t) return STYLE.AGGR;
    if (s >= a && s >= t) return STYLE.STEALTH;
    return STYLE.TEMPORAL;
  }
  favouriteSpot() {
    let bx = 0, by = 0, bv = -1;
    for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) if (this.heat[y][x] > bv) { bv = this.heat[y][x]; bx = x; by = y; }
    const cell = (2 * this.extent) / 4;
    return { x: -this.extent + cell * (bx + 0.5), y: -this.extent + cell * (by + 0.5) };
  }
}

/* ===================== AI: emergent time-laws ========================= */
const COND = { ABILITY:'ability', KILL:'kill', LOITER:'loiter', LOOP:'loop', CHAOS:'chaos' };
const COND_AR = { ability:'عند استخدام قدرة زمنية', kill:'عند قتل عدو', loiter:'عند التوقّف طويلاً', loop:'عند انغلاق حلقة', chaos:'عند دخول الفوضى' };

class RuleBook {
  constructor() { this.laws = []; this._id = 0; }
  forCond(c) { return this.laws.filter(l => l.cond === c); }
  has(c, k) { return this.laws.some(l => l.cond === c && l.cons.k === k && l.cons.frac === (k === 'frac' ? undefined : l.cons.frac)); }
  create(style, pressure) {
    if (Math.random() > clamp(pressure, 0, 1)) return null;
    const cond = { aggressive: COND.KILL, stealth: COND.LOITER, temporal: COND.ABILITY,
      balanced: [COND.KILL, COND.LOOP, COND.CHAOS][Math.random() * 3 | 0] }[style];
    const harsh = pressure > 0.5;
    let cons;
    if (style === STYLE.AGGR) cons = harsh ? { k: 'frac', frac: FR.HASTE } : { k: 'ageAll', v: 3 };
    else if (style === STYLE.STEALTH) cons = harsh ? { k: 'frac', frac: FR.CHAOS } : { k: 'frac', frac: FR.LOOP };
    else if (style === STYLE.TEMPORAL) cons = harsh ? { k: 'drain', v: 18 } : { k: 'globalSpeed', v: 0.5 };
    else cons = Math.random() < 0.5 ? { k: 'frac', frac: FR.REVERSE } : { k: 'grant', v: 12 };
    // avoid exact duplicates
    if (this.laws.some(l => l.cond === cond && JSON.stringify(l.cons) === JSON.stringify(cons))) return null;
    const law = { id: this._id++, cond, cons, text: describeLaw(cond, cons) };
    this.laws.push(law); return law;
  }
}
function describeLaw(cond, cons) {
  const when = COND_AR[cond];
  if (cons.k === 'frac') return `${when}: يظهر كسر زمني (${FR_AR[cons.frac]}).`;
  if (cons.k === 'drain') return `${when}: يُستنزف ${cons.v} من طاقتك.`;
  if (cons.k === 'grant') return `${when}: تكسب ${cons.v} طاقة.`;
  if (cons.k === 'globalSpeed') return `${when}: تتغيّر سرعة الزمن العام إلى ${cons.v}×.`;
  if (cons.k === 'ageAll') return `${when}: يشيخ كل الأعداء ${cons.v} ثوانٍ دفعة.`;
  return when;
}

/* ========================= AI: the Director =========================== */
class Director {
  constructor() { this.pressure = 0; this.interval = 4; this.timer = 0; this.lastStyle = null; }
  think(model, book, dt, out) {
    this.pressure = Math.min(1, this.pressure + 0.03 * dt);
    this.timer += dt;
    if (this.timer < this.interval) return;
    this.timer = 0;
    const style = model.style(), spot = model.favouriteSpot();
    if (this.lastStyle !== style) {
      this.lastStyle = style;
      out.push({ t: 'say', msg: `🤖 المدير: رصدتُ أسلوباً ${STYLE_AR[style]} — سأعيد تشكيل الزمن.` });
    }
    if (style === STYLE.AGGR) out.push({ t: 'zone', kind: ZONE.BROKEN, x: spot.x, y: spot.y, r: 8 });
    else if (style === STYLE.STEALTH) {
      out.push({ t: 'zone', kind: ZONE.CHAOTIC, x: spot.x, y: spot.y, r: 7 });
      out.push({ t: 'frac', kind: FR.LOOP, x: spot.x, y: spot.y, r: 5, i: 0.8 });
    } else if (style === STYLE.TEMPORAL) {
      const kind = this.pressure > 0.6 ? FR.CHAOS : FR.REVERSE;
      out.push({ t: 'frac', kind, x: spot.x + rand(-3, 3), y: spot.y + rand(-3, 3), r: 5.5, i: 0.9 });
    } else out.push({ t: 'zone', kind: ZONE.STABLE, x: spot.x, y: spot.y, r: 6 });

    const law = book.create(style, this.pressure);
    if (law) { out.push({ t: 'law', law }); this.pressure = Math.max(0, this.pressure - 0.25); }
  }
  relieve(a) { this.pressure = Math.max(0, this.pressure - a); }
  escalate(a) { this.pressure = Math.min(1, this.pressure + a); }
}

/* ============================ particles =============================== */
class Particles {
  constructor() { this.list = []; }
  burst(x, y, color, n, spd = 6, life = 0.6) {
    for (let i = 0; i < n; i++) {
      const a = rand(0, TAU), s = rand(spd * 0.3, spd);
      this.list.push({ x, y, vx: Math.cos(a) * s, vy: Math.sin(a) * s, life, max: life, color, r: rand(1.5, 3.5) });
    }
  }
  ring(x, y, color, r, n = 22) {
    for (let i = 0; i < n; i++) {
      const a = (i / n) * TAU;
      this.list.push({ x: x + Math.cos(a) * r, y: y + Math.sin(a) * r, vx: Math.cos(a) * 3, vy: Math.sin(a) * 3, life: .5, max: .5, color, r: 2 });
    }
  }
  update(dt) {
    for (const p of this.list) { p.x += p.vx * dt; p.y += p.vy * dt; p.vx *= 0.94; p.vy *= 0.94; p.life -= dt; }
    this.list = this.list.filter(p => p.life > 0);
  }
}

/* ============================== the game ============================== */
class Game {
  constructor(canvas) {
    this.cv = canvas; this.ctx = canvas.getContext('2d');
    this.keys = {}; this.pointerAim = null;
    this.moveVec = { x: 0, y: 0 };     // from joystick
    this.running = false; this.shake = 0; this.flash = 0; this.flashColor = '#fff';
    this.cam = { x: 0, y: 0 };
    this.bindInput();
    this.resize();
    this.reset();          // build an idle world so the menu has a live backdrop
    window.addEventListener('resize', () => this.resize());
  }

  reset() {
    this.eng = new TimeEngine();
    this.player = new Player();
    this.enemies = [];
    this.zones = [
      new Zone(ZONE.STABLE, 0, 0, 9),
      new Zone(ZONE.BROKEN, CFG.worldExtent * 0.5, CFG.worldExtent * 0.5, 10),
      new Zone(ZONE.CHAOTIC, -CFG.worldExtent * 0.55, -CFG.worldExtent * 0.4, 9),
    ];
    this.fractures = [];
    this.model = new PlayerModel(CFG.worldExtent);
    this.director = new Director();
    this.book = new RuleBook();
    this.parts = new Particles();
    this.trail = [];                    // rewind history (snapshots of dynamic state)
    this.trailAcc = 0;
    this.abilities = ABILITIES.map(a => ({ ...a, cd: 0 }));
    this.kills = 0; this.score = 0; this.elapsed = 0; this.loiter = 0;
    this.waveTimer = 0; this.spawnEvery = 2.4;
    this.gameOver = false;
    for (let i = 0; i < 4; i++) this.spawnEnemy();
  }

  spawnEnemy() {
    const a = rand(0, TAU), e = CFG.worldExtent - 1;
    const kind = Math.random() < 0.22 ? 'brute' : 'chaser';
    this.enemies.push(new Enemy(Math.cos(a) * e, Math.sin(a) * e, kind));
  }

  /* -------- input -------- */
  bindInput() {
    addEventListener('keydown', e => {
      const k = e.key.toLowerCase();
      this.keys[k] = true;
      if ([' ', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright'].includes(k)) e.preventDefault();
      if (!this.running) return;
      if (k === ' ') this.useAbility('freeze');
      if (k === 'q') this.useAbility('reverse');
      if (k === 'e') this.useAbility('loop');
      if (k === 'shift') this.useAbility('bullet');
      if (k === 'f') this.useAbility('age');
    }, { passive: false });
    addEventListener('keyup', e => { this.keys[e.key.toLowerCase()] = false; });
    // aim with mouse
    this.cv.addEventListener('mousemove', e => {
      const r = this.cv.getBoundingClientRect();
      this.pointerAim = { sx: e.clientX - r.left, sy: e.clientY - r.top };
    });
  }

  isDown(...ks) { return ks.some(k => this.keys[k]); }

  desiredMove() {
    let x = 0, y = 0;
    if (this.isDown('w', 'arrowup')) y -= 1;
    if (this.isDown('s', 'arrowdown')) y += 1;
    if (this.isDown('a', 'arrowleft')) x -= 1;
    if (this.isDown('d', 'arrowright')) x += 1;
    x += this.moveVec.x; y += this.moveVec.y;
    const l = Math.hypot(x, y);
    return l > 1e-3 ? { x: x / Math.max(l, 1), y: y / Math.max(l, 1), moving: true } : { x: 0, y: 0, moving: false };
  }

  /* -------- abilities -------- */
  ability(id) { return this.abilities.find(a => a.id === id); }
  useAbility(id) {
    const ab = this.ability(id);
    if (!ab || ab.cd > 0) return;
    if (!this.player.trySpend(ab.cost)) { this.log('⚡ طاقة غير كافية لـ' + ab.name, 'ai'); return; }
    ab.cd = ab.cooldown;
    this.model.recordTemporal();
    const p = this.player;
    switch (id) {
      case 'freeze':
        this.eng.frozen = true; this.eng.freezeTimer = 2.2;
        this.parts.ring(p.x, p.y, '#4fe0ff', 4); this.flashScreen('#4fe0ff', .25); break;
      case 'reverse':
        this.reverseKill(); break;
      case 'loop':
        this.fractures.push(new Fracture(FR.LOOP, p.x, p.y, 6, 0.9));
        this.eng.loopEnabled = true; this.eng.loopTimer = 0;
        this.parts.ring(p.x, p.y, '#3ce0a0', 5); break;
      case 'bullet':
        this.eng.speed = 0.18; this.eng.bulletTimer = 3.2;
        this.flashScreen('#7b9bff', .2); break;
      case 'age':
        this.ageShift(); break;
    }
    this.fireLaws(COND.ABILITY);
    this.syncAbilityUI(id);
  }
  reverseKill() {
    const p = this.player; let n = 0;
    this.eng.dir = -1; this.eng.reverseTimer = 1.4;
    for (const e of this.enemies) if (e.alive() && dist(e.x, e.y, p.x, p.y) <= CFG.reverseKillRadius) {
      e.state = 'dead'; n++; this.parts.burst(e.x, e.y, '#9a6bff', 14, 8);
    }
    if (n) {
      this.kills += n; this.score += n * 20; this.director.escalate(0.08 * n);
      this.log(`🗡️ قتل عكسي: أزيل ${n} من الزمن.`);
      this.model.recordAggressive();
      for (let i = 0; i < n; i++) this.fireLaws(COND.KILL);
      this.shake = Math.min(1, this.shake + .4); this.flashScreen('#9a6bff', .3);
    }
  }
  ageShift() {
    const p = this.player;
    if (p.age < 40) { p.age = 60; p.speed = 4.5; p.maxEnergy = 130; this.log('👴 إزاحة العمر: أكبر — أبطأ وأقوى طاقةً.'); }
    else { p.age = 22; p.speed = 8; p.maxEnergy = 90; this.log('🧒 إزاحة العمر: أصغر — أسرع وأهشّ.'); }
    p.energy = Math.min(p.energy, p.maxEnergy);
    this.parts.ring(p.x, p.y, '#ffb347', 3);
  }

  fireLaws(cond) {
    for (const law of this.book.forCond(cond)) {
      const c = law.cons, p = this.player, spot = this.model.favouriteSpot();
      if (c.k === 'frac') this.fractures.push(new Fracture(c.frac, spot.x, spot.y, 4.5, 0.85));
      else if (c.k === 'drain') p.energy = Math.max(0, p.energy - c.v);
      else if (c.k === 'grant') p.energy = Math.min(p.maxEnergy, p.energy + c.v);
      else if (c.k === 'globalSpeed') this.eng.speed = c.v;
      else if (c.k === 'ageAll') for (const e of this.enemies) e.age += c.v;
    }
  }

  /* -------- rewind -------- */
  snapshot() {
    return {
      px: this.player.x, py: this.player.y, ph: this.player.health,
      enemies: this.enemies.map(e => ({ x: e.x, y: e.y, age: e.age, state: e.state, baseSpeed: e.baseSpeed, kind: e.kind, lifespan: e.lifespan, hp: e.hp, wob: e.wob })),
    };
  }
  restore(s) {
    this.player.x = s.px; this.player.y = s.py; this.player.health = s.ph;
    this.enemies = s.enemies.map(o => Object.assign(new Enemy(o.x, o.y, o.kind), o));
  }

  /* -------- main update -------- */
  update(dt) {
    if (this.gameOver) return;
    this.elapsed += dt;

    // Rewind short-circuits everything.
    if (this.isDown('r') && this.ability('rewind').cd <= 0) {
      const cost = 42 * dt;
      if (this.player.trySpend(cost) && this.trail.length) {
        this.restore(this.trail.pop());
        this.eng.dir = -1;                       // visual cue
        this.flash = Math.max(this.flash, 0.15); this.flashColor = '#9a6bff';
        for (const ab of this.abilities) ab.cd = Math.max(0, ab.cd - dt);
        this.parts.update(dt);
        return;
      } else if (!this.trail.length) this.log('⏳ لا مزيد من الماضي لاسترجاعه.', 'ai');
    } else if (this.eng.reverseTimer <= 0 && this.eng.bulletTimer <= 0) {
      // keep dir forward when not in a timed reverse
      if (this.eng.dir === -1 && !this.fractures.some(f => f.kind === FR.REVERSE)) this.eng.dir = 1;
    }

    this.eng.update(dt);
    if (this.eng.loopJustWrapped) { this.log('🔁 حلقة زمنية انغلقت — عاد الزمن لنقطته.'); this.fireLaws(COND.LOOP); }

    // player energy + cooldowns (real time)
    this.player.energy = Math.min(this.player.maxEnergy, this.player.energy + CFG.energyRegen * dt);
    for (const ab of this.abilities) if (ab.cd > 0) ab.cd = Math.max(0, ab.cd - dt);

    // movement
    const mv = this.desiredMove();
    this.player.face = mv.moving ? Math.atan2(mv.y, mv.x) : this.player.face;
    const local = sampleField(this.player.x, this.player.y, this.eng, this.zones, this.fractures);
    const feel = local.frozen ? 0.4 : clamp(Math.abs(local.rate), 0.4, 1.5);
    this.player.x = clamp(this.player.x + mv.x * this.player.speed * feel * dt, -CFG.worldExtent, CFG.worldExtent);
    this.player.y = clamp(this.player.y + mv.y * this.player.speed * feel * dt, -CFG.worldExtent, CFG.worldExtent);

    // enemies
    let dmg = 0;
    for (const e of this.enemies) {
      const el = sampleField(e.x, e.y, this.eng, this.zones, this.fractures);
      e.step(el, dt, this.player.x, this.player.y);
      if (e.alive() && dist(e.x, e.y, this.player.x, this.player.y) <= CFG.enemyContact)
        dmg += CFG.enemyDps * dt * Math.max(0.2, Math.abs(el.rate)) * (e.kind === 'brute' ? 1.6 : 1);
    }
    const before = this.enemies.length;
    // count natural deaths (aged out) for score
    for (const e of this.enemies) if (!e.alive() && !e._counted) { e._counted = true; if (e.state === 'dead') { this.kills++; this.score += 8; this.parts.burst(e.x, e.y, '#ffb347', 8, 5); } }
    this.enemies = this.enemies.filter(e => e.alive());
    if (dmg > 0) {
      this.player.health = Math.max(0, this.player.health - dmg);
      this.shake = Math.min(1, this.shake + dmg * 0.02); this.director.relieve(0.04);
      if (this.player.health <= 0) return this.end();
    }

    // fractures decay
    this.fractures = this.fractures.filter(f => f.tick(dt));

    // director
    this.model.observe(this.player.x, this.player.y, dt, mv.moving);
    const out = [];
    this.director.think(this.model, this.book, dt, out);
    for (const d of out) {
      if (d.t === 'zone') { this.zones.push(new Zone(d.kind, d.x, d.y, d.r)); if (this.zones.length > 12) this.zones.splice(3, 1); }
      else if (d.t === 'frac') this.fractures.push(new Fracture(d.kind, d.x, d.y, d.r, d.i));
      else if (d.t === 'say') this.log(d.msg, 'ai');
      else if (d.t === 'law') { this.log('⚖️ قانون زمني جديد — ' + d.law.text, 'law'); this.showToast('⚖️ قانون زمني جديد!'); }
    }

    // aggression read: being near enemies & killing
    if (mv.moving && this.enemies.some(e => dist(e.x, e.y, this.player.x, this.player.y) < 5)) this.model.recordAggressive();

    // loiter
    if (!mv.moving) { this.loiter += dt; if (this.loiter > 3) { this.loiter = 0; this.model.recordStealth(); this.fireLaws(COND.LOITER); } }
    else this.loiter = 0;

    // chaos-zone entry law
    for (const z of this.zones) if (z.kind === ZONE.CHAOTIC && z.influence(this.player.x, this.player.y) > 0.5) { this.fireLaws(COND.CHAOS); break; }

    // waves
    this.waveTimer += dt;
    if (this.waveTimer >= this.spawnEvery && this.enemies.length < 26) {
      this.waveTimer = 0; this.spawnEnemy();
      this.spawnEvery = Math.max(0.9, this.spawnEvery - 0.02);
    }
    this.score += dt * 2; // survival trickle

    // record rewind snapshot
    this.trailAcc += dt;
    if (this.trailAcc >= 1 / 30) {
      this.trailAcc = 0; this.trail.push(this.snapshot());
      const cap = Math.ceil(CFG.rewindSeconds * 30);
      while (this.trail.length > cap) this.trail.shift();
    }

    this.parts.update(dt);
    this.shake = Math.max(0, this.shake - dt * 2);
    this.flash = Math.max(0, this.flash - dt * 2);
  }

  flashScreen(color, amt) { this.flash = Math.max(this.flash, amt); this.flashColor = color; }

  /* -------- rendering -------- */
  resize() {
    const dpr = Math.min(devicePixelRatio || 1, 2);
    this.cv.width = innerWidth * dpr; this.cv.height = innerHeight * dpr;
    this.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    this.W = innerWidth; this.H = innerHeight;
  }
  w2s(x, y) { return { x: (x - this.cam.x) * CFG.pxPerUnit + this.W / 2, y: (y - this.cam.y) * CFG.pxPerUnit + this.H / 2 }; }

  render() {
    const ctx = this.ctx, P = this.player;
    // camera follows player
    this.cam.x = lerp(this.cam.x, P.x, 0.1); this.cam.y = lerp(this.cam.y, P.y, 0.1);
    let ox = 0, oy = 0;
    if (this.shake > 0) { ox = rand(-1, 1) * this.shake * 10; oy = rand(-1, 1) * this.shake * 10; }
    ctx.save(); ctx.translate(ox, oy);
    ctx.clearRect(-20, -20, this.W + 40, this.H + 40);

    this.drawGrid(); this.drawBounds();
    for (const z of this.zones) this.drawZone(z);
    for (const f of this.fractures) this.drawFracture(f);
    for (const e of this.enemies) this.drawEnemy(e);
    this.drawParticles();
    this.drawPlayer();

    ctx.restore();
    this.drawTimeOverlay();
    if (this.flash > 0) { ctx.fillStyle = hexA(this.flashColor, this.flash * 0.5); ctx.fillRect(0, 0, this.W, this.H); }
    this.drawVignette();
    this.updateHUD();
  }

  drawGrid() {
    const ctx = this.ctx; ctx.lineWidth = 1;
    const step = 3 * CFG.pxPerUnit;
    const startX = ((this.W / 2 - (this.cam.x * CFG.pxPerUnit)) % step + step) % step;
    const startY = ((this.H / 2 - (this.cam.y * CFG.pxPerUnit)) % step + step) % step;
    ctx.strokeStyle = 'rgba(90,110,190,0.07)';
    ctx.beginPath();
    for (let x = startX; x < this.W; x += step) { ctx.moveTo(x, 0); ctx.lineTo(x, this.H); }
    for (let y = startY; y < this.H; y += step) { ctx.moveTo(0, y); ctx.lineTo(this.W, y); }
    ctx.stroke();
  }
  drawBounds() {
    const ctx = this.ctx, a = this.w2s(-CFG.worldExtent, -CFG.worldExtent), b = this.w2s(CFG.worldExtent, CFG.worldExtent);
    ctx.strokeStyle = 'rgba(120,140,220,.25)'; ctx.lineWidth = 2;
    ctx.strokeRect(a.x, a.y, b.x - a.x, b.y - a.y);
  }
  drawZone(z) {
    const ctx = this.ctx, s = this.w2s(z.x, z.y), r = z.r * CFG.pxPerUnit;
    const col = { stable: '52,224,160', broken: '255,179,71', chaotic: '255,77,141' }[z.kind];
    const pulse = z.kind === ZONE.CHAOTIC ? 0.12 + 0.08 * Math.sin(this.elapsed * 6) : 0.10;
    const g = ctx.createRadialGradient(s.x, s.y, r * 0.1, s.x, s.y, r);
    g.addColorStop(0, `rgba(${col},${pulse})`); g.addColorStop(1, `rgba(${col},0)`);
    ctx.fillStyle = g; ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, TAU); ctx.fill();
    ctx.strokeStyle = `rgba(${col},.35)`; ctx.lineWidth = 1.5;
    ctx.setLineDash(z.kind === ZONE.STABLE ? [] : [6, 8]); ctx.stroke(); ctx.setLineDash([]);
    // label
    ctx.fillStyle = `rgba(${col},.8)`; ctx.font = '600 12px Cairo'; ctx.textAlign = 'center';
    ctx.fillText('منطقة ' + ZONE_AR[z.kind], s.x, s.y - r + 16);
  }
  drawFracture(f) {
    const ctx = this.ctx, s = this.w2s(f.x, f.y), r = f.r * CFG.pxPerUnit;
    const col = FR_COLOR[f.kind], fade = clamp(f.ttl / FR_TTL[f.kind], 0, 1);
    const pulse = 0.5 + 0.5 * Math.sin(f.age * 8);
    ctx.save(); ctx.globalAlpha = 0.85 * fade;
    for (let i = 0; i < 3; i++) {
      const rr = r * (0.6 + i * 0.2) * (0.9 + 0.1 * pulse);
      ctx.strokeStyle = hexA(col, 0.5 - i * 0.13); ctx.lineWidth = 2.5 - i;
      ctx.beginPath(); ctx.arc(s.x, s.y, rr, 0, TAU); ctx.stroke();
    }
    const g = ctx.createRadialGradient(s.x, s.y, 0, s.x, s.y, r);
    g.addColorStop(0, hexA(col, 0.22)); g.addColorStop(1, hexA(col, 0));
    ctx.fillStyle = g; ctx.beginPath(); ctx.arc(s.x, s.y, r, 0, TAU); ctx.fill();
    ctx.fillStyle = hexA(col, 0.9); ctx.font = '700 11px Orbitron'; ctx.textAlign = 'center';
    ctx.fillText(FR_AR[f.kind], s.x, s.y + 4);
    ctx.restore();
  }
  drawEnemy(e) {
    const ctx = this.ctx, s = this.w2s(e.x, e.y);
    const young = 1 - e.ageFrac();
    const rad = (6 + (e.kind === 'brute' ? 7 : 4) * young) ;
    const frozen = e.state === 'frozen';
    const base = frozen ? '#7fd4ff' : (e.kind === 'brute' ? '#ff7a4d' : '#ff4d6a');
    ctx.save();
    // aging: older = darker + smaller + cracked ring
    const glow = ctx.createRadialGradient(s.x, s.y, 0, s.x, s.y, rad * 2.4);
    glow.addColorStop(0, hexA(base, 0.5)); glow.addColorStop(1, hexA(base, 0));
    ctx.fillStyle = glow; ctx.beginPath(); ctx.arc(s.x, s.y, rad * 2.4, 0, TAU); ctx.fill();
    ctx.fillStyle = base; ctx.beginPath();
    const wob = frozen ? 0 : Math.sin(e.wob) * 1.5;
    ctx.arc(s.x, s.y + wob, rad, 0, TAU); ctx.fill();
    // age ring
    ctx.strokeStyle = hexA('#ffffff', 0.25); ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(s.x, s.y + wob, rad + 3, -Math.PI / 2, -Math.PI / 2 + TAU * (1 - e.ageFrac())); ctx.stroke();
    if (frozen) { ctx.strokeStyle = '#cdefff'; ctx.lineWidth = 1.5; ctx.beginPath(); ctx.arc(s.x, s.y, rad + 5, 0, TAU); ctx.stroke(); }
    ctx.restore();
  }
  drawPlayer() {
    const ctx = this.ctx, s = this.w2s(this.player.x, this.player.y);
    const R = 9, pulse = 1 + 0.08 * Math.sin(this.elapsed * 4);
    const glow = ctx.createRadialGradient(s.x, s.y, 0, s.x, s.y, 40);
    glow.addColorStop(0, 'rgba(79,224,255,.55)'); glow.addColorStop(1, 'rgba(79,224,255,0)');
    ctx.fillStyle = glow; ctx.beginPath(); ctx.arc(s.x, s.y, 40, 0, TAU); ctx.fill();
    // energy ring
    ctx.strokeStyle = 'rgba(154,107,255,.9)'; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.arc(s.x, s.y, R + 7, -Math.PI / 2, -Math.PI / 2 + TAU * this.player.energyFrac()); ctx.stroke();
    // body (arrow)
    ctx.save(); ctx.translate(s.x, s.y); ctx.rotate(this.player.face);
    ctx.fillStyle = '#eafcff'; ctx.beginPath();
    ctx.moveTo(R * 1.4 * pulse, 0); ctx.lineTo(-R * 0.8, R * 0.8); ctx.lineTo(-R * 0.4, 0); ctx.lineTo(-R * 0.8, -R * 0.8);
    ctx.closePath(); ctx.fill();
    ctx.restore();
  }
  drawParticles() {
    const ctx = this.ctx;
    for (const p of this.parts.list) {
      const s = this.w2s(p.x, p.y); ctx.globalAlpha = clamp(p.life / p.max, 0, 1);
      ctx.fillStyle = p.color; ctx.beginPath(); ctx.arc(s.x, s.y, p.r, 0, TAU); ctx.fill();
    }
    ctx.globalAlpha = 1;
  }
  drawTimeOverlay() {
    const ctx = this.ctx;
    if (this.eng.frozen) { ctx.fillStyle = 'rgba(79,224,255,.06)'; ctx.fillRect(0, 0, this.W, this.H); this.banner('❄ الزمن مُجمّد', '#4fe0ff'); }
    else if (this.eng.reverseTimer > 0 || this.fractures.some(f => f.kind === FR.REVERSE)) {
      ctx.fillStyle = 'rgba(154,107,255,.06)'; ctx.fillRect(0, 0, this.W, this.H); this.banner('◀ الزمن معكوس', '#9a6bff'); this.scanlines();
    } else if (this.eng.bulletTimer > 0) this.banner('🐢 زمن الرصاصة', '#7b9bff');
  }
  banner(text, color) {
    const ctx = this.ctx; ctx.save(); ctx.font = '800 15px Cairo'; ctx.textAlign = 'center';
    ctx.fillStyle = hexA(color, .9); ctx.shadowColor = color; ctx.shadowBlur = 16;
    ctx.fillText(text, this.W / 2, 74); ctx.restore();
  }
  scanlines() {
    const ctx = this.ctx; ctx.save(); ctx.globalAlpha = .04; ctx.fillStyle = '#9a6bff';
    for (let y = (this.elapsed * 120) % 4; y < this.H; y += 4) ctx.fillRect(0, y, this.W, 1);
    ctx.restore();
  }
  drawVignette() {
    const ctx = this.ctx, g = ctx.createRadialGradient(this.W / 2, this.H / 2, this.H * 0.35, this.W / 2, this.H / 2, this.H * 0.85);
    g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(1, 'rgba(0,0,0,.55)');
    ctx.fillStyle = g; ctx.fillRect(0, 0, this.W, this.H);
  }

  /* -------- HUD -------- */
  updateHUD() {
    UI.health.style.width = clamp(this.player.health, 0, 100) + '%';
    UI.energy.style.width = this.player.energyFrac() * 100 + '%';
    UI.pressure.style.width = this.director.pressure * 100 + '%';
    const dirTxt = this.eng.frozen ? '❄ مُجمّد' : (this.eng.dir === -1 ? '◀ معكوس' : '▶') + ' ×' + this.eng.speed.toFixed(1);
    UI.time.textContent = dirTxt;
    UI.style.textContent = STYLE_AR[this.model.style()];
    UI.kills.textContent = this.kills;
    UI.score.textContent = Math.floor(this.score);
    for (const ab of this.abilities) {
      const el = UI.abEls[ab.id]; if (!el) continue;
      const cdEl = el.querySelector('.cd');
      const frac = ab.cooldown ? clamp(ab.cd / ab.cooldown, 0, 1) : 0;
      cdEl.style.transform = `scaleY(${frac})`;
      el.classList.toggle('ready', ab.cd <= 0 && this.player.energy >= ab.cost);
    }
  }
  syncAbilityUI(id) { const el = UI.abEls[id]; if (el) { el.classList.add('active'); setTimeout(() => el.classList.remove('active'), 160); } }

  log(msg, cls = '') {
    const d = document.createElement('div'); d.className = 'log-line ' + cls; d.textContent = msg;
    UI.log.appendChild(d);
    while (UI.log.children.length > 6) UI.log.removeChild(UI.log.firstChild);
    setTimeout(() => d.remove(), 5200);
  }
  showToast(msg) { UI.toast.textContent = msg; UI.toast.classList.remove('hidden'); clearTimeout(this._tt); this._tt = setTimeout(() => UI.toast.classList.add('hidden'), 1600); }

  /* -------- lifecycle -------- */
  start() {
    this.reset(); this.running = true; this.gameOver = false;
    UI.start.classList.add('hidden'); UI.over.classList.add('hidden'); UI.hud.classList.remove('hidden');
    this.log('🌀 الخط الزمني بدأ. جمّد، اعكس، واسترجع.');
    this.last = performance.now();
    if (!this._loop) { this._loop = true; requestAnimationFrame(t => this.frame(t)); }
  }
  end() {
    this.gameOver = true; this.running = false;
    UI.goSummary.innerHTML =
      `صمدت <b>${this.elapsed.toFixed(0)}ث</b> · أزلت <b>${this.kills}</b> عدو · النقاط <b>${Math.floor(this.score)}</b><br>` +
      `اكتشف العالم <b>${this.book.laws.length}</b> قانوناً زمنياً ضدّك.`;
    UI.over.classList.remove('hidden');
  }
  frame(t) {
    let dt = (t - this.last) / 1000; this.last = t;
    dt = Math.min(dt, 1 / 20);            // clamp huge frames
    if (this.running) this.update(dt);
    this.render();
    requestAnimationFrame(tt => this.frame(tt));
  }
}

/* ---- ability definitions ---- */
const ABILITIES = [
  { id: 'freeze',  name: 'تجميد',   icon: '🧊', key: 'Space', cost: 20, cooldown: 2.5 },
  { id: 'reverse', name: 'قتل عكسي', icon: '🗡️', key: 'Q',     cost: 35, cooldown: 3.0 },
  { id: 'loop',    name: 'فخ الحلقة', icon: '🌀', key: 'E',     cost: 25, cooldown: 4.0 },
  { id: 'bullet',  name: 'زمن الرصاصة', icon: '🐢', key: 'Shift', cost: 18, cooldown: 2.0 },
  { id: 'age',     name: 'إزاحة العمر', icon: '⏳', key: 'F',     cost: 15, cooldown: 1.5 },
  { id: 'rewind',  name: 'استرجاع', icon: '⏪', key: 'R',     cost: 42, cooldown: 0.0 },
];

const CONTROLS = [
  { k: 'WASD / الأسهم', d: 'الحركة' },
  { k: 'SPACE', d: '🧊 تجميد الزمن' },
  { k: 'Q', d: '🗡️ قتل عكسي' },
  { k: 'E', d: '🌀 فخ الحلقة' },
  { k: 'SHIFT', d: '🐢 زمن الرصاصة' },
  { k: 'F', d: '⏳ إزاحة العمر' },
  { k: 'R (استمرار)', d: '⏪ استرجاع الزمن' },
];

/* ------------------------------- boot ---------------------------------- */
const UI = {};
function cacheUI() {
  UI.start = document.getElementById('start');
  UI.over = document.getElementById('gameover');
  UI.hud = document.getElementById('hud');
  UI.health = document.getElementById('health-fill');
  UI.energy = document.getElementById('energy-fill');
  UI.pressure = document.getElementById('pressure-fill');
  UI.time = document.getElementById('stat-time');
  UI.style = document.getElementById('stat-style');
  UI.kills = document.getElementById('stat-kills');
  UI.score = document.getElementById('stat-score');
  UI.log = document.getElementById('log');
  UI.toast = document.getElementById('toast');
  UI.goSummary = document.getElementById('go-summary');
  UI.abBar = document.getElementById('ability-bar');
  UI.abEls = {};
}
function buildAbilityBar(game) {
  UI.abBar.innerHTML = '';
  for (const ab of ABILITIES) {
    const el = document.createElement('div');
    el.className = 'ab ready';
    el.innerHTML = `<span class="key">${ab.key === 'Space' ? '␣' : ab.key === 'Shift' ? '⇧' : ab.key}</span>
      <span class="icon">${ab.icon}</span><span class="name">${ab.name}</span><span class="cd"></span>`;
    const act = () => { if (ab.id === 'rewind') return; game.useAbility(ab.id); };
    el.addEventListener('click', act);
    el.addEventListener('touchstart', e => { e.preventDefault(); if (ab.id === 'rewind') { game.keys['r'] = true; } else act(); }, { passive: false });
    el.addEventListener('touchend', e => { e.preventDefault(); if (ab.id === 'rewind') game.keys['r'] = false; }, { passive: false });
    UI.abBar.appendChild(el); UI.abEls[ab.id] = el;
  }
}
function buildControls() {
  const g = document.getElementById('controls-grid'); g.innerHTML = '';
  for (const c of CONTROLS) { const d = document.createElement('div'); d.className = 'ctrl'; d.innerHTML = `<span class="k">${c.k}</span><span class="d">${c.d}</span>`; g.appendChild(d); }
}

/* Mobile joystick */
function initJoystick(game) {
  const stick = document.getElementById('stick'), nub = document.getElementById('stick-nub');
  const touch = matchMedia('(pointer:coarse)').matches;
  if (touch) stick.classList.remove('hidden');
  let active = false, cx = 0, cy = 0;
  const start = e => { active = true; const r = stick.getBoundingClientRect(); cx = r.left + r.width / 2; cy = r.top + r.height / 2; move(e); };
  const move = e => {
    if (!active) return; const t = e.touches ? e.touches[0] : e;
    let dx = t.clientX - cx, dy = t.clientY - cy; const l = Math.hypot(dx, dy), max = 48;
    if (l > max) { dx = dx / l * max; dy = dy / l * max; }
    nub.style.transform = `translate(calc(-50% + ${dx}px), calc(-50% + ${dy}px))`;
    game.moveVec.x = dx / max; game.moveVec.y = dy / max;
  };
  const end = () => { active = false; nub.style.transform = 'translate(-50%,-50%)'; game.moveVec.x = 0; game.moveVec.y = 0; };
  stick.addEventListener('touchstart', e => { e.preventDefault(); start(e); }, { passive: false });
  stick.addEventListener('touchmove', e => { e.preventDefault(); move(e); }, { passive: false });
  stick.addEventListener('touchend', end);
}

window.addEventListener('DOMContentLoaded', () => {
  cacheUI(); buildControls();
  const game = new Game(document.getElementById('game'));
  buildAbilityBar(game); initJoystick(game);
  game.render();     // draw a first frame behind the menu
  document.getElementById('btn-start').addEventListener('click', () => game.start());
  document.getElementById('btn-restart').addEventListener('click', () => game.start());
});
