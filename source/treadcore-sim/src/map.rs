//! The map: a 128 x 128 grid of terrain, generated from a seed, with
//! sixteen starts around the edge, a depot near each start and one in
//! the middle.
//!
//! Terrain does three things: it sets how fast a tank moves, it hides a
//! tank from eyes that are not directly over it, and water stops a tank
//! dead. Drones ignore all of it. That asymmetry is most of the game's
//! texture: the ground is the tank's problem, the air is the drones'.

use crate::rules::{DEPOSIT_STOCK, WELL_STOCK};
use crate::{PlayerId, Rng, StructureKind, MAX_PLAYERS, V2};
use serde::{Deserialize, Serialize};

/// The generated map's size: 128 tiles of 25 m is a 3.2 km island. A
/// map file declares its own `size` (1 to 1024; the prior art's maps are 256)
/// and the world is built at the size it reads.
pub const MAP_W: usize = 128;
pub const MAP_H: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Terrain {
    Grass = 0,
    Forest = 1,
    Road = 2,
    Water = 3,
    Bridge = 4,
    Rubble = 5,
    Depot = 6,
    /// Built by the squad. Impassable; blocks a direct shot and a
    /// pillbox's line; an indirect splash knocks it down to rubble.
    Wall = 7,
    /// Foundations: industrial ground, the only ground a structure is
    /// built on (roadmap step 10a), so the map decides where an
    /// economy can be. Driven on as a road.
    Pad = 8,
    /// A hardened wall: as a wall, but a splash cracks it to a plain
    /// wall rather than rubble, so it takes two. Two material.
    Concrete = 9,
}

impl Terrain {
    pub fn from_u8(v: u8) -> Terrain {
        match v {
            1 => Terrain::Forest,
            2 => Terrain::Road,
            3 => Terrain::Water,
            4 => Terrain::Bridge,
            5 => Terrain::Rubble,
            6 => Terrain::Depot,
            7 => Terrain::Wall,
            8 => Terrain::Pad,
            9 => Terrain::Concrete,
            _ => Terrain::Grass,
        }
    }
    /// Time to cross, relative to grass.
    pub fn move_cost(self) -> f32 {
        match self {
            Terrain::Road | Terrain::Pad => 0.6,
            Terrain::Grass | Terrain::Depot | Terrain::Bridge => 1.0,
            Terrain::Rubble => 1.5,
            Terrain::Forest => 1.8,
            Terrain::Water | Terrain::Wall | Terrain::Concrete => f32::INFINITY,
        }
    }
    pub fn passable(self) -> bool {
        !matches!(self, Terrain::Water | Terrain::Wall | Terrain::Concrete)
    }
    /// A wall of either kind.
    pub fn is_wall(self) -> bool {
        matches!(self, Terrain::Wall | Terrain::Concrete)
    }
    /// Blocks a flat shot: forest hides what is in it and what is
    /// behind it; a wall is a wall.
    pub fn blocks_fire(self) -> bool {
        matches!(self, Terrain::Forest | Terrain::Wall | Terrain::Concrete)
    }
}

/// Who owns a depot at the start. `ByStart` is the generator's rule:
/// the i-th depot belongs to the i-th seat, if seated. A map file may
/// say `neutral` or a seat instead.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum DepotOwner {
    ByStart,
    Neutral,
    Seat(PlayerId),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapDepot {
    pub pos: V2,
    pub owner: DepotOwner,
}

/// A pillbox as the map places it: where, and whose at the start
/// (None is neutral, the prior art's default).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapPillbox {
    pub pos: V2,
    pub owner: Option<PlayerId>,
}

/// A structure as the map places it (roadmap step 10b): where, what,
/// and whose at the start (None is neutral).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapStructure {
    pub pos: V2,
    pub kind: StructureKind,
    pub owner: Option<PlayerId>,
}

/// A deposit of ore as the map places it (game 6): where, and how much
/// there is, which is all there will be.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapDeposit {
    pub pos: V2,
    pub stock: u16,
}

/// A well of oil as the map places it (game 7), as a deposit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapWell {
    pub pos: V2,
    pub stock: u16,
}

/// A crate as the map places it (game 13): `crate x y [shells material ore oil]`. A crate a map lays lies until a tank
/// takes it (a destroyed tank's lies `CRATE_TICKS`): the small proving ground's trails and caches (Paul, 17 December
/// 2026: "the world should spawn with crates and walls").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapCrate {
    pub pos: V2,
    pub shells: u16,
    pub material: u8,
    pub ore: u8,
    pub oil: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Map {
    pub w: usize,
    pub h: usize,
    pub seed: u64,
    /// THE SCALE (the plan of 2 November, chapter 9): metres a tile, 25 when a file does not say,
    /// and how many real seconds a game second stands for, 6 when it does not. They change no rule:
    /// they label, so the window can show real units and say whether a map is a field (under 100 m
    /// a tile, where `rules::physical` holds) or a theatre (europe at 320 tiles is a continent).
    #[serde(default = "default_scale")]
    pub scale_m: f32,
    #[serde(default = "default_tempo")]
    pub tempo: f32,
    /// Row-major, `h` rows of `w`. u8 so a snapshot of the whole map is
    /// 16 KiB and a diff is the cells that changed.
    pub cells: Vec<u8>,
    pub starts: Vec<V2>,
    pub depots: Vec<MapDepot>,
    /// Pillboxes at the start. Generated maps place neutral ones: one
    /// on each spoke between a start's depot and the centre, and four
    /// around the centre. A map file may give owners.
    pub pillboxes: Vec<MapPillbox>,
    /// Structures at the start: none on a generated island unless it
    /// is industrialised; a map file places its own.
    #[serde(default)]
    pub structures: Vec<MapStructure>,
    /// Deposits of ore (game 6): none on a generated island unless the
    /// match is industrial (`seed_deposits`); a map file places its own.
    #[serde(default)]
    pub deposits: Vec<MapDeposit>,
    /// Wells of oil (game 7), as the deposits.
    #[serde(default)]
    pub wells: Vec<MapWell>,
    /// Crates at the start (game 13): none on a generated island; a map file places its own.
    #[serde(default)]
    pub crates: Vec<MapCrate>,
    /// The land's regions (`Regions`), worked out when a route first
    /// asks and forgotten when a tile changes whether it can be driven.
    #[serde(skip)]
    pub regions: Regions,
    /// Which map this is and how often its cells have changed (`Edits`),
    /// for a route cache that cannot go stale.
    #[serde(skip)]
    pub edits: Edits,
}

/// Why a map file was refused, with the line it happened on.
#[derive(Clone, Debug, PartialEq)]
pub struct MapError {
    pub line: usize,
    pub msg: String,
}

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.msg)
    }
}

impl std::error::Error for MapError {}

/// The one character per terrain in a map file. Chosen to read as the
/// ground does in a terminal: `.` open, `T` trees, `=` road, `~` water,
/// `+` bridge, `%` rubble, `D` depot, `W` wall, `_` pad, `H` concrete.
impl Terrain {
    pub fn glyph(self) -> char {
        match self {
            Terrain::Grass => '.',
            Terrain::Forest => 'T',
            Terrain::Road => '=',
            Terrain::Water => '~',
            Terrain::Bridge => '+',
            Terrain::Rubble => '%',
            Terrain::Depot => 'D',
            Terrain::Wall => 'W',
            Terrain::Pad => '_',
            Terrain::Concrete => 'H',
        }
    }
    pub fn from_glyph(c: char) -> Option<Terrain> {
        Some(match c {
            '.' => Terrain::Grass,
            'T' => Terrain::Forest,
            '=' => Terrain::Road,
            '~' => Terrain::Water,
            '+' => Terrain::Bridge,
            '%' => Terrain::Rubble,
            'D' => Terrain::Depot,
            'W' => Terrain::Wall,
            '_' => Terrain::Pad,
            'H' => Terrain::Concrete,
            _ => return None,
        })
    }
}


/// Which land region each tile is in: tiles a tank can drive, joined
/// four ways (a diagonal step needs both of its sides drivable, so it
/// joins nothing four ways does not), numbered from 1; 0 cannot be
/// driven. A route between two regions is refused without a search: on
/// the world map a fifth of the routes the tanks asked had no way, and
/// each searched its whole continent first. Not part of the map's
/// equality or its wire form: it follows from the cells.
#[derive(Clone, Default)]
pub struct Regions(std::sync::OnceLock<Vec<u32>>);

impl PartialEq for Regions {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for Regions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.get().is_some() { "Regions(worked out)" } else { "Regions(not yet)" })
    }
}

/// A map instance's id (fresh for every map made, read or cloned) and
/// a count of its cell changes: a route kept under both is the route
/// the map would give again. Not part of the map's equality or its wire
/// form.
pub struct Edits {
    pub id: u64,
    pub n: u64,
}

static MAP_IDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Default for Edits {
    fn default() -> Self {
        Edits { id: MAP_IDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed), n: 0 }
    }
}

impl Clone for Edits {
    /// A clone is another map from here on: a fresh id.
    fn clone(&self) -> Self {
        Edits::default()
    }
}

impl PartialEq for Edits {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for Edits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Edits({}, {})", self.id, self.n)
    }
}

