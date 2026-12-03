//! Siting (LAB-REPORT-DEPLOYABLES 5.2 and 5.2b; phase D4a): where a
//! pillbox does the most, as a tower-defense player places a tower.
//!
//! The ground an attacker drives over is read once: each threat's route
//! to home, sampled every half tile. A site is worth the samples its gun
//! reaches with a clear line, those already held by one of ours counted
//! at a share (`overlap`), and the samples where attackers stop to shoot
//! (a direct shot's range from home) counted more (`dwell`); plus a
//! little for a friend in reach, a clear ring and nearness to home.
//!
//! `plan` is the quick answer (5.2b, level 1): greedy, the best site,
//! then the best given that one, to the budget. It is checked by the
//! oracle (`make placement`, learn.rs), which plays a pillbox on every
//! candidate and measures what it does; the weights here are the dials
//! that close the gap between the two. They are constants until the
//! brain places with them (D4b), when they become weights.

use treadcore_sim::*;

/// The dials of a site's worth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteWeights {
    /// The attackers' ground the gun reaches with a clear line.
    pub cover: f32,
    /// What a sample already held by one of ours is still worth, a share.
    pub overlap: f32,
    /// More for each sample a direct shot's range from home, where an
    /// attacker stops to shoot.
    pub dwell: f32,
    /// Ours within the gun's reach of the site, up to two, as a share.
    pub support: f32,
    /// The share of the gun's ring with a clear line.
    pub sight: f32,
    /// Within `PILLBOX_SUPPLY_REACH` of home, where a depot feeds a pillbox its shells.
    pub feed: f32,
    /// Less for the attackers' ground a tank's gun reaches the site from and the pillbox's does not
    /// (between `PILLBOX_RANGE` and `DIRECT_RANGE`, a clear line), unless one of ours covers it: where
    /// an attacker shoots it without being shot (P2 of the first oracle run, 2 December).
    pub exposure: f32,
    /// More for a site well within the gun's reach of home (whole within `GUARD_FULL`, falling to
    /// nothing at the reach's edge): the attackers come to what is there and stop
    /// to shoot it, and a pillbox that reaches them then fires while they are busy. One farther out
    /// meets them alone (P1 on the fleet, 2 December: 2 to 2.7 kill-equivalents within 8 tiles of
    /// home, nearly none just beyond, whatever its cover).
    pub guard: f32,
    /// The scale at which cover saturates: cover counts as `c (1 - e^(-cover / c))`, so more of a
    /// long route in reach gives less and less. A pillbox's magazine and life cap what it can use, and
    /// in every case of the fleet's oracle the best site had less cover than the planner's pick
    /// (2 December). 0 is cover as it is.
    pub cover_scale: f32,
}

impl SiteWeights {
    pub const DEFAULT: SiteWeights = SiteWeights { cover: 1.0, overlap: 0.3, dwell: 3.0, support: 0.15, sight: 0.1, feed: 0.1, exposure: 1.0, guard: 0.5, cover_scale: 0.8 };
}

/// Sites are looked for within this of home, and no nearer than this.
pub const SITE_REACH: f32 = 14.0;
pub const SITE_CLEAR: f32 = DEPOT_RADIUS + 1.0;
/// The guard term is whole within this of home and falls to nothing at `PILLBOX_RANGE`.
pub const GUARD_FULL: f32 = PILLBOX_RANGE - 2.0;
/// The routes are sampled this often, tiles.
const STEP: f32 = 0.5;
/// The rays of the sight term.
const RAYS: usize = 16;

/// The attackers' ground: each sample and its weight, and how many
/// routes there were.
#[derive(Clone, Debug)]
pub struct Ground {
    pub home: V2,
    pub samples: Vec<(V2, f32)>,
    pub routes: usize,
}

impl Ground {
    /// Each threat's route to home on `map`, sampled. A threat with no
    /// route adds nothing.
    pub fn read(map: &Map, home: V2, threats: &[V2], w: &SiteWeights) -> Ground {
        let mut samples = Vec::new();
        let mut routes = 0;
        for &t in threats {
            let r = map.route(t, home);
            if r.is_empty() {
                continue;
            }
            routes += 1;
            let mut prev = t;
            for &p in &r {
                let n = (prev.dist(p) / STEP).ceil().max(1.0) as usize;
                for i in 1..=n {
                    let q = prev.lerp(p, i as f32 / n as f32);
                    let stop = (q.dist(home) - DIRECT_RANGE).abs() <= 1.0;
                    samples.push((q, if stop { 1.0 + w.dwell } else { 1.0 }));
                }
                prev = p;
            }
        }
        Ground { home, samples, routes }
    }
}

