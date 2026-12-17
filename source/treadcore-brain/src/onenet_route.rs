//! THE MAZE'S SENSES IN THE GAME (orrery's docs/one-net-plan.md, phase U2b): crucible's NAV block -- the route's
//! waypoint, its length, whether the goal is walled off, three arcs of the tank's own motion, two memory cells --
//! and the errand its hybrid's rules run under NAV, computed on treadcore's map, so a maze net (64 inputs) plays
//! the game with its route as it learned it, not at zero.
//!
//! As crucible (crucible.cu, CLEARANCE on): a grid of CELL = 2 tiles; a cell shut when a wall falls within 0.9
//! of its middle (here: any of its tiles a tank cannot cross); the field the steps from every open cell to the
//! goal's, by its four neighbours; the waypoint the goal when the whole hull reaches it straight, else the cell
//! within SIGHT_CELLS nearest the goal that the hull reaches straight, else, pressed in a corner, two tiles out
//! of it. The hull's test asks TANK_R and a margin growing to CLEAR_MARGIN, from where the tank stands
//! when it is closer than that. The arcs: the share of 1.5 s the tank could drive along an arc turning at -1, 0,
//! +1 of half its turn rate before the hull meets a tile. The route and the arcs are worked out every NAV_SENSE
//! steps and kept, the bearing taken fresh each step, as crucible does.
use crate::onenet_senses::{RANGE, TANK_R};
use treadcore_sim::map::Map;
use treadcore_sim::rules::*;
use treadcore_sim::*;

pub const CELL: f32 = 2.0;
pub const CLEAR_MARGIN: f32 = 0.4;
/// How far down the field the route looks for the smooth line, cells.
pub const CLEAR_AHEAD: usize = 12;
/// How far round the tank, in cells, the route looks for the best cell the hull reaches straight.
pub const SIGHT_CELLS: usize = 4;
pub const NAV_SENSE: u32 = 3;
pub const TURN: f32 = 3.0;
pub const MEM: usize = 2;
/// The maze's block: waypoint sin, cos, length, walled, three arcs, two memory cells.
pub const NAV_IN: usize = 7 + MEM;
/// NEAR's block, after the maze's (crucible's NEAR_IN, a 71-input net): five whiskers, the bend, the waypoint's distance.
pub const NEAR_IN: usize = 7;
/// How far a whisker reaches, tiles (crucible's NEAR_RANGE).
pub const NEAR_RANGE: f32 = 4.0;

fn blocked(map: &Map, tx: i32, ty: i32) -> bool {
    tx < 0 || ty < 0 || tx >= map.w as i32 || ty >= map.h as i32 || !map.at(V2::new(tx as f32 + 0.5, ty as f32 + 0.5)).passable()
}

/// The room round a point: its distance to the nearest tile a tank cannot cross, or the map's edge (looked for
/// within `reach`; `reach` when none is nearer).
pub fn clearance(map: &Map, x: f32, y: f32, reach: f32) -> f32 {
    let mut best = reach.min(x).min(y).min(map.w as f32 - x).min(map.h as f32 - y);
    let k = reach.ceil() as i32 + 1;
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    for ty in cy - k..=cy + k {
        for tx in cx - k..=cx + k {
            if !blocked(map, tx, ty) {
                continue;
            }
            let ex = (tx as f32 - x).max(x - (tx as f32 + 1.0)).max(0.0);
            let ey = (ty as f32 - y).max(y - (ty as f32 + 1.0)).max(0.0);
            best = best.min((ex * ex + ey * ey).sqrt());
        }
    }
    best
}

