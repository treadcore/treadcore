//! ONE SHAPE, TWO WORLDS: THE SENSES (Paul, 17 December 2026: "the computation in the GPU and CPU should be of the same
//! sensors, nets and inputs. How much do they differ?"). The net is already held equal (onenet.rs, 2.83e-7); this holds
//! the 71 numbers it reads. Situations are laid out in crucible's own terms -- its 64-tile arena, wall boxes, pillars,
//! groves, four pillboxes, two tanks with their shells, the route's goal -- and each is built twice: as crucible's
//! Arena and Tanks (the fixture, played by `crucible --parity-senses` through its own nav_refresh, sense, scripted and
//! errand), and as treadcore's Map and Observation, played through `OneNetBrain::inputs`, the very call the Gladiator
//! makes. A situation that crucible's geometry can say only in circles (pillars, groves) is laid on treadcore's tiles by
//! the tile's middle; those classes measure the modelling, the others the code.
//!
//!   ONENET_SENSE_FIXTURE=f.bin cargo test -p treadcore-brain onenet_sense_fixture -- --ignored
//!   crucible --parity-senses f.bin out.bin                       (a NEAR build: make ... NAV=1 R_NEAR=1 H=48)
//!   ONENET_SENSE_FIXTURE=f.bin ONENET_SENSE_CUDA=out.bin [ONENET_SENSE_TSV=d.tsv] cargo test -p treadcore-brain \
//!       onenet_sense_parity -- --ignored --nocapture
use crate::onenet::OneNet;
use crate::onenet_brain::OneNetBrain;
use treadcore_sim::map::{Map, Terrain};
use treadcore_sim::rules::*;
use treadcore_sim::*;

pub const NIN: usize = 71;
pub const REC: usize = 164;
/// TCSNS2: the situations' floats, then each situation's ground (64 x 64 Terrain numbers, zeros for one without).
pub const MAGIC: &[u8; 8] = b"TCSNS2\0\0";
pub const OUT_MAGIC: &[u8; 8] = b"TCSNO1\0\0";
pub const SEED: u64 = 20261217;
pub const COUNT: usize = 1200;
const ARENA: f32 = 64.0;
const FAR: f32 = -1000.0;

/// What each class of situation tests.
/// "ground": a window of the game's own maps (onenet_windows.rs), laid as tiles on both sides -- crucible reads the very
/// tiles its training duels read, water, roads, bridges, rubble and forest among them.
pub const CLASSES: [&str; 11] = ["open", "walls", "water", "trees", "shells", "pillboxes", "bend", "pb-goal", "pillars", "arena", "ground"];
/// Classes whose geometry treadcore's tiles say exactly (walls on tile edges, no circles): a difference there is code.
pub fn exact(class: usize) -> bool {
    !matches!(CLASSES[class], "trees" | "pillars" | "arena")
}

/// The 71 inputs by name, crucible's layout.
pub fn name(i: usize) -> String {
    const S: [&str; 8] = ["speed", "hp", "ready", "en.hp", "en.sin", "en.cos", "en.shell", "reward.far"];
    const W: [&str; 8] = ["pb.sin", "pb.cos", "pb.near", "pb.reload", "pb.health", "pb.hasyou", "shells", "reload"];
    const N: [&str; 9] = ["wp.sin", "wp.cos", "route.len", "walled", "arc(-1)", "arc(0)", "arc(+1)", "mem0", "mem1"];
    const R: [&str; 7] = ["whisker-90", "whisker-45", "whisker0", "whisker+45", "whisker+90", "bend", "wp.dist"];
    match i {
        0..=23 => format!("rays {}: ray{}{}", i, i / 2, if i % 2 == 1 { ".enemy" } else { ".near" }),
        24..=31 => format!("body {}", S[i - 24]),
        32..=34 => format!("rules {}", ["turn", "speed", "fire"][i - 32]),
        40 => "world reward.sin".to_string(),
        41 => "world reward.cos".to_string(),
        42 => "world reward.size".to_string(),
        35..=46 => format!("world pbray{}", i - 35),
        47..=54 => format!("world {}", W[i - 47]),
        55..=63 => format!("nav {}", N[i - 55]),
        _ => format!("near {}", R[i - 64]),
    }
}

pub struct Dice(u64);
impl Dice {
    fn u(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.u()
    }
    fn i(&mut self, a: i32, b: i32) -> i32 {
        (a + (self.u() * (b - a + 1) as f32) as i32).min(b)
    }
}

