//! CRUCIBLE'S SENSES FROM TREADCORE'S WORLD (orrery's docs/one-net-plan.md, phase U2, its first part): what a
//! crucible net reads, computed from a treadcore Observation and map, so a GPU champion can play the game. This is
//! crucible's `sense` (crucible.cu) for its WORLD build, number for number: the twelve rays and the eight scalars
//! (the first 32), the hybrid's three rules (given by the caller: the rules' own answer this step), and the
//! world's twenty (twelve pillbox rays, the nearest pillbox, the gun) -- 55 inputs, a world hybrid's. The maze's
//! nine and NEAR's seven are the next part.
//!
//! The arena is the map: crucible's walls and pillars are treadcore's tiles a tank cannot cross (wall, concrete,
//! water), its edge the map's; a ray stops at the first such tile's edge, found exactly by walking the grid
//! (Amanatides and Woo's traversal), so a crucible wall whose box sits on tile edges reads the same distance.
//! Crucible's numbers are treadcore's own (crucible is built with them, `R_*` from rules.rs): VMAX is TANK_SPEED,
//! HP TANK_ARMOR, RELOAD RELOAD_TICKS in seconds, SHELLS TANK_SHELLS, PB_HEALTH PILLBOX_HEALTH, PB_RANGE
//! PILLBOX_RANGE, PB_RELOAD PILLBOX_RELOAD_TICKS in seconds; RANGE (40), VISION (10) and PB_HIT (HIT_R + 0.5) are
//! crucible's own. TANK_R is the game's hull (0.75, as styles.rs; crucible's WORLD builds moved to it from 1.0 on 17
//! December 2026, the two in lockstep: "we do need them to represent the same world").
use treadcore_sim::map::Map;
use treadcore_sim::rules::*;
use treadcore_sim::*;

pub const RAYS: usize = 12;
pub const RANGE: f32 = 40.0;
pub const VISION: f32 = 10.0;
pub const TANK_R: f32 = 0.75;
pub const PB_HIT: f32 = 0.8 + 0.5;
pub const CONCEAL_RANGE: f32 = 3.0;
/// Where the hybrid's rules and the world's senses start, as crucible lays out a world hybrid.
pub const AT_RULES: usize = 32;
pub const AT_WORLD: usize = 35;
pub const WORLD_HYBRID: usize = 55;

fn reload_s() -> f32 {
    RELOAD_TICKS as f32 / TICK_HZ as f32
}
fn pb_reload_s() -> f32 {
    PILLBOX_RELOAD_TICKS as f32 / TICK_HZ as f32
}

/// Does this tile stop a tank? Off the map does.
fn blocked(map: &Map, tx: i32, ty: i32) -> bool {
    if tx < 0 || ty < 0 || tx >= map.w as i32 || ty >= map.h as i32 {
        return true;
    }
    !map.at(V2::new(tx as f32 + 0.5, ty as f32 + 0.5)).passable()
}

/// The distance along a ray from (x, y), direction (dx, dy) of length 1, to the edge of the first tile a tank
/// cannot cross, or the map's edge; `max` when there is none nearer.
pub fn ray_tiles(map: &Map, x: f32, y: f32, dx: f32, dy: f32, max: f32) -> f32 {
    let (mut tx, mut ty) = (x.floor() as i32, y.floor() as i32);
    if blocked(map, tx, ty) {
        return 0.0;
    }
    let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
    let inv = |d: f32| if d.abs() < 1e-9 { f32::INFINITY } else { 1.0 / d.abs() };
    let (ix, iy) = (inv(dx), inv(dy));
    // A ray along an axis never reaches the other axis's edges (and 0 x infinity would be NaN, not that).
    let first = |d: f32, p: f32, t: i32, i: f32| if !i.is_finite() { f32::INFINITY } else if d > 0.0 { (t as f32 + 1.0 - p) * i } else { (p - t as f32) * i };
    let mut nx = first(dx, x, tx, ix);
    let mut ny = first(dy, y, ty, iy);
    loop {
        let t;
        if (nx - ny).abs() < 1e-4 {
            // Through a corner (to a ten-thousandth of a tile, past the floats' drift): a ray of no width touches
            // the two side tiles at a point and goes on into the diagonal one.
            t = nx;
            tx += sx;
            ty += sy;
            nx += ix;
            ny += iy;
        } else if nx < ny {
            t = nx;
            tx += sx;
            nx += ix;
        } else {
            t = ny;
            ty += sy;
            ny += iy;
        }
        if t >= max {
            return max;
        }
        if blocked(map, tx, ty) {
            return t;
        }
    }
}