/// Routes `Map::route_kept` has found, per thread: (map id, edits, from
/// tile, to tile, afloat) to the route.
type RouteKey = (u64, u64, (i32, i32), (i32, i32), bool);
thread_local! {
    static ROUTES: std::cell::RefCell<std::collections::HashMap<RouteKey, Vec<V2>>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The tiles `Map::terrain_near` (pads) and `Map::launch_sites` (water
/// by a bank) can answer with, per thread: (map id, edits, which) to the
/// tiles, in row order. Both are few on most maps, so a scan of the
/// square round a tank finds none to stop on, and every bot's
/// observation asks every tick (LR 91).
type SitesKey = (u64, u64, u8);
const SITES_LAUNCH: u8 = u8::MAX;
thread_local! {
    static SITES: std::cell::RefCell<std::collections::HashMap<SitesKey, std::rc::Rc<Vec<u32>>>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

thread_local! {
    /// The near-tile reads (`launch_sites`, `terrain_near`, `shore_from`) kept by the map's
    /// edits and the exact point asked from: a tank standing still asks the same each tick.
    static NEAR: std::cell::RefCell<std::collections::HashMap<(u64, u64, u8, u32, u32, u32, usize), Vec<V2>>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

impl Map {
    fn near_kept(&self, kind: u8, around: V2, radius: f32, n: usize, read: impl FnOnce() -> Vec<V2>) -> Vec<V2> {
        let key = (self.edits.id, self.edits.n, kind, around.x.to_bits(), around.y.to_bits(), radius.to_bits(), n);
        if let Some(v) = NEAR.with(|c| c.borrow().get(&key).cloned()) {
            return v;
        }
        let v = read();
        NEAR.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= 4096 {
                c.clear();
            }
            c.insert(key, v.clone());
        });
        v
    }
}

impl Map {
    /// The tiles `keep` takes, in row order, kept under `which` until
    /// the map changes.
    fn sites(&self, which: u8, keep: impl Fn(i32, i32) -> bool) -> std::rc::Rc<Vec<u32>> {
        let key = (self.edits.id, self.edits.n, which);
        if let Some(l) = SITES.with(|c| c.borrow().get(&key).cloned()) {
            return l;
        }
        let mut l = Vec::new();
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if keep(x, y) {
                    l.push(y as u32 * self.w as u32 + x as u32);
                }
            }
        }
        let l = std::rc::Rc::new(l);
        SITES.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= 64 {
                c.clear();
            }
            c.insert(key, l.clone());
        });
        l
    }

    /// `route_by` with no danger, kept: the same route for the same
    /// tiles on the same cells, without the search again. The brain's
    /// look ahead (`drive_path`) asks the route to a move's end several
    /// times a think, and on the world map that end is hundreds of
    /// tiles off.
    pub fn route_kept(&self, a: V2, b: V2, afloat: bool) -> Vec<V2> {
        let key = (self.edits.id, self.edits.n, a.tile(), b.tile(), afloat);
        if let Some(mut r) = ROUTES.with(|c| c.borrow().get(&key).cloned()) {
            // The route ends at b itself, not its tile's centre.
            if let Some(last) = r.last_mut() {
                *last = b;
            }
            return r;
        }
        let r = self.route_by(a, b, afloat, |_| 0.0);
        ROUTES.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= 4096 {
                c.clear();
            }
            c.insert(key, r.clone());
        });
        r
    }

    /// The land regions, worked out on first use.
    fn regions(&self) -> &[u32] {
        self.regions.0.get_or_init(|| {
            let mut label = vec![0u32; self.w * self.h];
            let mut next = 0u32;
            let mut stack = Vec::new();
            for i0 in 0..self.w * self.h {
                if label[i0] != 0 || !Terrain::from_u8(self.cells[i0]).passable() {
                    continue;
                }
                next += 1;
                label[i0] = next;
                stack.push(i0);
                while let Some(i) = stack.pop() {
                    let (x, y) = (i % self.w, i / self.w);
                    let mut visit = |j: usize| {
                        if label[j] == 0 && Terrain::from_u8(self.cells[j]).passable() {
                            label[j] = next;
                            stack.push(j);
                        }
                    };
                    if x > 0 { visit(i - 1); }
                    if x + 1 < self.w { visit(i + 1); }
                    if y > 0 { visit(i - self.w); }
                    if y + 1 < self.h { visit(i + self.w); }
                }
            }
            label
        })
    }

    /// The regions are out of date: a tile changed whether it can be
    /// driven.
    fn forget_regions(&mut self) {
        self.regions = Regions::default();
    }

    /// A cell changed: routes kept before are not this map's now.
    fn edited(&mut self) {
        self.edits.n += 1;
    }
}

impl Map {
    pub fn generate(seed: u64) -> Map {
        let (w, h) = (MAP_W, MAP_H);
        let mut rng = Rng::new(seed);
        let mut cells = vec![Terrain::Grass as u8; w * h];
        let noise = Noise::new(&mut rng);

        // Forest: thresholded smooth noise, so it comes in clumps and belts
        // rather than speckles. The frequency scales with the map so a
        // belt is the same number of tiles wide at any size.
        let f = 0.045 * 128.0 / w as f32;
        for y in 0..h {
            for x in 0..w {
                let n = noise.at(x as f32 * f, y as f32 * f);
                if n > 0.58 {
                    cells[y * w + x] = Terrain::Forest as u8;
                }
            }
        }
        // A river: a wandering line from one edge to the opposite one, two
        // or three tiles wide, with a lake where it bends hardest.
        let vertical = rng.below(2) == 0;
        let (across, along) = if vertical { (w as f32, h) } else { (h as f32, w) };
        let mut p = rng.range(across * 0.234375, across * 0.765625); // 30..98 of 128, as on day one
        for i in 0..along {
            p += rng.range(-1.2, 1.2) + (across * 0.5 - p) * 0.01;
            let width = 1.5 + (noise.at(i as f32 * 0.1, 7.7) * 2.0);
            for d in -3..=3 {
                let q = p + d as f32;
                if (q - p).abs() <= width {
                    let (x, y) = if vertical { (q as i32, i as i32) } else { (i as i32, q as i32) };
                    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                        cells[y as usize * w + x as usize] = Terrain::Water as u8;
                    }
                }
            }
        }
        // Starts: sixteen, around the edge, pulled in from it. Ordered so
        // that a scenario of four gets the four sides, of eight the sides
        // and the corners, of sixteen the lot: a game of any size is
        // spread out. Depots: a few tiles toward the centre from each
        // start, plus the centre itself.
        let inset = 10.0;
        let (lo, mid, hi) = (inset, w as f32 * 0.5, w as f32 - inset);
        let q1 = lo + (hi - lo) * 0.25;
        let q3 = lo + (hi - lo) * 0.75;
        let starts = vec![
            V2::new(mid, lo), // north
            V2::new(hi, mid), // east
            V2::new(mid, hi), // south
            V2::new(lo, mid), // west
            V2::new(hi, lo),  // north-east corner
            V2::new(hi, hi),  // south-east
            V2::new(lo, hi),  // south-west
            V2::new(lo, lo),  // north-west
            V2::new(q1, lo),  // the eight in between, clockwise from north
            V2::new(q3, lo),
            V2::new(hi, q1),
            V2::new(hi, q3),
            V2::new(q3, hi),
            V2::new(q1, hi),
            V2::new(lo, q3),
            V2::new(lo, q1),
        ];
        let center = V2::new(w as f32 * 0.5, h as f32 * 0.5);
        let mut depots: Vec<MapDepot> = starts.iter().map(|s| MapDepot { pos: s.lerp(center, 0.18), owner: DepotOwner::ByStart }).collect();
        depots.push(MapDepot { pos: center, owner: DepotOwner::ByStart });
        // Pillboxes: a third of the way in on every spoke (ten tiles
        // past the start's depot, eight short of where a bot stands to
        // fire), and a square of four round the centre depot. All
        // neutral: The prior art's, shooting at everyone until someone's squad
        // takes them.
        let mut pillboxes: Vec<MapPillbox> = starts.iter().map(|s| MapPillbox { pos: s.lerp(center, 0.36), owner: None }).collect();
        let ring = 9.0 * w as f32 / 128.0;
        for (dx, dy) in [(ring, 0.0), (-ring, 0.0), (0.0, ring), (0.0, -ring)] {
            pillboxes.push(MapPillbox { pos: center + V2::new(dx, dy), owner: None });
        }

        let mut map = Map { w, h, seed, scale_m: default_scale(), tempo: default_tempo(), cells, starts: starts.clone(), depots: depots.clone(), pillboxes: pillboxes.clone(), structures: Vec::new(), deposits: Vec::new(), wells: Vec::new(), crates: Vec::new(), regions: Regions::default(), edits: Edits::default() };

        // Roads: the four sides to the centre, and a ring road round the
        // edge through every start, so each start reaches a spoke. Roads
        // bridge the river where they cross it.
        for s in &starts[..4] {
            map.road(*s, center, &mut rng);
        }
        let ring = [0usize, 8, 4, 10, 1, 11, 5, 12, 2, 13, 6, 14, 3, 15, 7, 9];
        for i in 0..ring.len() {
            let a = starts[ring[i]];
            let b = starts[ring[(i + 1) % ring.len()]];
            map.road(a, b, &mut rng);
        }
        // Clear the ground around starts, depots and pillboxes, then
        // stamp depots.
        for s in starts.iter().chain(depots.iter().map(|d| &d.pos)) {
            map.clear_disc(*s, 3.0);
        }
        for p in &pillboxes {
            map.clear_disc(p.pos, 1.5);
        }