#[derive(Clone, Copy, Default)]
pub struct T {
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub v: f32,
    pub hp: f32,
    pub reload_ticks: u16,
    pub shell: Option<(f32, f32, f32, f32)>,
    pub shells: u16,
    pub mem: [f32; 2],
}

/// A situation in crucible's terms. Walls are boxes; `water[b]` lays box b as treadcore's water (crucible has none: a
/// box is the nearest it has).
#[derive(Clone)]
pub struct Sit {
    pub class: usize,
    pub pillars: Vec<(f32, f32, f32)>,
    pub groves: Vec<(f32, f32, f32)>,
    pub walls: Vec<(f32, f32, f32, f32)>,
    pub water: Vec<bool>,
    /// x, y, health, reload in ticks, owner (-1 neutral, 0 mine, 1 the enemy's).
    pub pbs: Vec<(f32, f32, f32, u16, i32)>,
    pub me: T,
    pub en: T,
    /// The game's ground, 64 x 64 Terrain numbers (the "ground" class): the map itself, on both sides.
    pub tiles: Option<Vec<u8>>,
    /// Crates lying (x, y, shells), at most CRATES: the reward sense (17 December). Records 152.. hold them.
    pub crates: Vec<(f32, f32, f32)>,
}

/// The crates a situation can hold (crucible's CRATES).
pub const CRATES: usize = 4;

impl Sit {
    /// The route's goal, as treadcore's goal_of picks it and crucible's duel sets it: the enemy alive, else the nearest
    /// live pillbox not ours, else where the tank stands.
    pub fn goal(&self) -> (f32, f32) {
        if self.en.hp > 0.0 {
            return (self.en.x, self.en.y);
        }
        let d = |p: &(f32, f32, f32, u16, i32)| (p.0 - self.me.x).hypot(p.1 - self.me.y);
        self.pbs.iter().filter(|p| p.2 > 0.0 && p.4 != 0).min_by(|a, b| d(a).total_cmp(&d(b))).map(|p| (p.0, p.1)).unwrap_or((self.me.x, self.me.y))
    }

    pub fn record(&self) -> [f32; REC] {
        let mut r = [0.0f32; REC];
        for p in 0..6 {
            let (x, y, rr) = self.pillars.get(p).copied().unwrap_or((FAR, FAR, 1.0));
            r[p] = x;
            r[6 + p] = y;
            r[12 + p] = rr;
        }
        for q in 0..4 {
            let (x, y, hp, rl, own) = self.pbs.get(q).copied().unwrap_or((FAR, FAR, 0.0, 0, -1));
            r[18 + q] = x;
            r[22 + q] = y;
            r[26 + q] = hp;
            r[30 + q] = rl as f32 / TICK_HZ as f32;
            r[34 + q] = own as f32;
        }
        for g in 0..6 {
            let (x, y, rr) = self.groves.get(g).copied().unwrap_or((FAR, FAR, 2.0));
            r[38 + g] = x;
            r[44 + g] = y;
            r[50 + g] = rr;
        }
        for b in 0..12 {
            let (x0, y0, x1, y1) = self.walls.get(b).copied().unwrap_or((1e9, 1e9, -1e9, -1e9));
            r[56 + b] = x0;
            r[68 + b] = y0;
            r[80 + b] = x1;
            r[92 + b] = y1;
            r[104 + b] = -1.0;
        }
        r[116] = self.walls.len() as f32;
        for (at, t, side) in [(117, &self.me, 0.0), (132, &self.en, 1.0)] {
            let (sx, sy, sdx, sdy) = t.shell.unwrap_or((-100.0, -100.0, 0.0, 0.0));
            let v = [t.x, t.y, t.a, t.v, t.hp, t.reload_ticks as f32 / TICK_HZ as f32, sx, sy, sdx, sdy, if t.shell.is_some() { 0.2 } else { 0.0 }, t.shells as f32, side, t.mem[0], t.mem[1]];
            r[at..at + 15].copy_from_slice(&v);
        }
        let (gx, gy) = self.goal();
        r[147] = gx;
        r[148] = gy;
        r[149] = if self.tiles.is_some() { 1.0 } else { 0.0 };
        for k in 0..CRATES {
            let (x, y, n) = self.crates.get(k).copied().unwrap_or((FAR, FAR, 0.0));
            r[152 + 3 * k] = x;
            r[153 + 3 * k] = y;
            r[154 + 3 * k] = n;
        }
        r
    }