/// crucible's ray_circle: the distance along a ray to a circle entered from outside; none (1e9) from inside.
pub fn ray_circle(ox: f32, oy: f32, dx: f32, dy: f32, cx: f32, cy: f32, r: f32) -> f32 {
    let (fx, fy) = (ox - cx, oy - cy);
    let b = fx * dx + fy * dy;
    let c = fx * fx + fy * fy - r * r;
    let disc = b * b - c;
    if disc < 0.0 {
        return 1e9;
    }
    let t = -b - disc.sqrt();
    if t > 0.0 {
        t
    } else {
        1e9
    }
}

/// Where a shell is at a tick: on its line from where it left to where it lands, by the ticks of its flight.
fn shell_at(s: &Shell, tick: Tick) -> V2 {
    let span = s.impact_tick.saturating_sub(s.launch_tick).max(1) as f32;
    let f = (tick.saturating_sub(s.launch_tick) as f32 / span).clamp(0.0, 1.0);
    V2::new(s.from.x + (s.impact.x - s.from.x) * f, s.from.y + (s.impact.y - s.from.y) * f)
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

/// A tank deep in the forest is not seen from further than CONCEAL_RANGE (crucible's hidden_from): the tile it
/// is on and its four neighbours all forest stand for crucible's grove a tile deep.
fn hidden(map: &Map, p: V2, dist: f32) -> bool {
    if dist <= CONCEAL_RANGE {
        return false;
    }
    [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(ox, oy)| map.at(V2::new(p.x + ox, p.y + oy)) == map::Terrain::Forest)
}

/// Is the line from a to b clear of tiles that stop a shot (crucible's line_clear, for a pillbox's eye)?
fn line_clear(map: &Map, a: V2, b: V2) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 1e-4 {
        return true;
    }
    let n = (d * 4.0) as i32;
    (1..n).all(|k| {
        let f = k as f32 / n as f32;
        !map.at(V2::new(a.x + dx * f, a.y + dy * f)).blocks_fire()
    })
}

/// The 55 senses of a world hybrid for the observing tank, crucible's layout; `rules` the scripted tank's own
/// turn, speed and fire this step (inputs 32 to 34). None for a tank that is not alive.
pub fn crucible_senses(obs: &Observation, map: &Map, rules: [f32; 3]) -> Option<Vec<f32>> {
    let me = obs.me.as_ref().filter(|t| t.alive)?;
    let mut x = vec![0.0f32; WORLD_HYBRID];
    // The enemy: the nearest live tank of another side (crucible's duel has one).
    let en = obs.tanks.iter().filter(|t| t.alive && !obs.allied(t.owner)).min_by(|a, b| a.pos.dist(me.pos).partial_cmp(&b.pos.dist(me.pos)).unwrap());
    let hostile_pb: Vec<&Pillbox> = obs.pillboxes.iter().filter(|p| p.health > 0.0 && !p.owner.map(|o| obs.allied(o)).unwrap_or(false)).collect();
    for r in 0..RAYS {
        let ang = me.heading + r as f32 * (std::f32::consts::TAU / RAYS as f32);
        let (dx, dy) = (ang.cos(), ang.sin());
        let tw = ray_tiles(map, me.pos.x, me.pos.y, dx, dy, 1e9);
        let mut te = en.map(|e| ray_circle(me.pos.x, me.pos.y, dx, dy, e.pos.x, e.pos.y, TANK_R)).unwrap_or(1e9);
        if te > VISION {
            te = 1e9;
        }
        if te < 1e8 && en.map(|e| hidden(map, e.pos, te)).unwrap_or(false) {
            te = 1e9;
        }
        let tp = hostile_pb.iter().map(|p| ray_circle(me.pos.x, me.pos.y, dx, dy, p.pos.x, p.pos.y, PB_HIT)).fold(1e9f32, f32::min);
        x[AT_WORLD + r] = if tp < tw && tp < RANGE { 1.0 - tp / RANGE } else { 0.0 };
        let near = tw.min(te).min(RANGE);
        x[2 * r] = 1.0 - near / RANGE;
        x[2 * r + 1] = if te < tw && te < RANGE { 1.0 - te / RANGE } else { 0.0 };
    }
    x[24] = me.speed / TANK_SPEED;
    x[25] = me.armor / TANK_ARMOR;
    x[26] = if me.reload == 0 { 1.0 } else { 0.0 };
    if let Some(e) = en {
        x[27] = e.armor / TANK_ARMOR;
        let b = wrap((e.pos.y - me.pos.y).atan2(e.pos.x - me.pos.x) - me.heading);
        x[28] = b.sin();
        x[29] = b.cos();
        // The enemy's shell in flight nearest the tank, within 10 (crucible keeps the enemy's one shell).
        let sd = obs.shells.iter().filter(|s| s.owner == e.owner).map(|s| shell_at(s, obs.tick).dist(me.pos)).fold(1e9f32, f32::min);
        x[30] = if sd < 10.0 { 1.0 - sd / 10.0 } else { 0.0 };
    } else {
        x[28] = 0.0;
        x[29] = 1.0;
    }
    x[31] = 1.0;
    x[AT_RULES..AT_RULES + 3].copy_from_slice(&rules);
    // The nearest live pillbox not ours, and the gun.
    let w = &mut x[AT_WORLD..];
    if let Some(p) = hostile_pb.iter().min_by(|a, b| a.pos.dist(me.pos).partial_cmp(&b.pos.dist(me.pos)).unwrap()) {
        let d = p.pos.dist(me.pos);
        let pb = wrap((p.pos.y - me.pos.y).atan2(p.pos.x - me.pos.x) - me.heading);
        w[12] = pb.sin();
        w[13] = pb.cos();
        w[14] = (1.0 - d / RANGE).max(0.0);
        w[15] = (p.reload as f32 / TICK_HZ as f32).max(0.0) / pb_reload_s();
        w[16] = p.health / PILLBOX_HEALTH;
        w[17] = if d <= PILLBOX_RANGE && line_clear(map, p.pos, me.pos) { 1.0 } else { 0.0 };
    }
    w[18] = me.shells as f32 / TANK_SHELLS as f32;
    w[19] = (me.reload as f32 / TICK_HZ as f32).max(0.0) / reload_s();
    reward_senses(obs, me, &mut x);
    Some(x)
}