/// The terms of a site's worth, before their weights: cover (with `overlap` and `dwell` inside it),
/// support, sight, feed, exposure and guard, in that order (`TERMS`). The oracle writes them beside what
/// it measured, so the weights can be fitted to it (`scripts/fit-siting.py`).
pub const TERMS: [&str; 6] = ["cover", "support", "sight", "feed", "exposure", "guard"];

pub fn terms(map: &Map, g: &Ground, at: V2, ours: &[V2], w: &SiteWeights) -> [f32; 6] {
    if g.routes == 0 {
        return [0.0; 6];
    }
    let mut cover = 0.0;
    let mut exposed = 0.0;
    for &(q, wt) in &g.samples {
        let d = q.dist(at);
        if d > DIRECT_RANGE || !map.line_clear(at, q) {
            continue;
        }
        let held = ours.iter().any(|o| q.dist(*o) <= PILLBOX_RANGE && map.line_clear(*o, q));
        if d <= PILLBOX_RANGE {
            cover += wt * if held { w.overlap } else { 1.0 };
        } else if !held {
            exposed += wt;
        }
    }
    // A straight route through the middle of the ring gives one.
    let full = g.routes as f32 * (2.0 * PILLBOX_RANGE / STEP);
    let support = ours.iter().filter(|o| o.dist(at) <= PILLBOX_RANGE).count().min(2) as f32 / 2.0;
    let clear = (0..RAYS).filter(|k| map.line_clear(at, at + V2::from_heading(*k as f32 * std::f32::consts::TAU / RAYS as f32).scale(PILLBOX_RANGE))).count();
    let sight = clear as f32 / RAYS as f32;
    // Fed: within the reach a pillbox draws a depot's shells from (home is the depot's side).
    let feed = if at.dist(g.home) <= PILLBOX_SUPPLY_REACH { 1.0 } else { 0.0 };
    // Full within `GUARD_FULL` of home, nothing at `PILLBOX_RANGE`, a line between: a site on the
    // edge of the reach was the worst of those within it (P1 and P2 on the fleet, 2 December).
    let guard = ((PILLBOX_RANGE - at.dist(g.home)) / (PILLBOX_RANGE - GUARD_FULL)).clamp(0.0, 1.0);
    let cover = cover / full;
    let cover = if w.cover_scale > 0.0 { w.cover_scale * (1.0 - (-cover / w.cover_scale).exp()) } else { cover };
    [cover, support, sight, feed, exposed / full, guard]
}

/// What a pillbox at `at` is worth, with `ours` already standing.
pub fn value(map: &Map, g: &Ground, at: V2, ours: &[V2], w: &SiteWeights) -> f32 {
    let t = terms(map, g, at, ours, w);
    w.cover * t[0] + w.support * t[1] + w.sight * t[2] + w.feed * t[3] - w.exposure * t[4] + w.guard * t[5]
}

/// Every tile a squad could raise a pillbox on near home: open ground
/// (not forest, water, a wall or the depot), `PILLBOX_SPACING` from
/// ours, and a walk from home. Row by row, so the order is the same on
/// every machine.
pub fn candidates(map: &Map, home: V2, ours: &[V2]) -> Vec<V2> {
    let (cx, cy) = home.tile();
    let r = SITE_REACH.ceil() as i32;
    let mut out = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            let p = V2::new((cx + dx) as f32 + 0.5, (cy + dy) as f32 + 0.5);
            let d = p.dist(home);
            if d > SITE_REACH || d < SITE_CLEAR || !map.in_bounds(p) {
                continue;
            }
            let t = map.at(p);
            if !t.passable() || matches!(t, Terrain::Forest | Terrain::Depot) {
                continue;
            }
            if ours.iter().any(|o| o.dist(p) < PILLBOX_SPACING) {
                continue;
            }
            if map.route(home, p).is_empty() {
                continue;
            }
            out.push(p);
        }
    }
    out
}