/// Where a point is no place for a tank (crucible's no_room): off the map by less than TANK_R, or within TANK_R of a
/// tile it cannot cross along either axis -- the tile's box grown by TANK_R, SQUARE at its corners, as crucible grows
/// its wall boxes. (A round corner, clearance < TANK_R, read up to 0.41 of a tile more room on the diagonals than the
/// nets were trained on: 37 of 37 whisker and every arc difference of the senses' parity test, 17 December 2026.)
fn no_room(map: &Map, x: f32, y: f32) -> bool {
    if x < TANK_R || y < TANK_R || x > map.w as f32 - TANK_R || y > map.h as f32 - TANK_R {
        return true;
    }
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    for ty in cy - 1..=cy + 1 {
        for tx in cx - 1..=cx + 1 {
            if tx < 0 || ty < 0 || tx >= map.w as i32 || ty >= map.h as i32 || !blocked(map, tx, ty) {
                continue;
            }
            if x > tx as f32 - TANK_R && x < tx as f32 + 1.0 + TANK_R && y > ty as f32 - TANK_R && y < ty as f32 + 1.0 + TANK_R {
                return true;
            }
        }
    }
    false
}

/// The room round a point to the nearest tile a tank cannot cross ON the map (the edge not counted: crucible's hull
/// test asks its walls and pillars for the margin and the arena's edge only for TANK_R).
fn tile_room(map: &Map, x: f32, y: f32, reach: f32) -> f32 {
    let mut best = reach;
    let k = reach.ceil() as i32 + 1;
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    for ty in (cy - k).max(0)..=(cy + k).min(map.h as i32 - 1) {
        for tx in (cx - k).max(0)..=(cx + k).min(map.w as i32 - 1) {
            if !blocked(map, tx, ty) {
                continue;
            }
            let ex = (tx as f32 - x).max(x - (tx as f32 + 1.0)).max(0.0);
            let ey = (ty as f32 - y).max(y - (ty as f32 + 1.0)).max(0.0);
            best = best.min((ex * ex + ey * ey).sqrt());
        }
    }
    best
}

/// Can the hull drive straight from a to b (crucible's hull_clear)?
pub fn hull_clear(map: &Map, a: V2, b: V2) -> bool {
    hull_clear_at(map, a, b, None)
}

/// The hull's test; `tight`, the hull alone with that much room and no margin (a passage only as wide as the tank).
pub fn hull_clear_at(map: &Map, a: V2, b: V2, tight: Option<f32>) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 1e-3 {
        return true;
    }
    let d0 = clearance(map, a.x, a.y, TANK_R + CLEAR_MARGIN + 1.0);
    let n = (d * 2.0) as i32 + 1;
    for i in 1..=n {
        let s = (i as f32 * 0.5).min(d);
        let (x, y) = (a.x + dx * s / d, a.y + dy * s / d);
        let mut r = TANK_R + CLEAR_MARGIN.min(0.2 * s);
        if let Some(t) = tight {
            r = t;
        } else if d0 < r {
            r = r.min((d0 - 0.05).max(0.0) + 0.3 * s);
        }
        if x < TANK_R || y < TANK_R || x > map.w as f32 - TANK_R || y > map.h as f32 - TANK_R {
            return false;
        }
        if tile_room(map, x, y, r + 0.5) < r {
            return false;
        }
        // Deep forest (a forest tile with forest on its four sides) is no straight way, as crucible's grove core.
        if deep_forest(map, x, y) {
            return false;
        }
    }
    true
}

fn deep_forest(map: &Map, x: f32, y: f32) -> bool {
    [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(ox, oy)| map.at(V2::new(x + ox, y + oy)) == treadcore_sim::map::Terrain::Forest)
}

/// The route's field toward a goal: the steps from every open cell to the goal's (u16::MAX: no way).
pub struct Field {
    pub gw: usize,
    pub gh: usize,
    pub d: Vec<u16>,
    pub goal: V2,
}

impl Field {
    pub fn cell_of(&self, p: V2) -> usize {
        let cx = ((p.x / CELL) as i32).clamp(0, self.gw as i32 - 1) as usize;
        let cy = ((p.y / CELL) as i32).clamp(0, self.gh as i32 - 1) as usize;
        cy * self.gw + cx
    }

    fn middle(&self, c: usize) -> V2 {
        V2::new((c % self.gw) as f32 * CELL + CELL * 0.5, (c / self.gw) as f32 * CELL + CELL * 0.5)
    }