    /// Treadcore's map: 64 x 64 grass; walls as wall tiles (water where asked); pillars and groves, circles, laid on
    /// the tiles whose middles they cover; a box off the tile edges likewise.
    pub fn map(&self, base: &Map) -> Map {
        let mut m = base.clone();
        m.w = 64;
        m.h = 64;
        m.cells = vec![Terrain::Grass as u8; 64 * 64];
        m.pillboxes.clear();
        m.depots.clear();
        m.structures.clear();
        m.deposits.clear();
        m.wells.clear();
        if let Some(t) = &self.tiles {
            m.cells = t.clone();
            return m;
        }
        for ty in 0..64 {
            for tx in 0..64 {
                let (cx, cy) = (tx as f32 + 0.5, ty as f32 + 0.5);
                let mut t = Terrain::Grass;
                if self.groves.iter().any(|g| (cx - g.0).hypot(cy - g.1) < g.2) {
                    t = Terrain::Forest;
                }
                if self.pillars.iter().any(|p| (cx - p.0).hypot(cy - p.1) < p.2) {
                    t = Terrain::Wall;
                }
                for (b, w) in self.walls.iter().enumerate() {
                    if cx > w.0 && cx < w.2 && cy > w.1 && cy < w.3 {
                        t = if self.water[b] { Terrain::Water } else { Terrain::Wall };
                    }
                }
                m.cells[ty * 64 + tx] = t as u8;
            }
        }
        m
    }

    /// Treadcore's observation of the first tank, everything in it (the census's fog is the world gap's, not this).
    pub fn observation(&self, w: &World) -> Observation {
        let mut obs = w.observe(0);
        obs.tick = 1000;
        obs.map_w = 64;
        obs.map_h = 64;
        let tank = |src: &Tank, t: &T| {
            let mut k = src.clone();
            k.pos = V2::new(t.x, t.y);
            k.heading = t.a;
            k.speed = t.v;
            k.armor = t.hp;
            k.alive = t.hp > 0.0;
            k.reload = t.reload_ticks;
            k.shells = t.shells;
            k.goal = None;
            k.route.clear();
            k
        };
        let me = tank(&w.tanks[0], &self.me);
        let en = tank(&w.tanks[1], &self.en);
        obs.me = Some(me.clone());
        obs.tanks = vec![me.clone(), en.clone()];
        obs.shells.clear();
        if let (Some((sx, sy, dx, dy)), true) = (self.en.shell, en.alive) {
            let from = V2::new(sx, sy);
            let to = V2::new(sx + dx * 0.25, sy + dy * 0.25);
            obs.shells.push(Shell { id: 777, owner: en.owner, kind: ShellKind::Direct, from, aim: to, impact: to, launch_tick: obs.tick, impact_tick: obs.tick + 5, spotted: false });
        }
        obs.depots.clear();
        obs.crates = self
            .crates
            .iter()
            .enumerate()
            .map(|(i, c)| Crate { id: 950 + i as u32, pos: V2::new(c.0, c.1), shells: c.2 as u16, material: 0, ore: 0, oil: 0, from: en.owner, until: u64::MAX })
            .collect();
        let template = w.pillboxes.first().cloned().expect("a world with a pillbox to copy");
        obs.pillboxes = self
            .pbs
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mut b = template.clone();
                b.id = 900 + i as u32;
                b.pos = V2::new(p.0, p.1);
                b.health = p.2;
                b.reload = p.3;
                b.owner = match p.4 {
                    0 => Some(me.owner),
                    1 => Some(en.owner),
                    _ => None,
                };
                b
            })
            .collect();
        obs
    }
}

fn clear_of(s: &Sit, x: f32, y: f32, room: f32) -> bool {
    x > room && y > room && x < ARENA - room && y < ARENA - room
        && s.walls.iter().all(|w| {
            let ex = (w.0 - x).max(x - w.2).max(0.0);
            let ey = (w.1 - y).max(y - w.3).max(0.0);
            ex.hypot(ey) >= room
        })
        && s.pillars.iter().all(|p| (x - p.0).hypot(y - p.1) >= p.2 + room)
}