        for d in &depots {
            map.stamp(d.pos, 1, Terrain::Depot);
        }
        map
    }

    /// Give the map an economy (roadmap step 10f): a zone of pads
    /// half way along each start's spoke to the centre, with a neutral
    /// power plant and refinery on it and room for three more, and a
    /// zone either side of the centre with a power plant and a data
    /// centre. Forest and water under a pad are cleared; a pad is
    /// ground. The generated island has none of this unless asked, so
    /// every proof on it reads as before.
    pub fn industrialise(&mut self) {
        self.edited();
        let c = self.center();
        let starts = self.starts.clone();
        let zone = |m: &mut Map, at: V2, w: i32, h: i32| {
            let (cx, cy) = at.tile();
            for y in cy..cy + h {
                for x in cx..cx + w {
                    if m.in_tile(x, y) {
                        m.cells[y as usize * m.w + x as usize] = Terrain::Pad as u8;
                    }
                }
            }
        };
        let tile = |p: V2| V2::new(p.x.floor() + 0.5, p.y.floor() + 0.5);
        for s in &starts {
            let at = tile(s.lerp(c, 0.5)) - V2::new(1.0, 1.0);
            if self.depots.iter().any(|d| d.pos.dist(at) < 4.0) || self.pillboxes.iter().any(|p| p.pos.dist(at) < 3.0) {
                continue;
            }
            zone(self, at, 3, 3);
            self.structures.push(MapStructure { pos: at, kind: StructureKind::Power, owner: None });
            self.structures.push(MapStructure { pos: at + V2::new(2.0, 2.0), kind: StructureKind::Refinery, owner: None });
        }
        for dy in [-5.0f32, 4.0] {
            let at = tile(c + V2::new(-1.0, dy));
            zone(self, at, 3, 2);
            self.structures.push(MapStructure { pos: at, kind: StructureKind::Power, owner: None });
            self.structures.push(MapStructure { pos: at + V2::new(2.0, 0.0), kind: StructureKind::DataCentre, owner: None });
        }
    }

    /// Game 6: the ore of an industrial match on a map that places none.
    /// One deposit for every second start, on the nearest open ground
    /// six tenths of the way from that start to the centre: between two
    /// bases rather than at either, so each is a place to hold, and fewer
    /// of them than sides. `DEPOSIT_STOCK` each.
    pub fn seed_deposits(&mut self) {
        let c = self.center();
        let starts = self.starts.clone();
        for s in starts.iter().step_by(2) {
            let want = s.lerp(c, 0.6);
            let open = |x: i32, y: i32| {
                let t = self.at_tile(x as usize, y as usize);
                t == Terrain::Grass || t == Terrain::Rubble || t == Terrain::Road
            };
            let Some(at) = self.nearest_tiles(want, 8.0, 1, open, None).first().copied() else { continue };
            if self.depots.iter().any(|d| d.pos.dist(at) < 4.0) || self.deposits.iter().any(|d| d.pos.dist(at) < 6.0) {
                continue;
            }
            self.deposits.push(MapDeposit { pos: at, stock: DEPOSIT_STOCK });
        }
    }

    /// Game 7: the oil, the same way, for the other starts.
    pub fn seed_wells(&mut self) {
        let c = self.center();
        let starts = self.starts.clone();
        for s in starts.iter().skip(1).step_by(2) {
            let want = s.lerp(c, 0.6);
            let open = |x: i32, y: i32| {
                let t = self.at_tile(x as usize, y as usize);
                t == Terrain::Grass || t == Terrain::Rubble || t == Terrain::Road
            };
            let Some(at) = self.nearest_tiles(want, 8.0, 1, open, None).first().copied() else { continue };
            if self.depots.iter().any(|d| d.pos.dist(at) < 4.0) || self.deposits.iter().any(|d| d.pos.dist(at) < 3.0) || self.wells.iter().any(|d| d.pos.dist(at) < 6.0) {
                continue;
            }
            self.wells.push(MapWell { pos: at, stock: WELL_STOCK });
        }
        // One start: the well goes where the second would have put it, across the centre.
        if self.wells.is_empty() {
            if let Some(s) = starts.first() {
                let want = c + (c - s.lerp(c, 0.6));
                let open = |x: i32, y: i32| {
                    let t = self.at_tile(x as usize, y as usize);
                    t == Terrain::Grass || t == Terrain::Rubble || t == Terrain::Road
                };
                if let Some(at) = self.nearest_tiles(want, 8.0, 1, open, None).first().copied() {
                    if !self.deposits.iter().any(|d| d.pos.dist(at) < 3.0) {
                        self.wells.push(MapWell { pos: at, stock: WELL_STOCK });
                    }
                }
            }
        }
    }

    fn road(&mut self, a: V2, b: V2, rng: &mut Rng) {
        self.forget_regions();
        self.edited();
        // A gently wobbling walk from a to b, one tile wide.
        let steps = (a.dist(b) * 1.5) as usize + 1;
        let mut wobble = 0.0f32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            wobble = (wobble + rng.range(-0.3, 0.3)) * 0.95;
            let perp = V2::new(-(b - a).norm().y, (b - a).norm().x).scale(wobble * 3.0 * (t * std::f32::consts::PI).sin());
            let p = a.lerp(b, t) + perp;
            let (x, y) = p.tile();
            if self.in_tile(x, y) {
                let i = y as usize * self.w + x as usize;
                if self.cells[i] == Terrain::Water as u8 {
                    // A bridge is a plus of tiles, not a line: the walk
                    // steps two-thirds of a tile and a one-tile bridge
                    // can come out diagonal, which the pathfinder (rightly)
                    // refuses to cross.
                    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (bx, by) = (x + dx, y + dy);
                        if self.in_tile(bx, by) {
                            let j = by as usize * self.w + bx as usize;
                            if self.cells[j] == Terrain::Water as u8 {
                                self.cells[j] = Terrain::Bridge as u8;
                            }
                        }
                    }
                } else {
                    self.cells[i] = Terrain::Road as u8;
                }
            }
        }
    }

    fn clear_disc(&mut self, c: V2, r: f32) {
        self.forget_regions();
        self.edited();
        for y in 0..self.h {
            for x in 0..self.w {
                if V2::new(x as f32 + 0.5, y as f32 + 0.5).dist(c) <= r {
                    let i = y * self.w + x;
                    if self.cells[i] == Terrain::Forest as u8 || self.cells[i] == Terrain::Water as u8 {
                        self.cells[i] = Terrain::Grass as u8;
                    }
                }
            }
        }
    }

    fn stamp(&mut self, c: V2, half: i32, t: Terrain) {
        self.forget_regions();
        self.edited();
        let (cx, cy) = c.tile();
        for y in cy - half..=cy + half {
            for x in cx - half..=cx + half {
                if self.in_tile(x, y) {
                    self.cells[y as usize * self.w + x as usize] = t as u8;
                }
            }
        }
    }

    /// A shell landing turns grass and forest to rubble and roads to
    /// rubble; the map remembers the fight.
    pub fn crater(&mut self, at: V2) {
        self.edited();
        let (cx, cy) = at.tile();
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, y) = (cx + dx, cy + dy);
            if self.in_tile(x, y) {
                let i = y as usize * self.w + x as usize;
                let t = Terrain::from_u8(self.cells[i]);
                if matches!(t, Terrain::Grass | Terrain::Forest | Terrain::Road) {
                    self.cells[i] = Terrain::Rubble as u8;
                }
            }
        }
    }

    pub fn in_tile(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h
    }
    pub fn in_bounds(&self, p: V2) -> bool {
        p.x >= 0.0 && p.y >= 0.0 && p.x < self.w as f32 && p.y < self.h as f32
    }
    pub fn at(&self, p: V2) -> Terrain {
        let (x, y) = p.tile();
        if self.in_tile(x, y) {
            Terrain::from_u8(self.cells[y as usize * self.w + x as usize])
        } else {
            Terrain::Water
        }
    }
    pub fn at_tile(&self, x: usize, y: usize) -> Terrain {
        Terrain::from_u8(self.cells[y * self.w + x])
    }
    pub fn move_cost(&self, p: V2) -> f32 {
        self.at(p).move_cost()
    }
    pub fn center(&self) -> V2 {
        V2::new(self.w as f32 * 0.5, self.h as f32 * 0.5)
    }

    /// Line of sight for direct fire: no forest or wall tile between
    /// (forest hides what is in it, and blocks what is behind it).
    pub fn line_clear(&self, a: V2, b: V2) -> bool {
        let n = (a.dist(b) * 2.0).ceil().max(1.0) as usize;
        for i in 1..n {
            let p = a.lerp(b, i as f32 / n as f32);
            if self.at(p).blocks_fire() {
                return false;
            }
        }
        true
    }

    /// Set one tile. Returns the index, for the event that tells
    /// clients their copy changed.
    pub fn set(&mut self, at: V2, t: Terrain) -> Option<usize> {
        let (x, y) = at.tile();
        if self.in_tile(x, y) {
            let i = y as usize * self.w + x as usize;
            if Terrain::from_u8(self.cells[i]).passable() != t.passable() {
                self.forget_regions();
            }
            if self.cells[i] != t as u8 {
                self.edited();
            }
            self.cells[i] = t as u8;
            Some(i)
        } else {
            None
        }
    }

    /// The centre of the tile `p` is in.
    pub fn tile_centre(p: V2) -> V2 {
        let (x, y) = p.tile();
        V2::new(x as f32 + 0.5, y as f32 + 0.5)
    }

    /// Up to `n` forest tile centres nearest `around`, within `radius`:
    /// what a crew can see of the trees, for a Brain that has no map.
    /// Beaches for a tank afloat at `around`, for a Brain with no map:
    /// along each of `rays` headings, the first land tile (not a bridge)
    /// within `radius` reached over water, as its centre. One per
    /// heading at most, so the list spreads round the compass and a
    /// bot can pick the one away from the guns.
    pub fn shore_from(&self, around: V2, radius: f32, rays: usize) -> Vec<V2> {
        self.near_kept(u8::MAX - 1, around, radius, rays, || self.shore_from_read(around, radius, rays))
    }

    fn shore_from_read(&self, around: V2, radius: f32, rays: usize) -> Vec<V2> {
        let mut out: Vec<V2> = Vec::new();
        for i in 0..rays {
            let dir = V2::from_heading(i as f32 * std::f32::consts::TAU / rays as f32);
            let mut r = 1.0;
            while r <= radius {
                let p = around + dir.scale(r);
                if !self.in_bounds(p) {
                    break;
                }
                let t = self.at(p);
                if t != Terrain::Water {
                    if t.passable() && t != Terrain::Bridge {
                        let c = Map::tile_centre(p);
                        if !out.iter().any(|q| q.tile() == c.tile()) {
                            out.push(c);
                        }
                    }
                    break;
                }
                r += 0.5;
            }
        }
        out
    }

    /// Where a squad could build a boat near `around`, for a Brain with
    /// no map: water tiles beside a bank a squad can stand on (land, not
    /// a bridge), within `radius`, the `n` nearest as tile centres.
    pub fn launch_sites(&self, around: V2, radius: f32, n: usize) -> Vec<V2> {
        self.near_kept(u8::MAX, around, radius, n, || self.launch_sites_read(around, radius, n))
    }

    fn launch_sites_read(&self, around: V2, radius: f32, n: usize) -> Vec<V2> {
        let bank = |x: i32, y: i32| {
            self.at_tile(x as usize, y as usize) == Terrain::Water
                && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    self.in_tile(nx, ny) && { let t = self.at_tile(nx as usize, ny as usize); t.passable() && t != Terrain::Bridge }
                })
        };
        let sites = self.sites(SITES_LAUNCH, bank);
        self.nearest_tiles(around, radius, n, bank, Some(&sites))
    }

    pub fn forest_near(&self, around: V2, radius: f32, n: usize) -> Vec<V2> {
        self.terrain_near(Terrain::Forest, around, radius, n)
    }

    /// The `n` nearest tiles of one terrain within `radius`, as tile
    /// centres, nearest first.
    pub fn terrain_near(&self, terrain: Terrain, around: V2, radius: f32, n: usize) -> Vec<V2> {
        self.near_kept(terrain as u8, around, radius, n, || self.terrain_near_read(terrain, around, radius, n))
    }

    fn terrain_near_read(&self, terrain: Terrain, around: V2, radius: f32, n: usize) -> Vec<V2> {
        let keep = |x: i32, y: i32| self.at_tile(x as usize, y as usize) == terrain;
        // Pads are few: their list. Forest and the rest are many: the
        // rings, which stop early among them.
        let sites = (terrain == Terrain::Pad).then(|| self.sites(terrain as u8, keep));
        self.nearest_tiles(around, radius, n, keep, sites.as_deref().map(|l| l.as_slice()))
    }

    /// The `n` nearest tiles that `keep` takes within `radius` of
    /// `around`, as tile centres, nearest first, ties in row order: as a
    /// scan of the whole square sorted by distance would give them. The
    /// square is read in rings outward from `around`'s tile and the read
    /// stops once no further ring can hold a nearer tile: a tile k rings
    /// out is at least k - 0.5 off. Every bot's observation asks this
    /// each tick (LR 91). Given `sites`, every tile `keep` takes in row
    /// order, the read is of those in the square instead when they are
    /// fewer than its tiles.
    fn nearest_tiles(&self, around: V2, radius: f32, n: usize, keep: impl Fn(i32, i32) -> bool, sites: Option<&[u32]>) -> Vec<V2> {
        let (cx, cy) = around.tile();
        let r = radius.ceil() as i32;
        let (x0, x1) = ((cx - r).max(0), (cx + r).min(self.w as i32 - 1));
        let (y0, y1) = ((cy - r).max(0), (cy + r).min(self.h as i32 - 1));
        let mut out: Vec<(f32, usize)> = Vec::new();
        let order = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        let square = ((x1 - x0 + 1).max(0) * (y1 - y0 + 1).max(0)) as usize;
        if let Some(sites) = sites.filter(|l| l.len() < square) {
            // The list is in row order: only its rows y0 to y1 can be in the square, and they
            // are one run of it, found by halving (the same tiles in the same order).
            let (lo, hi) = (y0.max(0) as u32 * self.w as u32, (y1 + 1).max(0) as u32 * self.w as u32);
            let sites = &sites[sites.partition_point(|&i| i < lo)..sites.partition_point(|&i| i < hi)];
            for &i in sites {
                let (x, y) = ((i as usize % self.w) as i32, (i as usize / self.w) as i32);
                if (x0..=x1).contains(&x) && (y0..=y1).contains(&y) {
                    let d = V2::new(x as f32 + 0.5, y as f32 + 0.5).dist(around);
                    if d <= radius {
                        out.push((d, i as usize));
                    }
                }
            }
            out.sort_by(order);
            return out.into_iter().take(n).map(|(_, i)| V2::new((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5)).collect();
        }
        let take = |x: i32, y: i32, out: &mut Vec<(f32, usize)>| {
            if keep(x, y) {
                let d = V2::new(x as f32 + 0.5, y as f32 + 0.5).dist(around);
                if d <= radius {
                    out.push((d, y as usize * self.w + x as usize));
                }
            }
        };
        for k in 0..=r {
            if k == 0 {
                if (x0..=x1).contains(&cx) && (y0..=y1).contains(&cy) {
                    take(cx, cy, &mut out);
                }
            } else {
                // The ring's top and bottom rows, then its two sides.
                for y in [cy - k, cy + k] {
                    if (y0..=y1).contains(&y) {
                        for x in (cx - k).max(x0)..=(cx + k).min(x1) {
                            take(x, y, &mut out);
                        }
                    }
                }
                for x in [cx - k, cx + k] {
                    if (x0..=x1).contains(&x) {
                        for y in (cy - k + 1).max(y0)..=(cy + k - 1).min(y1) {
                            take(x, y, &mut out);
                        }
                    }
                }
            }
            if n > 0 && out.len() >= n && k < r {
                out.select_nth_unstable_by(n - 1, order);
                out.truncate(n);
                if out[n - 1].0 < k as f32 + 0.5 {
                    break;
                }
            }
        }
        out.sort_by(order);
        out.into_iter().take(n).map(|(_, i)| V2::new((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5)).collect()
    }


    /// A drivable route from `a` to `b` as a list of waypoints, by A* over
    /// tiles with terrain cost, simplified to corners. The sim moves in
    /// straight lines; this is what a client or bot calls before issuing
    /// a chain of `Move`s. Returns an empty vec if unreachable.
    pub fn route(&self, a: V2, b: V2) -> Vec<V2> {
        self.route_with(a, b, |_| 0.0)
    }

    /// `route`, with an extra cost per tile from `danger` (0 is none, 1
    /// doubles the tile's cost). The world passes the range rings of
    /// live hostile pillboxes, so a tank drives round a gun it knows
    /// about instead of down the road through it. Not a hard wall: a
    /// tile inside a ring is still passable when there is no other way.
    pub fn route_with(&self, a: V2, b: V2, danger: impl Fn(V2) -> f32) -> Vec<V2> {
        self.route_by(a, b, false, danger)
    }

    /// Where a boat may go next from `from` to `to`: water to water, or
    /// water onto a beach (land but a bridge, which blocks a boat, SPEC
    /// TNK-13). Never back from land to water: the boat stays on the
    /// beach (TNK-12).
    pub fn afloat_step(from: Terrain, to: Terrain) -> bool {
        from == Terrain::Water && (to == Terrain::Water || (to.passable() && to != Terrain::Bridge)) || from != Terrain::Water && to.passable()
    }

    /// `route_with` for a tank on a boat when `afloat`: over water at
    /// `BOAT_MOVE_COST` and onto a beach, then on by land.
    /// The way from `a` to `b` for a side that will bridge the water on
    /// it (Paul, 17 October: "the tanks should not try to cross water
    /// ... build roads where it would drive ... prefer long straight
    /// roads"): the cheapest path by four-way steps, ground at its move
    /// cost, a water tile at `WATER_STEP` and a turn on the water at
    /// `WATER_TURN` more, so the bridge is short and straight. The water
    /// tiles to bridge, in order from `a`'s side; None if `b` is not
    /// ground, no way exists, or it needs more than `max_water`. Water
    /// for which `forbidden` holds is not bridged (beside a depot, where
    /// nothing is built).
    pub fn crossing(&self, a: V2, b: V2, max_water: usize, forbidden: impl Fn(V2) -> bool) -> Option<Vec<V2>> {
        use std::cmp::Ordering;
        use std::collections::BinaryHeap;
        const WATER_STEP: f32 = 8.0;
        const WATER_TURN: f32 = 4.0;
        #[derive(PartialEq)]
        struct Node(f32, usize);
        impl Eq for Node {}
        impl PartialOrd for Node {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Node {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal)
            }
        }
        let (ax, ay) = a.tile();
        let (bx, by) = b.tile();
        if !self.in_tile(ax, ay) || !self.in_tile(bx, by) || !self.at(b).passable() {
            return None;
        }
        const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let n = self.w * self.h;
        // A state is a tile and the way it was entered.
        let state = |x: i32, y: i32, d: usize| (y as usize * self.w + x as usize) * 4 + d;
        // A* toward b: no step costs less than the cheapest ground (a
        // road, 0.6) a tile, so 0.6 a tile of Manhattan distance never
        // overestimates and the crossing found is as cheap as before.
        // Before LR 75 it spread every way at once, and on the world
        // map a crossing read two and a half million states.
        let h = |s: usize| {
            let t = s / 4;
            (((t % self.w) as i32 - bx).abs() + ((t / self.w) as i32 - by).abs()) as f32 * 0.6
        };
        SCRATCH.with(|sc| {
        let sc = &mut *sc.borrow_mut();
        // First the fewest water tiles any way to b crosses, land free
        // (a 0-1 search, none past `max_water`): if that is more than
        // `max_water`, so is the cheapest crossing's, and the answer is
        // None without the search. A target across an ocean was nearly
        // every crossing the world map asked, each refused after
        // millions of states.
        sc.begin(n);
        let tix = |x: i32, y: i32| y as usize * self.w + x as usize;
        let mut deque = std::collections::VecDeque::new();
        sc.set(tix(ax, ay), 0.0, usize::MAX);
        deque.push_back(tix(ax, ay));
        let goal_tile = tix(bx, by);
        let mut near = false;
        while let Some(t) = deque.pop_front() {
            if t == goal_tile {
                near = true;
                break;
            }
            let wt = sc.g(t);
            let (cx, cy) = ((t % self.w) as i32, (t / self.w) as i32);
            for (dx, dy) in DIRS {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.in_tile(nx, ny) {
                    continue;
                }
                let ter = self.at_tile(nx as usize, ny as usize);
                let add = match ter {
                    Terrain::Water if forbidden(V2::new(nx as f32 + 0.5, ny as f32 + 0.5)) => continue,
                    Terrain::Water => 1.0,
                    t if t.passable() => 0.0,
                    _ => continue,
                };
                let nw = wt + add;
                let ni = tix(nx, ny);
                if nw > max_water as f32 || nw >= sc.g(ni) {
                    continue;
                }
                sc.set(ni, nw, t);
                if add == 0.0 { deque.push_front(ni) } else { deque.push_back(ni) }
            }
        }
        if !near {
            return None;
        }
        sc.begin(n * 4);
        let mut open = BinaryHeap::new();
        for d in 0..4 {
            let s = state(ax, ay, d);
            sc.set(s, 0.0, usize::MAX);
            open.push(Node(h(s), s));
        }
        let mut end = None;
        while let Some(Node(f, cur)) = open.pop() {
            if f > sc.g(cur) + h(cur) {
                continue;
            }
            let (tile, d) = (cur / 4, cur % 4);
            let (cx, cy) = ((tile % self.w) as i32, (tile / self.w) as i32);
            if (cx, cy) == (bx, by) {
                end = Some(cur);
                break;
            }
            for (nd, (dx, dy)) in DIRS.iter().enumerate() {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.in_tile(nx, ny) {
                    continue;
                }
                let t = self.at_tile(nx as usize, ny as usize);
                let step = match t {
                    Terrain::Water if forbidden(V2::new(nx as f32 + 0.5, ny as f32 + 0.5)) => continue,
                    Terrain::Water => WATER_STEP + if nd != d && self.at_tile(cx as usize, cy as usize) == Terrain::Water { WATER_TURN } else { 0.0 },
                    t if t.passable() => t.move_cost(),
                    _ => continue,
                };
                let ns = state(nx, ny, nd);
                let ng = sc.g(cur) + step;
                if ng < sc.g(ns) {
                    sc.set(ns, ng, cur);
                    open.push(Node(ng + h(ns), ns));
                }
            }
        }
        let mut cur = end?;
        let mut water = Vec::new();
        while sc.came(cur) != usize::MAX {
            let tile = cur / 4;
            let (x, y) = (tile % self.w, tile / self.w);
            if self.at_tile(x, y) == Terrain::Water {
                water.push(V2::new(x as f32 + 0.5, y as f32 + 0.5));
            }
            cur = sc.came(cur);
        }
        water.reverse();
        (water.len() <= max_water).then_some(water)
        })
    }

    pub fn route_by(&self, a: V2, b: V2, afloat: bool, danger: impl Fn(V2) -> f32) -> Vec<V2> {
        let (ax, ay) = a.tile();
        let (bx, by) = b.tile();
        if !self.in_tile(ax, ay) || !self.in_tile(bx, by) || !(self.at(b).passable() || afloat && self.at(b) == Terrain::Water) {
            return vec![];
        }
        let idx = |x: i32, y: i32| y as usize * self.w + x as usize;
        let start = idx(ax, ay);
        let goal = idx(bx, by);
        let n = self.w * self.h;
        // Ashore, from a drivable tile to another region: no way, and
        // no search to find that out (the same empty route, at once).
        if !afloat {
            let r = self.regions();
            if r[start] != 0 && r[start] != r[goal] {
                return vec![];
            }
        }
        SCRATCH.with(|sc| {
        let sc = &mut *sc.borrow_mut();
        sc.begin(n);
        let mut open = std::mem::take(&mut sc.open);
        open.clear();
        sc.set(start, 0.0, usize::MAX);
        open.push(Open::new(0.0, start));
        let h = |i: usize| {
            let (x, y) = ((i % self.w) as f32, (i / self.w) as f32);
            ((x - bx as f32).powi(2) + (y - by as f32).powi(2)).sqrt() * 0.6
        };
        let mut found = false;
        while let Some(node) = open.pop() {
            let (f, cur) = (node.f(), node.1);
            // An entry pushed before a cheaper way here was found: its
            // neighbours were already seen at the cheaper cost, so it
            // can change nothing (the same routes as before, sooner).
            if f > sc.g(cur) + h(cur) + 1e-3 {
                continue;
            }
            if cur == goal {
                found = true;
                break;
            }
            let (cx, cy) = ((cur % self.w) as i32, (cur / self.w) as i32);
            let here = Terrain::from_u8(self.cells[cur]);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.in_tile(nx, ny) {
                    continue;
                }
                let ni = idx(nx, ny);
                let t = Terrain::from_u8(self.cells[ni]);
                let cost = if afloat {
                    if !Map::afloat_step(here, t) {
                        continue;
                    }
                    // Afloat, a diagonal keeps to open water, and a
                    // landing does not cut a wall's corner.
                    let (c1, c2) = (self.at_tile(cx as usize, ny as usize), self.at_tile(nx as usize, cy as usize));
                    // Nor brushes a bridge: a boat cannot go onto one, and a
                    // landing cut past one's corner was driven into it,
                    // blocked and planned again the same way every tick
                    // (the quad's escort, three minutes off a beach).
                    let open = |c: Terrain| if t == Terrain::Water { c == Terrain::Water } else { c == Terrain::Water || (c.passable() && c != Terrain::Bridge) };
                    if dx != 0 && dy != 0 && !(open(c1) && open(c2)) {
                        continue;
                    }
                    if t == Terrain::Water {
                        crate::rules::BOAT_MOVE_COST
                    } else {
                        t.move_cost()
                    }
                } else {
                    if !t.passable() {
                        continue;
                    }
                    // No cutting corners through water on a diagonal.
                    if dx != 0 && dy != 0 && (!self.at_tile(cx as usize, ny as usize).passable() || !self.at_tile(nx as usize, cy as usize).passable()) {
                        continue;
                    }
                    t.move_cost()
                };
                // 1.4142, not SQRT_2: the routes are part of the simulation,
                // and a recorded replay was driven with this value.
                #[allow(clippy::approx_constant)]
                let step = if dx != 0 && dy != 0 { 1.4142 } else { 1.0 } * cost * (1.0 + danger(V2::new(nx as f32 + 0.5, ny as f32 + 0.5)));

                let ng = sc.g(cur) + step;
                if ng < sc.g(ni) {
                    sc.set(ni, ng, cur);
                    open.push(Open::new(ng + h(ni), ni));
                }
            }
        }
        sc.open = open;
        if !found {
            return vec![];
        }
        let mut path = vec![goal];
        let mut cur = goal;
        while cur != start {
            cur = sc.came(cur);
            path.push(cur);
        }
        path.reverse();
        // Keep only direction changes, so a straight road is one waypoint.
        let mut out: Vec<V2> = Vec::new();
        let centre = |i: usize| V2::new((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5);
        for k in 1..path.len() {
            let prev = path[k - 1];
            let cur = path[k];
            let next = path.get(k + 1).copied();
            let d1 = (cur as i64 - prev as i64, 0);
            let d2 = next.map(|n| (n as i64 - cur as i64, 0));
            if Some(d1) != d2 {
                out.push(centre(cur));
            }
        }
        if let Some(last) = out.last_mut() {
            *last = b;
        } else {
            out.push(b);
        }
        out
        })
    }
}