/// Every candidate with its worth, best first (ties in the candidates'
/// order).
pub fn ranked(map: &Map, g: &Ground, ours: &[V2], w: &SiteWeights) -> Vec<(V2, f32)> {
    let mut v: Vec<(V2, f32)> = candidates(map, g.home, ours).into_iter().map(|p| (p, value(map, g, p, ours, w))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}

/// The quick answer (5.2b): `n` sites, greedy, each the best given the
/// ones before it and `ours`.
pub fn plan(map: &Map, home: V2, threats: &[V2], ours: &[V2], n: usize, w: &SiteWeights) -> Vec<(V2, f32)> {
    let g = Ground::read(map, home, threats, w);
    let mut have = ours.to_vec();
    let mut out = Vec::new();
    for _ in 0..n {
        let Some(&best) = ranked(map, &g, &have, w).first() else { break };
        have.push(best.0);
        out.push(best);
    }
    out
}

/// How many sites the joint plan considers at each step.
pub const JOINT_BEAM: usize = 10;

/// What a set of sites is worth together: each scored with all the others standing.
pub fn joint_value(map: &Map, g: &Ground, sites: &[V2], ours: &[V2], w: &SiteWeights) -> f32 {
    (0..sites.len())
        .map(|i| {
            let others: Vec<V2> = ours.iter().copied().chain(sites.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| *p)).collect();
            value(map, g, sites[i], &others, w)
        })
        .sum()
}