fn tank(d: &mut Dice, x: f32, y: f32) -> T {
    T {
        x,
        y,
        a: d.r(-3.14159, 3.14159),
        v: if d.u() < 0.2 { 0.0 } else { d.r(0.0, TANK_SPEED) },
        hp: if d.u() < 0.4 { TANK_ARMOR } else { (d.i(1, 20) as f32) * 5.0 },
        reload_ticks: if d.u() < 0.5 { 0 } else { d.i(1, RELOAD_TICKS as i32) as u16 },
        shell: None,
        shells: d.i(0, TANK_SHELLS as i32) as u16,
        mem: [d.r(-1.0, 1.0), d.r(-1.0, 1.0)],
    }
}

/// A box of wall on tile edges: (x0, y0) its corner, `len` along, `thick` across.
fn bar(x: i32, y: i32, len: i32, thick: i32, up: bool) -> (f32, f32, f32, f32) {
    let (w, h) = if up { (thick, len) } else { (len, thick) };
    let (x0, y0) = (x.clamp(0, 64 - w), y.clamp(0, 64 - h));
    (x0 as f32, y0 as f32, (x0 + w) as f32, (y0 + h) as f32)
}

/// A situation of the class asked, from the dice.
pub fn situation(d: &mut Dice, class: usize) -> Sit {
    let mut s = Sit { class, pillars: vec![], groves: vec![], walls: vec![], water: vec![], pbs: vec![], me: T::default(), en: T::default(), tiles: None, crates: vec![] };
    let name = CLASSES[class];
    if name == "ground" {
        return on_ground(d, s);
    }
    // The geometry first, then the tanks where it leaves room.
    let (mx, my) = (d.r(6.0, 58.0), d.r(6.0, 58.0));
    match name {
        "walls" | "water" | "bend" | "pb-goal" => {
            let n = match name {
                "walls" => d.i(1, 6),
                "water" => d.i(1, 2),
                "bend" => d.i(1, 3),
                _ => d.i(0, 3),
            };
            for _ in 0..n {
                let up = d.u() < 0.5;
                let (ox, oy) = (d.r(-8.0, 8.0), d.r(-8.0, 8.0));
                s.walls.push(bar((mx + ox) as i32, (my + oy) as i32, d.i(2, 14), d.i(1, 2), up));
                s.water.push(name == "water" || (name != "walls" && d.u() < 0.15));
            }
        }
        "pillars" | "arena" => {
            for _ in 0..6 {
                s.pillars.push((d.r(14.0, 50.0), d.r(6.0, 58.0), d.r(1.5, 3.5)));
            }
        }
        _ => {}
    }
    if matches!(name, "trees" | "arena") {
        for _ in 0..d.i(2, 6) {
            let (gx, gy) = if d.u() < 0.6 { (mx + d.r(-8.0, 8.0), my + d.r(-8.0, 8.0)) } else { (d.r(10.0, 54.0), d.r(6.0, 58.0)) };
            s.groves.push((gx, gy, d.r(2.0, 4.5)));
        }
    }
    if name == "arena" {
        // training's arena (lay_out): three bars off the tile edges, a tile thick, 6 to 14 long.
        for _ in 0..3 {
            let (cx, cy, len, up) = (d.r(18.0, 46.0), d.r(8.0, 56.0), d.r(6.0, 14.0), d.u() < 0.5);
            let (hx, hy) = if up { (0.5, 0.5 * len) } else { (0.5 * len, 0.5) };
            s.walls.push((cx - hx, cy - hy, cx + hx, cy + hy));
            s.water.push(false);
        }
    }
    // The tank, kept off the walls (now and then pressed close: the corner's escape).
    let room = if d.u() < 0.1 { 0.6 } else { 1.0 };
    let (mut x, mut y) = (mx, my);
    for _ in 0..200 {
        if clear_of(&s, x, y, room) {
            break;
        }
        x = d.r(2.0, 62.0);
        y = d.r(2.0, 62.0);
    }
    s.me = tank(d, x, y);
    // The enemy: a bearing and a range from the tank (bend: behind the walls; open: anywhere to 45).
    let (lo, hi) = match name {
        "bend" | "water" => (8.0, 30.0),
        "shells" => (3.0, 15.0),
        _ => (1.5, 45.0),
    };
    let mut e = (0.0, 0.0);
    for _ in 0..200 {
        let (b, r) = (d.r(-3.14159, 3.14159), d.r(lo, hi));
        e = ((x + b.cos() * r).clamp(1.5, 62.5), (y + b.sin() * r).clamp(1.5, 62.5));
        if clear_of(&s, e.0, e.1, 1.0) && (e.0 - x).hypot(e.1 - y) > 2.0 {
            break;
        }
    }
    if name == "trees" && d.u() < 0.5 && !s.groves.is_empty() {
        // Deep in a grove, or on its edge.
        let g = s.groves[d.i(0, s.groves.len() as i32 - 1) as usize];
        let (b, r) = (d.r(-3.14159, 3.14159), if d.u() < 0.5 { d.r(0.0, (g.2 - 1.2).max(0.0)) } else { g.2 + d.r(-0.6, 0.6) });
        e = ((g.0 + b.cos() * r).clamp(1.5, 62.5), (g.1 + b.sin() * r).clamp(1.5, 62.5));
    }
    if matches!(name, "water" | "bend") && !s.walls.is_empty() {
        // A wall across the line between them, at its middle.
        let (cx, cy) = ((x + e.0) * 0.5, (y + e.1) * 0.5);
        let across = (e.0 - x).abs() > (e.1 - y).abs();
        let len = d.i(6, 20);
        let w = bar(cx as i32 - if across { 0 } else { len / 2 }, cy as i32 - if across { len / 2 } else { 0 }, len, d.i(1, 2), across);
        if clear_of(&Sit { walls: vec![w], ..s.clone() }, x, y, room) && clear_of(&Sit { walls: vec![w], ..s.clone() }, e.0, e.1, 1.0) {
            s.walls[0] = w;
            if name == "bend" && d.u() < 0.5 {
                // An L: a second arm from the first's end, toward the tank.
                let w2 = if across { bar(w.0 as i32 - d.i(3, 8), w.3 as i32 - 1, d.i(4, 9), 1, false) } else { bar(w.2 as i32 - 1, w.1 as i32 - d.i(3, 8), d.i(4, 9), 1, true) };
                if clear_of(&Sit { walls: vec![w2], ..s.clone() }, x, y, room) && clear_of(&Sit { walls: vec![w2], ..s.clone() }, e.0, e.1, 1.0) {
                    s.walls.push(w2);
                    s.water.push(false);
                }
            }
        }
    }
    s.en = tank(d, e.0, e.1);
    if name == "pb-goal" {
        s.en.hp = 0.0;
    }
    if name == "shells" || (name != "pb-goal" && d.u() < 0.15) {
        // The enemy's shell in flight, somewhere within 12 of the tank, heading near it.
        let (b, r) = (d.r(-3.14159, 3.14159), d.r(0.0, 12.0));
        let (sx, sy) = (x + b.cos() * r, y + b.sin() * r);
        let h = (y - sy).atan2(x - sx) + d.r(-0.3, 0.3);
        s.en.shell = Some((sx, sy, h.cos() * SHELL_SPEED_DIRECT_TILES, h.sin() * SHELL_SPEED_DIRECT_TILES));
    }
    let npb = match name {
        "pillboxes" | "pb-goal" | "arena" => d.i(1, 4),
        _ if d.u() < 0.3 => 1,
        _ => 0,
    };
    for _ in 0..npb {
        for _ in 0..50 {
            let (b, r) = (d.r(-3.14159, 3.14159), d.r(2.0, 20.0));
            let (px, py) = (x + b.cos() * r, y + b.sin() * r);
            if !clear_of(&s, px, py, 1.5) || s.groves.iter().any(|g| (px - g.0).hypot(py - g.1) < g.2 + 1.0) {
                continue;
            }
            let hp = if d.u() < 0.15 { 0.0 } else { d.i(1, 4) as f32 * 15.0 };
            let own = [-1, -1, -1, 0, 1][d.i(0, 4) as usize];
            s.pbs.push((px, py, hp, if d.u() < 0.4 { 0 } else { d.i(1, PILLBOX_RELOAD_TICKS as i32) as u16 }, own));
            break;
        }
    }
    s
}