/// A search's working arrays (costs and parents), kept per thread and
/// reused: an entry counts only where its stamp is the search's own, so
/// a search costs the tiles it touches, not the map (a 1024 x 1024
/// map's were 12 MB for a route and 48 MB for a crossing, every call).
struct Scratch {
    g: Vec<f32>,
    came: Vec<usize>,
    stamp: Vec<u32>,
    now: u32,
    /// `route_by`'s open list, kept between searches for its memory.
    open: std::collections::BinaryHeap<Open>,
}

/// An entry of `route_by`'s open list: f, the cost so far and the
/// estimate on, and the tile. f is never negative, so its bits order as
/// it does, and the heap pops least f first by comparing integers: the
/// same order, so the same routes, as comparing the floats (LR 91).
#[derive(PartialEq, Eq)]
struct Open(u32, usize);

impl Open {
    fn new(f: f32, i: usize) -> Open {
        Open(f.to_bits(), i)
    }
    fn f(&self) -> f32 {
        f32::from_bits(self.0)
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.cmp(&self.0)
    }
}

impl Scratch {
    /// Ready for a search over `n` states.
    fn begin(&mut self, n: usize) {
        if self.g.len() < n {
            self.g.resize(n, f32::INFINITY);
            self.came.resize(n, usize::MAX);
            self.stamp.resize(n, 0);
        }
        self.now = self.now.wrapping_add(1);
        if self.now == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.now = 1;
        }
    }
    fn g(&self, i: usize) -> f32 {
        if self.stamp[i] == self.now { self.g[i] } else { f32::INFINITY }
    }
    fn came(&self, i: usize) -> usize {
        if self.stamp[i] == self.now { self.came[i] } else { usize::MAX }
    }
    fn set(&mut self, i: usize, g: f32, came: usize) {
        self.stamp[i] = self.now;
        self.g[i] = g;
        self.came[i] = came;
    }
}