    pub fn new(map: &Map, goal: V2) -> Field {
        let (gw, gh) = ((map.w as f32 / CELL).ceil() as usize, (map.h as f32 / CELL).ceil() as usize);
        let shut: Vec<bool> = (0..gw * gh)
            .map(|c| {
                let (tx, ty) = ((c % gw) as i32 * 2, (c / gw) as i32 * 2);
                blocked(map, tx, ty) || blocked(map, tx + 1, ty) || blocked(map, tx, ty + 1) || blocked(map, tx + 1, ty + 1)
            })
            .collect();
        let mut f = Field { gw, gh, d: vec![u16::MAX; gw * gh], goal };
        let s0 = f.cell_of(goal);
        f.d[s0] = 0;
        let mut q = std::collections::VecDeque::from([s0]);
        while let Some(c) = q.pop_front() {
            let (cx, cy, dc) = ((c % gw) as i32, (c / gw) as i32, f.d[c]);
            for (nx, ny) in [(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)] {
                if nx < 0 || ny < 0 || nx >= gw as i32 || ny >= gh as i32 {
                    continue;
                }
                let n = ny as usize * gw + nx as usize;
                if f.d[n] != u16::MAX || shut[n] {
                    continue;
                }
                f.d[n] = dc + 1;
                q.push_back(n);
            }
        }
        f
    }