/// A situation on a window of the game's maps: the tank where it can stand (now and then pressed close to what it cannot
/// cross), the enemy 1.5 to 40 tiles off, now and then dead (the route to a pillbox), a shell now and then, and 0 to 3
/// pillboxes on ground a tank can cross outside the trees.
fn on_ground(d: &mut Dice, mut s: Sit) -> Sit {
    static WINDOWS: std::sync::OnceLock<Vec<(String, Vec<u8>)>> = std::sync::OnceLock::new();
    let ws = WINDOWS.get_or_init(crate::onenet_windows::windows);
    let t = ws[d.i(0, ws.len() as i32 - 1) as usize].1.clone();
    let solid = |tx: i32, ty: i32| tx < 0 || ty < 0 || tx >= 64 || ty >= 64 || !Terrain::from_u8(t[(ty * 64 + tx) as usize]).passable();
    let free = |x: f32, y: f32, room: f32| {
        if x < room || y < room || x > ARENA - room || y > ARENA - room {
            return false;
        }
        let (x0, x1, y0, y1) = ((x - room).floor() as i32, (x + room).floor() as i32, (y - room).floor() as i32, (y + room).floor() as i32);
        (y0..=y1).all(|ty| {
            (x0..=x1).all(|tx| {
                if tx < 0 || ty < 0 || tx >= 64 || ty >= 64 || !solid(tx, ty) {
                    return true;
                }
                let ex = (tx as f32 - x).max(x - (tx as f32 + 1.0)).max(0.0);
                let ey = (ty as f32 - y).max(y - (ty as f32 + 1.0)).max(0.0);
                ex.hypot(ey) >= room
            })
        })
    };
    let room = if d.u() < 0.15 { 0.3 } else { 0.8 };
    let (mut x, mut y) = (32.0, 32.0);
    for _ in 0..400 {
        x = d.r(1.0, 63.0);
        y = d.r(1.0, 63.0);
        if free(x, y, room) {
            break;
        }
    }
    s.me = tank(d, x, y);
    let mut e = (x, y);
    for _ in 0..400 {
        let (b, r) = (d.r(-3.14159, 3.14159), d.r(1.5, 40.0));
        let c = (x + b.cos() * r, y + b.sin() * r);
        if free(c.0, c.1, 0.8) && (c.0 - x).hypot(c.1 - y) > 2.0 {
            e = c;
            break;
        }
    }
    s.en = tank(d, e.0, e.1);
    if d.u() < 0.1 {
        s.en.hp = 0.0;
    }
    if s.en.hp > 0.0 && d.u() < 0.15 {
        let (b, r) = (d.r(-3.14159, 3.14159), d.r(0.0, 12.0));
        let (sx, sy) = (x + b.cos() * r, y + b.sin() * r);
        let h = (y - sy).atan2(x - sx) + d.r(-0.3, 0.3);
        s.en.shell = Some((sx, sy, h.cos() * SHELL_SPEED_DIRECT_TILES, h.sin() * SHELL_SPEED_DIRECT_TILES));
    }
    for _ in 0..d.i(0, 3) {
        for _ in 0..50 {
            let (b, r) = (d.r(-3.14159, 3.14159), d.r(2.0, 24.0));
            let (px, py) = (x + b.cos() * r, y + b.sin() * r);
            if !free(px, py, 0.5) || Terrain::from_u8(t[(py.floor() as i32 * 64 + px.floor() as i32) as usize]) == Terrain::Forest {
                continue;
            }
            let hp = if d.u() < 0.15 { 0.0 } else { d.i(1, 4) as f32 * 15.0 };
            let own = [-1, -1, -1, 0, 1][d.i(0, 4) as usize];
            s.pbs.push((px, py, hp, if d.u() < 0.4 { 0 } else { d.i(1, PILLBOX_RELOAD_TICKS as i32) as u16 }, own));
            break;
        }
    }
    s.tiles = Some(t);
    s
}