thread_local! {
    static SCRATCH: std::cell::RefCell<Scratch> = const { std::cell::RefCell::new(Scratch { g: Vec::new(), came: Vec::new(), stamp: Vec::new(), now: 0, open: std::collections::BinaryHeap::new() }) };
}

// ---------------------------------------------------------------- files

/// The map file: `documentation/MAPS.md`. A header, the rows, then the
/// places. Any text editor is the map editor.
pub const MAP_FORMAT: &str = "treadcore map 1";

fn default_scale() -> f32 {
    crate::rules::METRES_PER_TILE
}

fn default_tempo() -> f32 {
    crate::rules::TEMPO
}

impl Map {
    /// A field, where the physical table holds, or a theatre, where a tile is a town and the
    /// game's seconds and tiles are a board's.
    pub fn class(&self) -> &'static str {
        if self.scale_m < 100.0 { "field" } else { "theatre" }
    }

    /// A distance in tiles as metres, and a time in game seconds as real seconds, at this map's scale.
    pub fn metres(&self, tiles: f32) -> f32 {
        tiles * self.scale_m
    }
    pub fn real_seconds(&self, game_seconds: f32) -> f32 {
        game_seconds * self.tempo
    }

    /// The map as a text file. `{}` on floats prints the shortest
    /// string that reads back to the same value, so a map survives the
    /// round trip exactly (the test for this step).
    pub fn to_text(&self) -> String {
        let mut s = String::with_capacity(self.w * (self.h + 1) + 1024);
        s.push_str(MAP_FORMAT);
        s.push('\n');
        s.push_str(&format!("size {} {}\n", self.w, self.h));
        s.push_str(&format!("seed {:#x}\n", self.seed));
        s.push_str(&format!("scale {}\n", self.scale_m));
        s.push_str(&format!("tempo {}\n", self.tempo));
        s.push_str("# rows: one character per tile, west to east, north first;\n");
        s.push_str("# . grass  T forest  = road  ~ water  + bridge  % rubble  D depot  W wall\n");
        s.push_str("# _ pad (structures are built on it)  H concrete (a wall that takes two)\n");
        for y in 0..self.h {
            for x in 0..self.w {
                s.push(self.at_tile(x, y).glyph());
            }
            s.push('\n');
        }
        s.push_str("# places: start x y (seat order); depot x y [seat|neutral] (unsaid: the\n");
        s.push_str("# first N depots belong to the first N seats); pillbox x y [seat|neutral]\n");
        for p in &self.starts {
            s.push_str(&format!("start {} {}\n", p.x, p.y));
        }
        for d in &self.depots {
            match d.owner {
                DepotOwner::ByStart => s.push_str(&format!("depot {} {}\n", d.pos.x, d.pos.y)),
                DepotOwner::Neutral => s.push_str(&format!("depot {} {} neutral\n", d.pos.x, d.pos.y)),
                DepotOwner::Seat(o) => s.push_str(&format!("depot {} {} {}\n", d.pos.x, d.pos.y, o)),
            }
        }
        for p in &self.pillboxes {
            match p.owner {
                Some(o) => s.push_str(&format!("pillbox {} {} {}\n", p.pos.x, p.pos.y, o)),
                None => s.push_str(&format!("pillbox {} {} neutral\n", p.pos.x, p.pos.y)),
            }
        }
        for st in &self.structures {
            match st.owner {
                Some(o) => s.push_str(&format!("structure {} {} {} {}\n", st.pos.x, st.pos.y, st.kind.word(), o)),
                None => s.push_str(&format!("structure {} {} {} neutral\n", st.pos.x, st.pos.y, st.kind.word())),
            }
        }
        for d in &self.deposits {
            s.push_str(&format!("deposit {} {} {}\n", d.pos.x, d.pos.y, d.stock));
        }
        for d in &self.wells {
            s.push_str(&format!("well {} {} {}\n", d.pos.x, d.pos.y, d.stock));
        }
        for c in &self.crates {
            s.push_str(&format!("crate {} {} {} {} {} {}\n", c.pos.x, c.pos.y, c.shells, c.material, c.ore, c.oil));
        }
        s
    }

    /// Read a map file. Refuses, with the line, anything it cannot
    /// use: the wrong format line, a row of the wrong length, a glyph
    /// it does not know, a place off the map, a start or depot on water
    /// or a wall, no starts, more than sixteen. Repairs what the prior art's
    /// loader repaired: a pillbox owner that is not a seat is neutral.
    pub fn from_text(text: &str) -> Result<Map, MapError> {
        let err = |line: usize, msg: &str| MapError { line, msg: msg.to_string() };
        let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim_end()));
        let (n, first) = lines.next().ok_or_else(|| err(0, "empty file"))?;
        if first.trim() != MAP_FORMAT {
            return Err(err(n, &format!("not a treadcore map: expected '{}'", MAP_FORMAT)));
        }
        let (mut w, mut h, mut seed) = (0usize, 0usize, 0u64);
        let (mut scale_m, mut tempo) = (default_scale(), default_tempo());
        let mut cells: Vec<u8> = Vec::new();
        let mut starts = Vec::new();
        let mut depots = Vec::new();
        let mut pillboxes = Vec::new();
        let mut structures = Vec::new();
        let mut deposits = Vec::new();
        let mut wells = Vec::new();
        let mut crates = Vec::new();
        let mut rows_read = 0usize;
        for (n, raw) in lines {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut words = line.split_whitespace();
            let head = words.next().unwrap();
            // A row is a line made only of glyphs, of the map's width.
            if w > 0 && rows_read < h && line.len() == w && line.chars().all(|c| Terrain::from_glyph(c).is_some()) {
                for c in line.chars() {
                    cells.push(Terrain::from_glyph(c).unwrap() as u8);
                }
                rows_read += 1;
                continue;
            }
            let num = |s: Option<&str>, what: &str| -> Result<f32, MapError> {
                s.ok_or_else(|| err(n, &format!("{} missing", what)))?.parse::<f32>().map_err(|_| err(n, &format!("{} is not a number", what)))
            };
            match head {
                "size" => {
                    w = num(words.next(), "width")? as usize;
                    h = num(words.next(), "height")? as usize;
                    if w == 0 || h == 0 || w > 1024 || h > 1024 {
                        return Err(err(n, "size out of range (1 to 1024)"));
                    }
                }
                "seed" => {
                    let s = words.next().ok_or_else(|| err(n, "seed missing"))?;
                    seed = s.strip_prefix("0x").map(|x| u64::from_str_radix(x, 16)).unwrap_or_else(|| s.parse::<u64>()).map_err(|_| err(n, "seed is not a number"))?;
                }
                // `scale 25` metres a tile and `tempo 6` real seconds a game second: labels, not rules.
                "scale" => {
                    scale_m = num(words.next(), "scale")?;
                    if !(scale_m > 0.0) {
                        return Err(err(n, "scale must be above nothing"));
                    }
                }
                "tempo" => {
                    tempo = num(words.next(), "tempo")?;
                    if !(tempo > 0.0) {
                        return Err(err(n, "tempo must be above nothing"));
                    }
                }
                "start" | "depot" | "pillbox" | "structure" | "deposit" | "well" | "crate" => {
                    if rows_read < h {
                        return Err(err(n, &format!("'{}' before all {} rows were read ({} so far)", head, h, rows_read)));
                    }
                    let x = num(words.next(), "x")?;
                    let y = num(words.next(), "y")?;
                    if x < 0.0 || y < 0.0 || x >= w as f32 || y >= h as f32 {
                        return Err(err(n, "place is off the map"));
                    }
                    let p = V2::new(x, y);
                    let t = Terrain::from_u8(cells[y as usize * w + x as usize]);
                    match head {
                        "start" => {
                            // A start at sea puts its tank on a landing
                            // craft (SPEC TNK-08).
                            if !t.passable() && t != Terrain::Water {
                                return Err(err(n, "a start on a wall"));
                            }
                            starts.push(p);
                        }
                        "depot" => {
                            if !t.passable() {
                                return Err(err(n, "a depot on water or a wall"));
                            }
                            let owner = match words.next() {
                                None => DepotOwner::ByStart,
                                Some("neutral") | Some("-") => DepotOwner::Neutral,
                                Some(s) => match s.parse::<usize>() {
                                    Ok(o) if o < MAX_PLAYERS => DepotOwner::Seat(o as PlayerId),
                                    _ => DepotOwner::Neutral,
                                },
                            };
                            depots.push(MapDepot { pos: p, owner });
                        }
                        "structure" => {
                            if t != Terrain::Pad {
                                return Err(err(n, "a structure off a pad (_)"));
                            }
                            let word = words.next().ok_or_else(|| err(n, "structure kind missing"))?;
                            let kind = StructureKind::from_word(word).ok_or_else(|| err(n, &format!("no structure '{}': power, refinery, datacentre, workshop or jammer", word)))?;
                            let owner = match words.next() {
                                None | Some("neutral") | Some("-") => None,
                                Some(s) => match s.parse::<usize>() {
                                    Ok(o) if o < MAX_PLAYERS => Some(o as PlayerId),
                                    _ => None,
                                },
                            };
                            structures.push(MapStructure { pos: p, kind, owner });
                        }
                        "deposit" => {
                            // Game 6: `deposit x y [stock]`, on open ground.
                            if !t.passable() || matches!(t, Terrain::Forest | Terrain::Depot | Terrain::Pad | Terrain::Bridge) {
                                return Err(err(n, "a deposit on water, a wall, forest, a pad, a bridge or a depot"));
                            }
                            let stock = match words.next() {
                                None => DEPOSIT_STOCK,
                                Some(s) => s.parse::<u16>().map_err(|_| err(n, "a deposit's stock is a whole number"))?,
                            };
                            deposits.push(MapDeposit { pos: Map::tile_centre(p), stock });
                        }
                        "well" => {
                            // Game 7: `well x y [stock]`, on open ground.
                            if !t.passable() || matches!(t, Terrain::Forest | Terrain::Depot | Terrain::Pad | Terrain::Bridge) {
                                return Err(err(n, "a well on water, a wall, forest, a pad, a bridge or a depot"));
                            }
                            let stock = match words.next() {
                                None => WELL_STOCK,
                                Some(s) => s.parse::<u16>().map_err(|_| err(n, "a well's stock is a whole number"))?,
                            };
                            wells.push(MapWell { pos: Map::tile_centre(p), stock });
                        }
                        "crate" => {
                            // Game 13: `crate x y [shells material ore oil]`, where a tank can drive (not afloat).
                            if !t.passable() || t == Terrain::Bridge {
                                return Err(err(n, "a crate on water, a wall or a bridge"));
                            }
                            let mut next = |what: &str, dflt: u16| -> Result<u16, MapError> {
                                match words.next() {
                                    None => Ok(dflt),
                                    Some(s) => s.parse::<u16>().map_err(|_| err(n, &format!("a crate's {} is a whole number", what))),
                                }
                            };
                            let shells = next("shells", 6)?;
                            let material = next("material", 0)?.min(255) as u8;
                            let ore = next("ore", 0)?.min(255) as u8;
                            let oil = next("oil", 0)?.min(255) as u8;
                            crates.push(MapCrate { pos: p, shells, material, ore, oil });
                        }
                        _ => {
                            if t == Terrain::Water {
                                return Err(err(n, "a pillbox on water"));
                            }
                            let owner = match words.next() {
                                None | Some("neutral") | Some("-") => None,
                                Some(s) => match s.parse::<usize>() {
                                    Ok(o) if o < MAX_PLAYERS => Some(o as PlayerId),
                                    _ => None, // the prior art's repair: an owner that is no seat is neutral
                                },
                            };
                            pillboxes.push(MapPillbox { pos: p, owner });
                        }
                    }
                }
                _ => {
                    if w > 0 && rows_read < h {
                        return Err(err(n, &format!("row {} is not {} glyphs of . T = ~ + % D W _ H", rows_read + 1, w)));
                    }
                    return Err(err(n, &format!("unknown line '{}'", head)));
                }
            }
        }
        if w == 0 {
            return Err(err(0, "no size line"));
        }
        if rows_read != h {
            return Err(err(0, &format!("{} rows, expected {}", rows_read, h)));
        }
        if starts.is_empty() {
            return Err(err(0, "no start lines: a map needs at least one"));
        }
        if starts.len() > MAX_PLAYERS {
            return Err(err(0, &format!("{} starts; the most is {}", starts.len(), MAX_PLAYERS)));
        }
        Ok(Map { w, h, seed, scale_m, tempo, cells, starts, depots, pillboxes, structures, deposits, wells, crates, regions: Regions::default(), edits: Edits::default() })
    }
}