    /// The waypoint from a place, the route's length in tiles, and whether there is no way (crucible's
    /// route_from with CLEARANCE).
    pub fn route_from(&self, map: &Map, p: V2) -> (V2, f32, bool) {
        let c = self.cell_of(p);
        let (cx, cy) = ((c % self.gw) as i32, (c / self.gw) as i32);
        let mut best = self.d[c];
        let mut bc = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (ax, ay) = (cx + dx, cy + dy);
                if (dx == 0 && dy == 0) || ax < 0 || ay < 0 || ax >= self.gw as i32 || ay >= self.gh as i32 {
                    continue;
                }
                let n = ay as usize * self.gw + ax as usize;
                if self.d[n] < best {
                    best = self.d[n];
                    bc = Some(n);
                }
            }
        }
        let walled = best == u16::MAX;
        if walled {
            return (self.goal, RANGE, true);
        }
        // Within the gun's reach, a line of no width to the goal is the way (a shell is that thin), as crucible has it.
        let gd = p.dist(self.goal);
        if gd < DIRECT_RANGE && gd > 1e-6 {
            let (ux, uy) = ((self.goal.x - p.x) / gd, (self.goal.y - p.y) / gd);
            if crate::onenet_senses::ray_tiles(map, p.x, p.y, ux, uy, 1e9) >= gd && !(1..(gd * 2.0) as i32).any(|k| deep_forest(map, p.x + ux * k as f32 * 0.5, p.y + uy * k as f32 * 0.5)) {
                return (self.goal, gd, false);
            }
        }
        // Two tiers: the hull with its margin, then the hull alone (a passage only as wide as the tank).
        for tight in [None, Some(TANK_R - 0.1)] {
            if hull_clear_at(map, p, self.goal, tight) {
                return (self.goal, p.dist(self.goal), false);
            }
            // First the smooth line: down the field, CLEAR_AHEAD cells at most, the farthest the hull reaches straight
            // (crucible's order; the pac-maze's A/B of 3 December kept speed through turns this way).
            let mut path = Vec::new();
            let mut cur = c;
            for _ in 0..CLEAR_AHEAD {
                let (ux, uy) = ((cur % self.gw) as i32, (cur / self.gw) as i32);
                let mut nd = self.d[cur];
                let mut nb = None;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (ax, ay) = (ux + dx, uy + dy);
                        if (dx == 0 && dy == 0) || ax < 0 || ay < 0 || ax >= self.gw as i32 || ay >= self.gh as i32 {
                            continue;
                        }
                        let n = ay as usize * self.gw + ax as usize;
                        if self.d[n] < nd {
                            nd = self.d[n];
                            nb = Some(n);
                        }
                    }
                }
                let Some(n) = nb else { break };
                path.push(n);
                cur = n;
                if nd == 0 {
                    break;
                }
            }
            for &n in path.iter().rev() {
                let m = self.middle(n);
                if hull_clear_at(map, p, m, tight) {
                    return (m, (self.d[n] as f32 + 1.0) * CELL + p.dist(m), false);
                }
            }
            // Then THE BEST CELL IN SIGHT, when none down the field is the hull's. The field's own path hugs the walls (a cell is shut only when its own tiles are),
            // so every cell down it can be too near a wall for the hull, and the next cell grazed the corner (the
            // pac-maze's east bar held the generations there). Of the cells within SIGHT_CELLS of the tank and nearer
            // the goal than its own, the nearest to the goal that the whole hull reaches straight, the farther first
            // among equals: up and round the corner with room.
            let mut cand: Vec<(u16, f32, usize)> = Vec::new();
            let k = SIGHT_CELLS as i32;
            for dy in -k..=k {
                for dx in -k..=k {
                    let (ax, ay) = (cx + dx, cy + dy);
                    if ax < 0 || ay < 0 || ax >= self.gw as i32 || ay >= self.gh as i32 {
                        continue;
                    }
                    let n = ay as usize * self.gw + ax as usize;
                    if self.d[n] < self.d[c] {
                        cand.push((self.d[n], -p.dist(self.middle(n)), n));
                    }
                }
            }
            cand.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
            for &(dn, _, n) in &cand {
                let m = self.middle(n);
                if hull_clear_at(map, p, m, tight) {
                    return (m, (dn as f32 + 1.0) * CELL + p.dist(m), false);
                }
            }
        }
        // Pressed in a corner: two tiles straight out of the nearest blocked tile.
        let (tx, ty) = (p.x.floor() as i32, p.y.floor() as i32);
        let mut near: Option<(f32, f32, f32)> = None;
        for oy in -2..=2 {
            for ox in -2..=2 {
                if !blocked(map, tx + ox, ty + oy) {
                    continue;
                }
                let (bx, by) = (((tx + ox) as f32).max(p.x.min((tx + ox) as f32 + 1.0)), ((ty + oy) as f32).max(p.y.min((ty + oy) as f32 + 1.0)));
                let (ex, ey) = (p.x - bx, p.y - by);
                let e = (ex * ex + ey * ey).sqrt();
                if e > 1e-4 && near.map(|n| e < n.0).unwrap_or(true) {
                    near = Some((e, ex / e, ey / e));
                }
            }
        }
        if let Some((e, ox, oy)) = near {
            // Only a hull that overlaps a wall; one beside a wall in a narrow way keeps the next cell, as before.
            if e < TANK_R - 0.05 {
                return (p + V2::new(ox, oy).scale(2.0), (self.d[c] as f32 + 1.0) * CELL, false);
            }
        }
        // As crucible before CLEARANCE: the goal by a line of no width, or the next cell.
        if crate::onenet_senses::ray_tiles(map, p.x, p.y, (self.goal.x - p.x) / p.dist(self.goal).max(1e-6), (self.goal.y - p.y) / p.dist(self.goal).max(1e-6), 1e9) >= p.dist(self.goal) {
            return (self.goal, p.dist(self.goal), false);
        }
        let n = bc.unwrap_or(c);
        (self.middle(n), (best as f32 + 1.0) * CELL, false)
    }
}

/// The share of 1.5 s the tank could drive along an arc turning at k of half its turn rate before the hull meets
/// a tile (crucible's arc_free).
pub fn arc_free(map: &Map, me: &Tank, k: f32) -> f32 {
    let v = me.speed.max(0.5 * TANK_SPEED);
    let om = k * 0.5 * TURN;
    let (mut x, mut y, mut a) = (me.pos.x, me.pos.y, me.heading);
    for i in 1..=6 {
        a += om * 0.25;
        x += a.cos() * v * 0.25;
        y += a.sin() * v * 0.25;
        if no_room(map, x, y) {
            return (i - 1) as f32 / 6.0;
        }
    }
    1.0
}