/// The shell's speed in tiles a second (crucible's SSPEED, treadcore's SHELL_SPEED_DIRECT).
const SHELL_SPEED_DIRECT_TILES: f32 = 40.0;

pub fn situations() -> Vec<Sit> {
    let mut d = Dice(SEED.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let weights = [70, 120, 70, 90, 60, 120, 120, 60, 90, 100, 300];
    let total: usize = weights.iter().sum();
    assert_eq!(total, COUNT);
    let mut v = Vec::new();
    for (c, n) in weights.iter().enumerate() {
        for _ in 0..*n {
            v.push(situation(&mut d, c));
        }
    }
    // The reward sense's crates, on dice of their own so every situation is otherwise the one it was: a third of the
    // situations of every class have one to four, some in the tank's sight (VISION) and some past it, some empty.
    let mut cd = Dice(SEED.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
    for (i, s) in v.iter_mut().enumerate() {
        if i % 3 != 0 {
            continue;
        }
        for _ in 0..cd.i(1, CRATES as i32) {
            let (b, r) = (cd.r(-3.14159, 3.14159), cd.r(0.5, 14.0));
            s.crates.push((s.me.x + b.cos() * r, s.me.y + b.sin() * r, if cd.u() < 0.15 { 0.0 } else { cd.i(1, 8) as f32 }));
        }
    }
    v
}

pub fn fixture_bytes(sits: &[Sit]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(MAGIC);
    for v in [sits.len() as u32, REC as u32, NIN as u32] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    for s in sits {
        for v in s.record() {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    for s in sits {
        match &s.tiles {
            Some(t) => b.extend_from_slice(t),
            None => b.extend(std::iter::repeat(0u8).take(64 * 64)),
        }
    }
    b
}

/// Treadcore's 71 for each situation: OneNetBrain::inputs on the map and observation, a fresh brain each (its first
/// step: the route worked out, as crucible's nav_refresh at a tank's first step).
pub fn treadcore_inputs(sits: &[Sit]) -> Vec<Vec<f32>> {
    let w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
    sits.iter()
        .map(|s| {
            let map = s.map(&w.map);
            let obs = s.observation(&w);
            let mut b = OneNetBrain::new("parity", OneNet::new(NIN, 48, 6, vec![0.0; crate::onenet::nw_of(NIN, 48, 6)]).unwrap());
            b.set_mem(s.me.mem);
            b.inputs(&obs, &map).map(|(x, _)| x).unwrap_or_else(|| vec![f32::NAN; NIN])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn onenet_sense_fixture() {
        let path = std::env::var("ONENET_SENSE_FIXTURE").expect("ONENET_SENSE_FIXTURE: where to write the fixture");
        let sits = situations();
        std::fs::write(&path, fixture_bytes(&sits)).unwrap();
        println!("senses: {} situations ({} floats each) at {}", sits.len(), REC, path);
    }

    #[test]
    fn every_situation_reads_in_treadcore() {
        let sits = situations();
        let xs = treadcore_inputs(&sits);
        assert!(xs.iter().all(|x| x.len() == NIN && x.iter().all(|v| v.is_finite())));
    }

    #[test]
    #[ignore]
    fn onenet_sense_parity() {
        let fx = std::env::var("ONENET_SENSE_FIXTURE").expect("ONENET_SENSE_FIXTURE");
        let out = std::env::var("ONENET_SENSE_CUDA").expect("ONENET_SENSE_CUDA: crucible's --parity-senses output");
        let sits = situations();
        assert_eq!(std::fs::read(&fx).unwrap(), fixture_bytes(&sits), "the fixture on disk is not this seed's");
        let b = std::fs::read(&out).unwrap();
        assert_eq!(&b[..8], OUT_MAGIC);
        let n = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
        assert_eq!((n, u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize), (sits.len(), NIN));
        let gpu: Vec<f32> = b[16..].chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        let cpu = treadcore_inputs(&sits);
        let mut tsv = String::from("sit\tclass\twater\tinput\tname\tcrucible\ttreadcore\n");
        // Per input: worst |difference| and situations past 1e-4, the exact classes and the modelled apart.
        let mut worst = [[0.0f32; 2]; NIN];
        let mut over = [[0usize; 2]; NIN];
        for (k, s) in sits.iter().enumerate() {
            let e = if exact(s.class) { 0 } else { 1 };
            for i in 0..NIN {
                let (g, c) = (gpu[k * NIN + i], cpu[k][i]);
                let dd = (g - c).abs();
                worst[i][e] = worst[i][e].max(dd);
                if dd > 1e-4 {
                    over[i][e] += 1;
                }
                tsv.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", k, CLASSES[s.class], s.water.iter().filter(|w| **w).count(), i, name(i), g, c));
            }
        }
        if let Ok(p) = std::env::var("ONENET_SENSE_TSV") {
            std::fs::write(p, tsv).unwrap();
        }
        let ne = sits.iter().filter(|s| exact(s.class)).count();
        println!("senses: {} situations, {} in tile-exact classes, {} modelled (pillars, groves, training's arena)", sits.len(), ne, sits.len() - ne);
        println!("{:>3} {:<26} {:>10} {:>6} {:>10} {:>6}", "i", "input", "exact max", ">1e-4", "model max", ">1e-4");
        for i in 0..NIN {
            println!("{:>3} {:<26} {:>10.2e} {:>6} {:>10.2e} {:>6}", i, name(i), worst[i][0], over[i][0], worst[i][1], over[i][1]);
        }
    }
}