/// Value noise: a lattice of random values, bilinear interpolation,
/// three octaves. Enough for forests and river width; not for terrain
/// height, which this game does not have.
struct Noise {
    lattice: Vec<f32>,
    n: usize,
}

impl Noise {
    fn new(rng: &mut Rng) -> Noise {
        let n = 64;
        let lattice = (0..n * n).map(|_| rng.f32()).collect();
        Noise { lattice, n }
    }
    fn raw(&self, x: f32, y: f32) -> f32 {
        let n = self.n as i64;
        let (x0, y0) = (x.floor() as i64, y.floor() as i64);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let g = |ix: i64, iy: i64| self.lattice[(iy.rem_euclid(n) * n + ix.rem_euclid(n)) as usize];
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (sx, sy) = (s(fx), s(fy));
        let top = g(x0, y0) + (g(x0 + 1, y0) - g(x0, y0)) * sx;
        let bot = g(x0, y0 + 1) + (g(x0 + 1, y0 + 1) - g(x0, y0 + 1)) * sx;
        top + (bot - top) * sy
    }
    fn at(&self, x: f32, y: f32) -> f32 {
        (self.raw(x, y) * 0.6 + self.raw(x * 2.1, y * 2.1) * 0.3 + self.raw(x * 4.3, y * 4.3) * 0.1).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ring read (`nearest_tiles`) and the read of a list of sites
    /// give what a scan of the whole square sorted by distance gave, ties
    /// in row order: every terrain, pads and banks, points anywhere on an
    /// industrial generated map (edges and corners too), radii to past
    /// the map, counts from none to all.
    #[test]
    fn the_ring_read_finds_what_the_whole_square_did() {
        let mut m = Map::generate(5);
        m.industrialise();
        assert!(m.cells.iter().any(|&c| c == Terrain::Pad as u8), "pads to find");
        let square = |m: &Map, around: V2, radius: f32, n: usize, keep: &dyn Fn(i32, i32) -> bool| -> Vec<V2> {
            let (cx, cy) = around.tile();
            let r = radius.ceil() as i32;
            let mut out: Vec<(f32, V2)> = Vec::new();
            for y in (cy - r).max(0)..(cy + r + 1).min(m.h as i32) {
                for x in (cx - r).max(0)..(cx + r + 1).min(m.w as i32) {
                    let c = V2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let d = c.dist(around);
                    if keep(x, y) && d <= radius {
                        out.push((d, c));
                    }
                }
            }
            out.sort_by(|a, b| a.0.total_cmp(&b.0));
            out.into_iter().take(n).map(|(_, c)| c).collect()
        };
        let mut rng = Rng::new(3);
        let mut f = || (rng.next_u64() % 1_000_000) as f32 / 1_000_000.0;
        for k in 0..3000 {
            // The map changes under the kept lists: a pad laid, water
            // dug, ground cleared.
            if k % 50 == 0 {
                let at = V2::new(f() * m.w as f32, f() * m.h as f32);
                m.set(at, [Terrain::Pad, Terrain::Water, Terrain::Grass][(k / 50) % 3]);
            }
            let around = match k % 5 {
                0 => V2::new(0.2, f() * m.h as f32),
                1 => V2::new(m.w as f32 - 0.1, m.h as f32 - 0.3),
                _ => V2::new(f() * m.w as f32, f() * m.h as f32),
            };
            let radius = [0.4, 1.0, 3.5, 16.0, 20.0, 200.0][k % 6];
            let n = [0, 1, 8, 12, 32, 100_000][(k / 6) % 6];
            for t in [Terrain::Forest, Terrain::Water, Terrain::Grass, Terrain::Road, Terrain::Pad] {
                let keep = |x: i32, y: i32| m.at_tile(x as usize, y as usize) == t;
                assert_eq!(m.terrain_near(t, around, radius, n), square(&m, around, radius, n, &keep), "{:?} at {:?} r {} n {}", t, around, radius, n);
            }
            let bank = |x: i32, y: i32| {
                m.at_tile(x as usize, y as usize) == Terrain::Water
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| m.in_tile(x + dx, y + dy) && { let t = m.at_tile((x + dx) as usize, (y + dy) as usize); t.passable() && t != Terrain::Bridge })
            };
            assert_eq!(m.launch_sites(around, radius, n), square(&m, around, radius, n, &bank), "launch at {:?} r {} n {}", around, radius, n);
        }
    }