/// NEAR's seven (crucible.cu, the NEAR block in `decide`): five whiskers across the front half, left (-90 degrees)
/// to right (+90), each the share of NEAR_RANGE the tank's centre could go that way, in half-tile steps, before the
/// hull has no room; then the route's next bend, the turn between the leg to the waypoint and the leg after it
/// (-1..1 is -pi..pi; 0 when the waypoint is the goal), and the waypoint's distance of RANGE.
pub fn near_senses(map: &Map, me: &Tank, wp: V2, straight: bool, field: &Field) -> [f32; NEAR_IN] {
    let mut out = [0.0f32; NEAR_IN];
    for k in 0..5 {
        let a = me.heading + (k as f32 - 2.0) * std::f32::consts::FRAC_PI_4;
        let mut f = 1.0;
        for i in 1..=(NEAR_RANGE * 2.0) as i32 {
            let s = i as f32 * 0.5;
            if no_room(map, me.pos.x + a.cos() * s, me.pos.y + a.sin() * s) {
                f = (s - 0.5) / NEAR_RANGE;
                break;
            }
        }
        out[k] = f;
    }
    let (wpx, wpy) = (wp.x - me.pos.x, wp.y - me.pos.y);
    out[6] = ((wpx * wpx + wpy * wpy).sqrt() / RANGE).min(1.0);
    if !straight {
        let (w2, _, _) = field.route_from(map, wp);
        let (b1, b2) = (wpy.atan2(wpx), (w2.y - wp.y).atan2(w2.x - wp.x));
        out[5] = wrap(b2 - b1) / std::f32::consts::PI;
    }
    out
}

/// The maze's state a tank keeps between steps: the route and arcs as last worked out, its step count, and what
/// its net last wrote to memory.
#[derive(Clone, Debug, Default)]
pub struct NavState {
    pub tick: u32,
    pub waypoint: V2,
    pub len: f32,
    pub walled: bool,
    pub straight: bool,
    pub arcs: [f32; 3],
    pub mem: [f32; MEM],
    /// NEAR's seven as last worked out: the five whiskers, the bend, the waypoint's distance.
    pub near: [f32; NEAR_IN],
}

/// What a maze net's route is toward: the enemy (the gun stays the script's), a pillbox not ours (to shell from
/// within the gun's reach, then take), or a point (to stand on).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Enemy(V2),
    Pillbox(V2),
    Point(V2),
}
impl Goal {
    pub fn at(self) -> V2 {
        match self {
            Goal::Enemy(p) | Goal::Pillbox(p) | Goal::Point(p) => p,
        }
    }
}

/// The goal in the game: the nearest enemy seen (as in crucible's duels), else the nearest live pillbox not ours,
/// else where the tank stands.
pub fn goal_of(obs: &Observation, me: &Tank) -> Goal {
    let by = |a: &V2, b: &V2| a.dist(me.pos).partial_cmp(&b.dist(me.pos)).unwrap();
    if let Some(e) = obs.tanks.iter().filter(|t| t.alive && !obs.allied(t.owner)).map(|t| t.pos).min_by(by) {
        return Goal::Enemy(e);
    }
    if let Some(p) = obs.pillboxes.iter().filter(|p| p.health > 0.0 && !p.owner.map(|o| obs.allied(o)).unwrap_or(false)).map(|p| p.pos).min_by(by) {
        return Goal::Pillbox(p);
    }
    Goal::Point(me.pos)
}

impl NavState {
    /// Work out the route and the arcs (every NAV_SENSE steps, as crucible does), and step the count.
    pub fn update(&mut self, map: &Map, me: &Tank, field: &Field) {
        if self.tick % NAV_SENSE == 0 {
            let (wp, len, walled) = field.route_from(map, me.pos);
            self.waypoint = wp;
            self.len = len;
            self.walled = walled;
            self.straight = (wp.x - field.goal.x).abs() < 1e-4 && (wp.y - field.goal.y).abs() < 1e-4;
            self.arcs = [arc_free(map, me, -1.0), arc_free(map, me, 0.0), arc_free(map, me, 1.0)];
            self.near = near_senses(map, me, wp, self.straight, field);
        }
        self.tick += 1;
    }

    /// The seven senses of crucible's NEAR block, from AT_NEAR (worked out with the route, kept between).
    pub fn near_senses(&self) -> [f32; NEAR_IN] {
        self.near
    }