/// A crate's size in the reward sense: what it holds, of crucible's crate of six shells, at most 1.
pub const CRATE_SHELLS: f32 = 6.0;

/// THE REWARD SENSE, as crucible's reward_senses (Paul, 17 December 2026: "Perhaps add a new sense for crates or any
/// reward"; "I like 3: repurpose"): input 31, once a constant 1, is how far the nearest reward in the tank's own sight
/// is (1: none within VISION); AT_WORLD + 5 and 6, once the pillbox rays behind the tank, its bearing; AT_WORLD + 7,
/// once the third, its size. A net trained before reads what it always read where no reward is in sight. Today a
/// reward is a crate that holds something.
pub fn reward_senses(obs: &Observation, me: &Tank, x: &mut [f32]) {
    let best = obs
        .crates
        .iter()
        .filter(|c| !c.empty())
        .map(|c| (c.pos.dist(me.pos), c))
        .filter(|(d, _)| *d < VISION)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match best {
        Some((d, c)) => {
            let b = wrap((c.pos.y - me.pos.y).atan2(c.pos.x - me.pos.x) - me.heading);
            let held = c.shells as f32 + c.material as f32 + c.ore as f32 + c.oil as f32;
            x[31] = d / VISION;
            x[AT_WORLD + 5] = b.sin();
            x[AT_WORLD + 6] = b.cos();
            x[AT_WORLD + 7] = (held / CRATE_SHELLS).min(1.0);
        }
        None => {
            x[31] = 1.0;
            x[AT_WORLD + 5] = 0.0;
            x[AT_WORLD + 6] = 0.0;
            x[AT_WORLD + 7] = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use treadcore_sim::map::Terrain;

    /// Two tanks on a generated map, no pillbox or depot, the ground round the first cleared to grass.
    fn world() -> World {
        let mut w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
        w.pillboxes.clear();
        w.depots.clear();
        let c = w.tanks[0].pos;
        for dy in -20..=20 {
            for dx in -20..=20 {
                w.map.set(V2::new(c.x.floor() + dx as f32 + 0.5, c.y.floor() + dy as f32 + 0.5), Terrain::Grass);
            }
        }
        w.tanks[1].pos = c + V2::new(0.0, 30.0);
        w
    }

    #[test]
    fn a_wall_ahead_is_read_at_its_edge() {
        let mut w = world();
        let c = w.tanks[0].pos;
        let (cx, cy) = (c.x.floor() + 0.5, c.y.floor() + 0.5);
        w.tanks[0].pos = V2::new(cx, cy);
        w.tanks[0].heading = 0.0;
        // A wall five tiles east: its west edge is 4.5 tiles from the tank's centre.
        for dy in -3..=3 {
            w.map.set(V2::new(cx + 5.0, cy + dy as f32), Terrain::Wall);
        }
        let obs = w.observe(0);
        let x = crucible_senses(&obs, &w.map, [0.0; 3]).unwrap();
        assert!((x[0] - (1.0 - 4.5 / RANGE)).abs() < 1e-5, "ray 0 read {}", x[0]);
        // Straight behind (ray 6) is open grass for twenty tiles at least.
        assert!(x[12] < 1.0 - 19.0 / RANGE, "ray 6 read {}", x[12]);
        assert_eq!(x[31], 1.0);
    }

    #[test]
    fn an_enemy_ahead_lights_its_ray_and_its_bearing() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].heading = 0.0;
        w.tanks[1].pos = c + V2::new(6.0, 0.0);
        w.tanks[1].armor = TANK_ARMOR;
        let obs = w.observe(0);
        let x = crucible_senses(&obs, &w.map, [0.0; 3]).unwrap();
        // The ray meets the enemy's hull, TANK_R short of its centre.
        assert!((x[1] - (1.0 - (6.0 - TANK_R) / RANGE)).abs() < 1e-4, "enemy on ray 0: {}", x[1]);
        assert!(x[28].abs() < 1e-5 && (x[29] - 1.0).abs() < 1e-5, "bearing {} {}", x[28], x[29]);
        assert_eq!(x[27], 1.0);
    }

    #[test]
    fn a_crate_ahead_is_the_reward_and_a_far_one_is_none() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].heading = 0.0;
        let crate_at = |p: V2| Crate { id: 9999, pos: p, shells: 6, material: 0, ore: 0, oil: 0, from: 1, until: u64::MAX };
        // None in sight: the constant 1 and nothing where the rays behind were.
        let x = crucible_senses(&w.observe(0), &w.map, [0.0; 3]).unwrap();
        assert_eq!((x[31], x[AT_WORLD + 5], x[AT_WORLD + 6], x[AT_WORLD + 7]), (1.0, 0.0, 0.0, 0.0));
        // Five tiles dead ahead: half of VISION away, bearing 0, a full crate.
        w.crates.push(crate_at(c + V2::new(5.0, 0.0)));
        let x = crucible_senses(&w.observe(0), &w.map, [0.0; 3]).unwrap();
        assert!((x[31] - 0.5).abs() < 1e-5, "reward far {}", x[31]);
        assert!(x[AT_WORLD + 5].abs() < 1e-5 && (x[AT_WORLD + 6] - 1.0).abs() < 1e-5, "bearing {} {}", x[AT_WORLD + 5], x[AT_WORLD + 6]);
        assert_eq!(x[AT_WORLD + 7], 1.0);
        // Out of the tank's own sight it is no reward to sense.
        w.crates.clear();
        w.crates.push(crate_at(c + V2::new(0.0, -15.0)));
        let x = crucible_senses(&w.observe(0), &w.map, [0.0; 3]).unwrap();
        assert_eq!(x[31], 1.0);
    }

    #[test]
    fn the_gun_and_the_rules_are_in_their_places() {
        let mut w = world();
        w.tanks[0].shells = TANK_SHELLS / 2;
        let obs = w.observe(0);
        let x = crucible_senses(&obs, &w.map, [0.25, 1.0, -1.0]).unwrap();
        assert_eq!(&x[AT_RULES..AT_RULES + 3], &[0.25, 1.0, -1.0]);
        assert!((x[AT_WORLD + 18] - 0.5).abs() < 1e-6);
        assert_eq!(x.len(), WORLD_HYBRID);
    }

    #[test]
    fn the_grid_walk_matches_a_plain_march() {
        // Every direction from a tile's middle: the exact walk agrees with a march in steps of a hundredth.
        let mut w = world();
        let c = w.tanks[0].pos;
        let (cx, cy) = (c.x.floor() + 0.5, c.y.floor() + 0.5);
        for k in 0..12 {
            w.map.set(V2::new(cx + 3.0 + k as f32 % 3.0, cy - 4.0 + k as f32), Terrain::Wall);
        }
        for a in 0..72 {
            let ang = a as f32 * 5.0f32.to_radians();
            let (dx, dy) = (ang.cos(), ang.sin());
            let exact = ray_tiles(&w.map, cx, cy, dx, dy, 30.0);
            let mut t = 0.0f32;
            while t < 30.0 && w.map.at(V2::new(cx + dx * t, cy + dy * t)).passable() {
                t += 0.01;
            }
            assert!((exact - t.min(30.0)).abs() < 0.02, "angle {}: {} against {}", a * 5, exact, t);
        }
    }
}