    #[test]
    fn generation_is_deterministic_and_starts_are_dry() {
        let a = Map::generate(42);
        let b = Map::generate(42);
        assert_eq!(a.cells, b.cells);
        for s in &a.starts {
            assert!(a.at(*s).passable());
        }
        for d in &a.depots {
            assert_eq!(a.at(d.pos), Terrain::Depot);
        }
    }

    /// Roadmap step 5's proof: a generated map written as text reads
    /// back equal, to the bit.
    #[test]
    fn map_survives_the_file_round_trip() {
        for seed in [7u64, 0x7EAD_C0DE] {
            let m = Map::generate(seed);
            let text = m.to_text();
            let back = Map::from_text(&text).expect("the map we wrote does not read");
            assert_eq!(back, m, "seed {}", seed);
            assert_eq!(back.to_text(), text);
        }
    }

    /// The scale (the plan's chapter 9): a file without one is a field at 25 m a tile and tempo 6;
    /// a file that says `scale 12500` is a theatre; both survive the round trip; nothing else changes.
    #[test]
    fn a_maps_scale_is_a_label_that_survives_the_round_trip() {
        let m = Map::generate(5);
        assert_eq!((m.scale_m, m.tempo, m.class()), (25.0, 6.0, "field"));
        assert_eq!(m.metres(60.0), 1500.0, "the gun's reach in metres");
        assert_eq!(m.real_seconds(6.0), 36.0, "a full-range shell's flight in real seconds");
        let text = m.to_text().replace("scale 25\n", "scale 12500\n").replace("tempo 6\n", "tempo 1\n");
        let t = Map::from_text(&text).expect("a theatre reads");
        assert_eq!((t.scale_m, t.tempo, t.class()), (12500.0, 1.0, "theatre"));
        assert_eq!(t.cells, m.cells, "the scale changes no tile");
        assert_eq!(Map::from_text(&t.to_text()).unwrap(), t);
        let bare: String = m.to_text().lines().filter(|l| !l.starts_with("scale") && !l.starts_with("tempo")).map(|l| format!("{}\n", l)).collect();
        assert_eq!(Map::from_text(&bare).unwrap().scale_m, 25.0, "an old file is a field");
        assert!(Map::from_text(&m.to_text().replace("scale 25\n", "scale 0\n")).is_err(), "a scale of nothing is refused");
    }