    /// The nine senses of crucible's NAV block, from AT_NAV.
    pub fn senses(&self, me: &Tank) -> [f32; NAV_IN] {
        let rb = wrap((self.waypoint.y - me.pos.y).atan2(self.waypoint.x - me.pos.x) - me.heading);
        [rb.sin(), rb.cos(), (self.len / RANGE).min(1.0), if self.walled { 1.0 } else { 0.0 }, self.arcs[0], self.arcs[1], self.arcs[2], self.mem[0], self.mem[1]]
    }

    /// The rules under NAV (crucible's errand): toward an enemy, round a wall by the route when the line to it is
    /// not the hull's (the gun stays the script's); toward a pillbox not ours, by the route until it is in the
    /// gun's reach in a straight line, then face it and shell it; onto a point, to stand on it.
    pub fn errand(&self, me: &Tank, goal: Goal, rules: &mut [f32; 3]) {
        self.errand_with(me, goal, None, rules)
    }

    /// The errand with the guard first (crucible's GUARD_FIRST): `guard`, a live enemy seen within the gun's reach in
    /// a clear line, is fought before a goal's pillbox -- the script's answer stands.
    pub fn errand_with(&self, me: &Tank, goal: Goal, guard: Option<V2>, rules: &mut [f32; 3]) {
        if let (Goal::Pillbox(_), Some(_)) = (goal, guard) {
            return;
        }
        let wb = wrap((self.waypoint.y - me.pos.y).atan2(self.waypoint.x - me.pos.x) - me.heading);
        let to_wp = (wb / std::f32::consts::PI).clamp(-1.0, 1.0);
        match goal {
            Goal::Enemy(_) => {
                if !self.straight {
                    rules[0] = to_wp;
                    rules[1] = 1.0;
                }
            }
            Goal::Pillbox(p) => {
                let gd = p.dist(me.pos);
                if self.straight && gd < DIRECT_RANGE {
                    let pb = wrap((p.y - me.pos.y).atan2(p.x - me.pos.x) - me.heading);
                    rules[0] = (pb / std::f32::consts::PI).clamp(-1.0, 1.0);
                    rules[1] = if gd > DIRECT_RANGE - 0.5 { 1.0 } else { 0.0 };
                    rules[2] = if pb.abs() < 0.08 { 1.0 } else { -1.0 };
                } else {
                    rules[0] = to_wp;
                    rules[1] = 1.0;
                    rules[2] = -1.0;
                }
            }
            Goal::Point(p) => {
                rules[0] = to_wp;
                rules[1] = if p.dist(me.pos) > 0.8 { 1.0 } else { 0.0 };
                rules[2] = -1.0;
            }
        }
    }
}