/// Tried and set aside (f16926d, 2 December): on P2 it spread the pair to the gaps and lost 0.88
/// kill-equivalents to greedy's pair by home, because the worth it maximises pays for spread cover.
/// Kept for when the worth is right; the scenario runner plans greedily.
///
/// The quick answer for several pillboxes at once (5.2b; Paul, 2 December: "do a and b"): `n` sites
/// scored together (`joint_value`), not one after another as if each would stand alone. A beam of
/// `JOINT_BEAM`: the best single sites, each set extended by the best sites given it, the best
/// `JOINT_BEAM` sets kept at each size. One site is `plan`'s. Ties keep the candidates' order.
pub fn plan_joint(map: &Map, home: V2, threats: &[V2], ours: &[V2], n: usize, w: &SiteWeights) -> Vec<V2> {
    let g = Ground::read(map, home, threats, w);
    if n == 0 {
        return Vec::new();
    }
    let mut beam: Vec<Vec<V2>> = ranked(map, &g, ours, w).into_iter().take(JOINT_BEAM).map(|(p, _)| vec![p]).collect();
    for _ in 1..n {
        let mut next: Vec<(Vec<V2>, f32)> = Vec::new();
        for set in &beam {
            let have: Vec<V2> = ours.iter().chain(set.iter()).copied().collect();
            for (p, _) in ranked(map, &g, &have, w).into_iter().take(JOINT_BEAM) {
                let mut s = set.clone();
                s.push(p);
                // The same sites in another order are one set.
                let mut key = s.clone();
                key.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
                if next.iter().any(|(t, _)| {
                    let mut k = t.clone();
                    k.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
                    k == key
                }) {
                    continue;
                }
                let v = joint_value(map, &g, &s, ours, w);
                next.push((s, v));
            }
        }
        next.sort_by(|a, b| b.1.total_cmp(&a.1));
        next.truncate(JOINT_BEAM);
        if next.is_empty() {
            break;
        }
        beam = next.into_iter().map(|(s, _)| s).collect();
    }
    beam.into_iter().next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field of grass with a wall across it, one gap: the routes from
    /// beyond the wall all pass the gap.
    fn choke() -> (Map, V2, Vec<V2>) {
        let mut m = Map::generate(7);
        for y in 0..m.h as i32 {
            for x in 0..m.w as i32 {
                m.set(V2::new(x as f32 + 0.5, y as f32 + 0.5), Terrain::Grass);
            }
        }
        for x in 0..m.w as i32 {
            if !(30..=31).contains(&x) {
                m.set(V2::new(x as f32 + 0.5, 20.5), Terrain::Wall);
            }
        }
        let home = V2::new(30.5, 34.5);
        (m, home, vec![V2::new(8.5, 4.5), V2::new(55.5, 4.5)])
    }

    /// The first site guards home on the attackers' way in: well within the gun's reach of home,
    /// on the gap's side of it. (It was "covers the gap" until the fleet's oracle, 2 December: a
    /// pillbox forward at the gap meets the attackers alone; one by home fires while they shoot.)
    #[test]
    fn the_first_site_guards_home_on_the_way_in() {
        let (m, home, threats) = choke();
        let p = plan(&m, home, &threats, &[], 1, &SiteWeights::DEFAULT);
        let (at, v) = p[0];
        assert!(v > 0.0);
        assert!(at.dist(home) <= GUARD_FULL + 0.01, "{:?} is not well within reach of home", at);
        assert!(at.y < home.y, "{:?} is not on the gap's side of home", at);
    }

    #[test]
    fn the_second_site_is_spaced_and_supports_the_first() {
        let (m, home, threats) = choke();
        let p = plan(&m, home, &threats, &[], 2, &SiteWeights::DEFAULT);
        assert_eq!(p.len(), 2);
        let d = p[0].0.dist(p[1].0);
        assert!(d >= PILLBOX_SPACING, "too close: {:.1}", d);
        assert!(p[1].1 <= p[0].1 + 1e-6, "the greedy second is worth no more than the first");
    }

    #[test]
    fn a_wall_between_takes_the_cover_away() {
        let (m, home, threats) = choke();
        let g = Ground::read(&m, home, &threats, &SiteWeights::DEFAULT);
        // Beside the gap on the far side of the wall's line but walled off from the route: x = 10, y = 22.
        let near_gap = value(&m, &g, V2::new(30.5, 23.5), &[], &SiteWeights::DEFAULT);
        let behind = value(&m, &g, V2::new(10.5, 23.5), &[], &SiteWeights::DEFAULT);
        assert!(near_gap > behind, "{} <= {}", near_gap, behind);
    }

    /// Each file in scenarios/placement/ places its planner's pillboxes where the planner says,
    /// and an override from the oracle wins (a second of play, under the pinned brain).
    #[test]
    fn the_placement_files_place_by_the_planner() {
        use crate::scenario::{parse, run_seeded, with_base, Value, SITE_OVERRIDE};
        let dir = crate::scenario::find("scenarios/placement");
        let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().map(|x| x == "toml").unwrap_or(false)).collect();
        files.sort();
        assert!(files.len() >= 3);
        for f in &files {
            let mut doc = parse(&std::fs::read_to_string(f).unwrap()).unwrap();
            doc.top.insert("seconds".into(), Value::Num(1.0));
            let (o, _) = with_base(crate::weights::Settings::pinned(), || run_seeded(&doc, Some(9_600_000))).unwrap();
            assert!(!o.sites.is_empty(), "{}: no planner's pillbox", f.display());
            for s in &o.sites {
                // One pillbox: the planner's best site. Several are planned together, so each is a
                // candidate, not always the first given the others.
                if o.sites.len() == 1 {
                    assert_eq!(s.ranked[0].0, s.planned, "{}", f.display());
                } else {
                    assert!(s.ranked.iter().any(|r| r.0 == s.planned), "{}", f.display());
                }
                assert_eq!(s.at, s.planned, "{}", f.display());
            }
            let moved = V2::new(o.sites[0].home.x + 3.5, o.sites[0].home.y + 3.5);
            SITE_OVERRIDE.with(|x| *x.borrow_mut() = vec![Some(moved)]);
            let (o2, _) = with_base(crate::weights::Settings::pinned(), || run_seeded(&doc, Some(9_600_000))).unwrap();
            SITE_OVERRIDE.with(|x| x.borrow_mut().clear());
            assert_eq!(o2.pillbox_damage.len(), o.pillbox_damage.len());
            assert!(o2.sites[0].planned == o.sites[0].planned, "the record keeps the planner's pick");
            assert_eq!(o2.sites[0].at, moved, "the oracle's site wins");
        }
    }

    /// Two sites planned together are worth no less together than greedy's two.
    #[test]
    fn the_joint_pair_is_worth_at_least_the_greedy_pair() {
        let (m, home, threats) = choke();
        let g = Ground::read(&m, home, &threats, &SiteWeights::DEFAULT);
        let greedy: Vec<V2> = plan(&m, home, &threats, &[], 2, &SiteWeights::DEFAULT).into_iter().map(|p| p.0).collect();
        let joint = plan_joint(&m, home, &threats, &[], 2, &SiteWeights::DEFAULT);
        assert_eq!(joint.len(), 2);
        assert!(joint[0].dist(joint[1]) >= PILLBOX_SPACING);
        let (vg, vj) = (joint_value(&m, &g, &greedy, &[], &SiteWeights::DEFAULT), joint_value(&m, &g, &joint, &[], &SiteWeights::DEFAULT));
        assert!(vj >= vg - 1e-5, "joint {} < greedy {}", vj, vg);
        assert_eq!(plan_joint(&m, home, &threats, &[], 1, &SiteWeights::DEFAULT)[0], greedy[0]);
    }

    #[test]
    fn the_plan_is_the_same_every_time() {
        let (m, home, threats) = choke();
        let a = plan(&m, home, &threats, &[], 3, &SiteWeights::DEFAULT);
        let b = plan(&m, home, &threats, &[], 3, &SiteWeights::DEFAULT);
        assert_eq!(a, b);
    }
}