    /// A loader that says no, with the line.
    #[test]
    fn bad_map_files_are_refused_with_a_line() {
        let m = Map::generate(3);
        let good = m.to_text();
        assert!(Map::from_text("hello\n").is_err());
        let short_row = good.replacen("\n.", "\n", 1);
        let _ = short_row;
        // A glyph nobody knows, in row 1.
        let mut lines: Vec<String> = good.lines().map(|l| l.to_string()).collect();
        let first_row = lines.iter().position(|l| l.len() == m.w && !l.starts_with('#')).unwrap();

        lines[first_row].replace_range(0..1, "?");
        let e = Map::from_text(&lines.join("\n")).unwrap_err();
        assert_eq!(e.line, first_row + 1, "{}", e);
        // A start in the river is a landing craft (TNK-08); a start on
        // a wall is refused.
        let water = (0..m.w * m.h).position(|i| m.cells[i] == Terrain::Water as u8).unwrap();
        let (wx, wy) = (water % m.w, water / m.w);
        let fewer = |text: String| text.lines().filter(|l| !l.starts_with("start ")).map(|l| format!("{}\n", l)).collect::<String>();
        let at_sea = Map::from_text(&format!("{}start {} {}\n", fewer(good.clone()), wx, wy)).unwrap();
        assert_eq!(at_sea.at(at_sea.starts[0]), Terrain::Water);
        let mut walled = m.clone();
        walled.cells[water] = Terrain::Wall as u8;
        let e = Map::from_text(&format!("{}start {} {}\n", fewer(walled.to_text()), wx, wy)).unwrap_err();
        assert!(e.msg.contains("wall"), "{}", e);
        // No starts at all.
        let no_starts: String = good.lines().filter(|l| !l.starts_with("start ")).map(|l| format!("{}\n", l)).collect();
        assert!(Map::from_text(&no_starts).unwrap_err().msg.contains("no start"));
        // An owner that is not a seat is repaired to neutral, not refused.
        let odd = format!("{}pillbox 64 64 99\n", good);
        let back = Map::from_text(&odd).unwrap();
        assert_eq!(back.pillboxes.last().unwrap().owner, None);
    }

    #[test]
    fn the_world_maps_read_and_their_continents_connect() {
        // Roadmap step 10g. Seats 0, 2, 4, 6, 8, 10, 12, 14 are in the
        // Americas on the Atlantic map and the odd ones in the Old
        // World: every start reaches the others on its side of the
        // ocean by land (the Darien Gap is jungle, slow but passable;
        // the Strait of Gibraltar and the Bosphorus are bridged), and
        // nothing drives across the Atlantic.
        let m = Map::from_text(include_str!("../../../maps/world/atlantic.map")).expect("atlantic.map reads");
        assert_eq!(m.starts.len(), crate::MAX_PLAYERS);
        assert!(m.structures.len() >= 30);
        for side in [0usize, 1] {
            let seats: Vec<V2> = m.starts.iter().enumerate().filter(|(i, _)| i % 2 == side).map(|(_, s)| *s).collect();
            for s in &seats[1..] {
                assert!(!m.route(seats[0], *s).is_empty(), "side {}: no road from {:?} to {:?}", side, seats[0], s);
            }
        }
        assert!(m.route(m.starts[0], m.starts[1]).is_empty(), "New York should not reach Berlin by land");
        let e = Map::from_text(include_str!("../../../maps/world/europe.map")).expect("europe.map reads");
        assert_eq!(e.starts.len(), crate::MAX_PLAYERS);
        // London and Algiers reach Moscow: the Channel and Gibraltar.
        for s in [0usize, 15] {
            assert!(!e.route(e.starts[s], e.starts[1]).is_empty(), "europe: no road from seat {} to Moscow", s);
        }
        // The world, 1024 x 1024: Afro-Eurasia's starts (London, Beijing,
        // Cairo, Delhi, Moscow, Lagos, Shanghai, Tehran) reach each other
        // by land, and the Americas' (New York, Sao Paulo, Los Angeles,
        // Mexico City, Buenos Aires) theirs; nothing crosses an ocean.
        let w = Map::from_text(include_str!("../../../maps/world/world.map")).expect("world.map reads");
        assert_eq!((w.w, w.h, w.starts.len()), (1024, 1024, crate::MAX_PLAYERS));
        for side in [&[2usize, 4, 5, 7, 8, 11, 12, 14][..], &[0, 3, 6, 10, 13][..]] {
            for s in &side[1..] {
                assert!(!w.route(w.starts[side[0]], w.starts[*s]).is_empty(), "world: no road from seat {} to seat {}", side[0], s);
            }
        }
        assert!(w.route(w.starts[0], w.starts[2]).is_empty(), "New York should not reach London by land");
        assert!(w.route(w.starts[4], w.starts[9]).is_empty(), "Beijing should not reach Sydney by land");
    }

    #[test]
    fn every_start_can_reach_the_centre() {

        for seed in [7u64, 42, 0x7EAD_C0DE] {
            let m = Map::generate(seed);
            assert_eq!(m.starts.len(), crate::MAX_PLAYERS);
            assert_eq!(m.depots.len(), crate::MAX_PLAYERS + 1);
            for s in &m.starts {
                let r = m.route(*s, m.center());
                assert!(!r.is_empty(), "seed {}: no route from {:?}", seed, s);
            }
        }
    }


    /// The small proving ground (scripts/proving64.py, maps/proving64.map) has what Paul asked of it: 64 x 64; sixteen
    /// starts, each within reach of a depot of its own corner, a power plant, a smelter beside ore and a refinery
    /// beside oil; a small count of depots and pillboxes; little water, a river crossed by bridges; trees everywhere;
    /// crates on the roads and a crate behind a wall no tank can reach without breaking it; and every start can drive
    /// to every other. The map survives its own round trip, crates and all.
    #[test]
    fn the_small_proving_ground_has_every_feature_and_every_start_reaches_every_other() {
        let text = include_str!("../../../maps/proving64.map");
        let m = Map::from_text(text).expect("proving64.map reads");
        assert_eq!((m.w, m.h), (64, 64));
        assert_eq!(m.starts.len(), 16);
        let share = |t: Terrain| m.cells.iter().filter(|c| **c == t as u8).count() as f32 / m.cells.len() as f32;
        assert!(share(Terrain::Water) > 0.0 && share(Terrain::Water) < 0.05, "little water: {}", share(Terrain::Water));
        assert!(m.cells.iter().filter(|c| **c == Terrain::Bridge as u8).count() >= 6, "three bridges, two tiles each");
        assert!(share(Terrain::Forest) > 0.25, "trees everywhere: {}", share(Terrain::Forest));
        assert!((4..=8).contains(&m.depots.len()), "a small count of depots: {}", m.depots.len());
        assert!((2..=6).contains(&m.pillboxes.len()), "a small count of pillboxes: {}", m.pillboxes.len());
        let near = |a: V2, b: V2| a.dist(b) <= 14.0;
        for s in &m.starts {
            assert!(m.depots.iter().any(|d| near(*s, d.pos) && d.owner != DepotOwner::Neutral), "a base by the start at {:?}", s);
            for k in [StructureKind::Power, StructureKind::Smelter, StructureKind::Refinery] {
                assert!(m.structures.iter().any(|st| st.kind == k && near(*s, st.pos)), "a {:?} by the start at {:?}", k, s);
            }
            assert!(m.deposits.iter().any(|d| near(*s, d.pos)), "ore by the start at {:?}", s);
            assert!(m.wells.iter().any(|d| near(*s, d.pos)), "oil by the start at {:?}", s);
        }
        // Every start drives to every other.
        for a in &m.starts {
            for b in &m.starts {
                if a.dist(*b) > 1.5 {
                    assert!(!m.route(*a, *b).is_empty(), "no way from {:?} to {:?}", a, b);
                }
            }
        }
        // Crates: some a start drives to, and at least one behind a wall (no route till the wall falls).
        assert!(m.crates.len() >= 8);
        let from = m.starts[0];
        let open = m.crates.iter().filter(|c| !m.route(from, c.pos).is_empty()).count();
        let walled: Vec<&MapCrate> = m.crates.iter().filter(|c| m.route(from, c.pos).is_empty()).collect();
        assert!(open >= 4, "crates on the way: {}", open);
        assert!(!walled.is_empty(), "a crate behind a wall");
        for c in &walled {
            let (x, y) = c.pos.tile();
            let ring = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).filter(|(dx, dy): &(i32, i32)| dx.abs() == 2 || dy.abs() == 2);
            assert!(ring.into_iter().all(|(dx, dy)| m.at_tile((x + dx) as usize, (y + dy) as usize) == Terrain::Wall), "the cache at {:?} is walled", c.pos);
        }
        // The round trip keeps the crates.
        let back = Map::from_text(&m.to_text()).unwrap();
        assert_eq!(back.crates, m.crates);
        assert_eq!(back.cells, m.cells);
    }
}