fn wrap(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use treadcore_sim::map::Terrain;

    /// A clear square of grass round the first tank, its tiles' middles on whole numbers plus a half.
    fn world() -> (World, V2) {
        let mut w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
        w.pillboxes.clear();
        w.depots.clear();
        let c = w.tanks[0].pos;
        let (cx, cy) = ((c.x / 2.0).floor() * 2.0 + 1.0, (c.y / 2.0).floor() * 2.0 + 1.0);
        for dy in -30..=30 {
            for dx in -30..=30 {
                w.map.set(V2::new(cx + dx as f32, cy + dy as f32), Terrain::Grass);
            }
        }
        w.tanks[0].pos = V2::new(cx, cy);
        (w, V2::new(cx, cy))
    }

    #[test]
    fn a_wall_between_sends_the_route_round_it() {
        let (mut w, c) = world();
        // A wall six tiles long, two tiles east of the tank, across the line to a goal eight tiles east.
        for dy in -3..=3 {
            w.map.set(V2::new(c.x + 3.0, c.y + dy as f32), Terrain::Wall);
        }
        let goal = c + V2::new(8.0, 0.0);
        let f = Field::new(&w.map, goal);
        let (wp, len, walled) = f.route_from(&w.map, c);
        assert!(!walled);
        assert!((wp.y - c.y).abs() >= 3.0, "the waypoint goes round the wall's end: {:?}", wp);
        assert!(len > 8.0, "the way round is longer than the line: {}", len);
        assert!(hull_clear(&w.map, c, wp));
    }

    #[test]
    fn the_whiskers_feel_a_wall_ahead_and_not_beside() {
        // A wall seven tiles long whose near face is three tiles east of the tank, which faces east. Ahead: room at
        // 2.0 tiles (a full TANK_R, 0.75, to the face), none at 2.5, so (2.5 - 0.5) / 4. At 45 degrees: room at 3.0
        // (2.12 east), none at 3.5 (2.47 east), so (3.5 - 0.5) / 4. Left and right (north, south): clear.
        let (mut w, c) = world();
        for dy in -3..=3 {
            w.map.set(V2::new(c.x + 3.0, c.y + dy as f32), Terrain::Wall);
        }
        w.tanks[0].heading = 0.0;
        let goal = c + V2::new(0.0, 10.0);
        let f = Field::new(&w.map, goal);
        let n = near_senses(&w.map, &w.tanks[0], goal, true, &f);
        assert_eq!([n[0], n[1], n[2], n[3], n[4]], [1.0, 0.75, 0.5, 0.75, 1.0], "{:?}", n);
        assert_eq!(n[5], 0.0, "the waypoint is the goal: no bend");
        assert!((n[6] - 10.0 / RANGE).abs() < 1e-6, "the waypoint's distance of RANGE: {}", n[6]);
    }

    #[test]
    fn the_bend_turns_back_toward_a_goal_behind_a_wall() {
        let (mut w, c) = world();
        for dy in -3..=3 {
            w.map.set(V2::new(c.x + 3.0, c.y + dy as f32), Terrain::Wall);
        }
        let goal = c + V2::new(8.0, 0.0);
        let f = Field::new(&w.map, goal);
        let (wp, _, _) = f.route_from(&w.map, c);
        let n = near_senses(&w.map, &w.tanks[0], wp, false, &f);
        let side = (wp.y - c.y).signum();
        assert!(n[5] != 0.0 && n[5].abs() <= 1.0, "a bend at the wall's end: {:?} (waypoint {:?})", n, wp);
        assert!(n[5] * side < 0.0, "out to one side, the next leg turns back the other way: bend {} waypoint {:?}", n[5], wp);
    }

    #[test]
    fn an_open_line_is_the_goal_itself() {
        let (w, c) = world();
        let goal = c + V2::new(8.0, 4.0);
        let f = Field::new(&w.map, goal);
        let (wp, len, _) = f.route_from(&w.map, c);
        assert_eq!(wp, goal);
        assert!((len - c.dist(goal)).abs() < 1e-4);
    }

    #[test]
    fn the_arcs_see_a_wall_ahead() {
        let (mut w, c) = world();
        for dy in -6..=6 {
            w.map.set(V2::new(c.x + 3.0, c.y + dy as f32), Terrain::Wall);
        }
        let mut me = w.tanks[0].clone();
        me.heading = 0.0;
        me.speed = TANK_SPEED;
        assert!(arc_free(&w.map, &me, 0.0) < 0.5, "straight on into the wall");
        me.heading = std::f32::consts::PI;
        assert_eq!(arc_free(&w.map, &me, 0.0), 1.0, "away from it");
    }

    #[test]
    fn pressed_on_a_wall_the_way_out_leaves_it() {
        let (mut w, c) = world();
        for dy in -4..=4 {
            w.map.set(V2::new(c.x + 1.0, c.y + dy as f32), Terrain::Wall);
        }
        // The tank against the wall's west face (a hull's radius from it); its goal straight through the wall.
        let me = V2::new(c.x, c.y);
        let goal = c + V2::new(8.0, 0.0);
        let f = Field::new(&w.map, goal);
        let (wp, _, _) = f.route_from(&w.map, me);
        assert!(clearance(&w.map, wp.x, wp.y, 5.0) > clearance(&w.map, me.x, me.y, 5.0), "the waypoint has more room than the tank: {:?}", wp);
    }
}
