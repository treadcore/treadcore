//! The ledger (roadmap step 12g, LAB-REPORT-BRAIN.md section 8). Every
//! census match writes one JSON line per seat: the genome (the weights,
//! the capabilities, the seed, the role) beside what the seat did, so a
//! high score can be played again (the sim is deterministic: the line
//! and the map are the match) and its weights bred from
//! (`scripts/tune.sh`).
//!
//! `Tally` counts as the match runs, from the world's events and, once a
//! second, from what each team holds; `records` writes the lines.
//! Ratings are Elo over the ledger's matches: a genome's team placed
//! above another's in a match counts as a win against it, so a lucky
//! score against weak opponents counts for less than a steady one
//! against strong ones.

use crate::weights::Settings;
use serde::{Deserialize, Serialize};
use treadcore_sim::*;

/// One seat's genome.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Genome {
    /// A hash of the weights, the capabilities and the role: the key.
    pub id: String,
    pub weights: Vec<f32>,
    pub caps: u64,
    pub seed: u64,
    pub role: String,
    pub parent: Option<String>,
}

impl Genome {
    /// The genome of these Settings in this role, its id their hash.
    pub fn of(s: &Settings, seed: u64, role: &str, parent: Option<String>) -> Genome {
        // FNV-1a over the weights' bits, the capabilities and the role.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |b: u8| {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        };
        for w in &s.w.0 {
            w.to_bits().to_le_bytes().into_iter().for_each(&mut eat);
        }
        s.caps.0.to_le_bytes().into_iter().for_each(&mut eat);
        role.bytes().for_each(&mut eat);
        Genome { id: format!("{:016x}", h), weights: s.w.0.clone(), caps: s.caps.0, seed, role: role.to_string(), parent }
    }
}

/// What a seat did in a match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub team: Option<TeamId>,
    pub won: bool,
    pub kills: u32,
    pub deaths: u32,
    pub revives: u32,
    /// Anything the seat's squad built.
    pub built: u32,
    pub road_tiles: u32,
    pub bridge_tiles: u32,
    /// Game 6: ore the seat's squad mined, and shells its side's smelters made from it.
    #[serde(default)]
    pub ore: u32,
    #[serde(default)]
    pub smelted: u32,
    /// Ore the seat unloaded at a smelter (LR 137): `smelted` is the smelter's owner's, so a seat that
    /// mines and never arrives shows only here, as a gap between `ore` and `ore_in`.
    #[serde(default)]
    pub ore_in: u32,
    /// Game 7: oil the seat pumped; its supply at the end; its workers lost to a splash, and the
    /// workers of others it took.
    #[serde(default)]
    pub oil: u32,
    #[serde(default)]
    pub supply: u32,
    #[serde(default)]
    pub workers_lost: u32,
    #[serde(default)]
    pub workers_taken: u32,
    /// The pillboxes and depots the seat's team held, summed each second.
    pub held_s: u32,
    /// The rewards' counts (LR 84). Direct shells of the seat's main gun
    /// that hit a hostile tank.
    #[serde(default)]
    pub direct_hits: u32,
    /// Damage the seat did to hostile pillboxes, in pillboxes' health
    /// (`PILLBOX_HEALTH` is 1).
    #[serde(default)]
    pub pillbox_damage: f32,
    /// Pillboxes the seat's squad took: neutral, and from a hostile.
    #[serde(default)]
    pub neutral_taken: u32,
    #[serde(default)]
    pub enemy_taken: u32,
    /// Hostile tanks the seat killed within `DEFEND_R` of a live
    /// pillbox of its team.
    #[serde(default)]
    pub defends: u32,
    /// The seat's team took every pillbox that began neutral itself.
    #[serde(default)]
    pub all_neutral: bool,
    /// Times the seat's tank went inside an enemy base, a visit once.
    #[serde(default)]
    pub base_entries: u32,
    /// Trips that laid a mine on the enemy's side of the line and came back over it alive.
    #[serde(default)]
    pub raids: u32,
    /// Hostile tanks the seat's mines caught.
    #[serde(default)]
    pub mine_hits: u32,
    /// Crates the seat's tank took (game 13), a dropped tank's or the map's: counted, not weighed (17 December 2026;
    /// what a crate is worth in the score is Paul's to set, docs/reward-ledger.md).
    #[serde(default)]
    pub crates_taken: u32,
    /// Fortresses (Paul, 17 December 2026: "a major reward for a complete fortress"): how often the seat's team
    /// completed one, the seconds it kept one, and the match second it first stood (0: never). Counted, not in the
    /// score (`fortress_terms`; adopting them is Paul's).
    #[serde(default)]
    pub fortresses: u32,
    #[serde(default)]
    pub fortress_s: u32,
    #[serde(default)]
    pub fortress_first_s: u32,
    /// Each second a fortress was kept, its road's worth (`fortress_link`) summed: the trickle's count.
    #[serde(default)]
    pub fortress_link_s: u32,
    /// Trips left from a base with shells near full, after a trip that fired.
    #[serde(default)]
    pub full_sorties: u32,
    /// Trips ended at a base with shells low.
    #[serde(default)]
    pub low_returns: u32,
    /// Arrivals at a stocked base other than the last one.
    #[serde(default)]
    pub rotations: u32,
    /// Castles the seat's team stood, summed each second.
    #[serde(default)]
    pub castle_s: u32,
    /// Tiles gained on the nearest base not the seat's side's, its best for that base, so
    /// driving back and forth earns nothing past the first time.
    #[serde(default)]
    pub advanced: u32,
    /// Of those, the tiles gained with a chain on a pillbox or base.
    #[serde(default)]
    pub towed: u32,
    /// Things built within `FORWARD_BUILD` of the line.
    #[serde(default)]
    pub forward_built: u32,
    /// Stages of the advance done within `ADVANCE_FOR` of a capture: a call, a chain, wood, road.
    #[serde(default)]
    pub advance_stages: u32,
    /// The base (LR 139, Paul, 4 November: "for bases, repair rate"): pillboxes and structures of the
    /// side the seat's squad mended, a finished repair each.
    #[serde(default)]
    pub repairs: u32,
    /// "Workers mining forests around bases should receive reward, because now base fills faster":
    /// trees the seat's squad felled for wood within `BASE_REACH` of a depot of its side.
    #[serde(default)]
    pub wood_near: u32,
    /// The team's guns, shared by its seats as its castles are ("give well defended pillboxes average
    /// time duration and longest best turret survival and its killrate"): the share of the match its
    /// pillboxes stood, averaged over every pillbox it held; the longest-standing one's share; hostile
    /// tanks its pillboxes killed; and those kills a pillbox per ten minutes.
    #[serde(default)]
    pub pillbox_life: f32,
    #[serde(default)]
    pub turret_longest: f32,
    #[serde(default)]
    pub turret_kills: u32,
    #[serde(default)]
    pub turret_rate: f32,
    /// The share of the match the base's guns stood ready: the team's pillboxes within `BASE_REACH` of
    /// a depot of its side, alive and holding shells, of all of them ("useful rate": its guns ready).
    #[serde(default)]
    pub guns_ready: f32,
}

/// How far a base reaches (LR 139): its guns, and the wood it is filled from, within this of a depot.
pub const BASE_REACH: f32 = 16.0;

/// A kill this near a live pillbox of the killer's team defends it
/// (LR 84): twice a pillbox's reach.
pub const DEFEND_R: f32 = 2.0 * PILLBOX_RANGE;

/// A ledger line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub seat: PlayerId,
    pub map: String,
    pub match_seed: u64,
    pub seconds: u32,
    pub genome: Genome,
    pub outcome: Outcome,
    pub score: f32,
}

/// The score's weights (LR 8): what a match is judged on.
#[derive(Clone, Copy, Debug)]
pub struct ScoreWeights {
    pub win: f32,
    pub kill: f32,
    pub death: f32,
    pub held: f32,
    pub build: f32,
    pub road: f32,
    /// The rewards (LR 84), each a count's worth, about a third of a
    /// match's score in all (Paul's choice): a direct hit on a hostile
    /// tank (three or so kill it, a kill is 1); a whole
    /// pillbox's health of damage to hostile ones; a neutral pillbox
    /// taken; a hostile one taken; a kill defending a pillbox; and every
    /// neutral pillbox held at once, once a match.
    pub direct_hit: f32,
    pub pillbox_damage: f32,
    pub neutral_taken: f32,
    /// Going in, laying and getting out (Paul, 30 October): a visit to an enemy base, a mine
    /// laid over the line and brought home from, a hostile tank caught by a mine.
    pub base_entry: f32,
    pub raid: f32,
    pub mine_hit: f32,
    /// A whole trip (Paul, 30 October: "leaving base with full ammo, and returning to base with
    /// low ammo ... rotating between bases"), and castles held, as `held` is, by the match's
    /// length.
    pub full_sortie: f32,
    pub low_return: f32,
    pub rotation: f32,
    pub castle: f32,
    /// Going forward (Paul, 30 October: "reward massivly the forward advancmaent and building
    /// and dragging"): a kill is 1 and a win 10, so a good push outweighs both.
    pub advance: f32,
    pub tow: f32,
    pub forward_build: f32,
    pub advance_stage: f32,
    pub enemy_taken: f32,
    pub defend: f32,
    pub all_neutral: f32,
    /// Building and the base counted (LR 139; Paul, 4 November: "Count Building the score"): a repair, a
    /// load of wood felled near a base, the guns' average life and the longest one's (a whole match of
    /// each), a turret's kill, its rate (at a kill a pillbox every ten minutes), and the base's guns
    /// ready a whole match. A thing built went from 0.1 to 0.5, half a kill: the search had bought its
    /// points by building less (every candidate of 4 November held by the trade guard).
    pub repair: f32,
    pub wood_near: f32,
    pub pillbox_life: f32,
    pub turret_longest: f32,
    pub turret_kill: f32,
    pub turret_rate: f32,
    pub guns_ready: f32,
}

impl Default for ScoreWeights {
    fn default() -> ScoreWeights {
        ScoreWeights {
            win: 10.0,
            kill: 1.0,
            death: 1.0,
            held: 2.0,
            build: 0.5,
            road: 0.05,
            direct_hit: 1.5,
            pillbox_damage: 1.5,
            neutral_taken: 3.0,
            base_entry: 0.5,
            raid: 1.5,
            mine_hit: 1.0,
            full_sortie: 0.5,
            low_return: 0.5,
            rotation: 0.75,
            castle: 3.0,
            advance: 0.25,
            tow: 1.0,
            forward_build: 0.5,
            advance_stage: 3.0,
            enemy_taken: 6.0,
            defend: 1.5,
            all_neutral: 15.0,
            repair: 0.25,
            wood_near: 0.2,
            pillbox_life: 3.0,
            turret_longest: 2.0,
            turret_kill: 1.0,
            turret_rate: 2.0,
            guns_ready: 3.0,
        }
    }
}

impl ScoreWeights {
    /// The score between elimination and holding ground (`long_game`,
    /// roadmap 12h): 0 weighs the win and kills half as much again and
    /// the holdings not at all; 1 the win and kills half as much and
    /// the holdings twice; 0.5 is the default above.
    pub fn from_long_game(lg: f32) -> ScoreWeights {
        let lg = lg.clamp(0.0, 1.0);
        let short = 1.5 - lg;
        ScoreWeights { win: 10.0 * short, kill: short, death: short, held: 4.0 * lg, ..ScoreWeights::default() }
    }

    /// The score before the rewards (LR 8 to 83): `CENSUS_REWARDS=0`, a thing built back at its 0.1.
    pub fn without_rewards(self) -> ScoreWeights {
        ScoreWeights { build: 0.1, repair: 0.0, wood_near: 0.0, pillbox_life: 0.0, turret_longest: 0.0, turret_kill: 0.0, turret_rate: 0.0, guns_ready: 0.0, advance: 0.0, tow: 0.0, forward_build: 0.0, advance_stage: 0.0, full_sortie: 0.0, low_return: 0.0, rotation: 0.0, castle: 0.0, base_entry: 0.0, raid: 0.0, mine_hit: 0.0, direct_hit: 0.0, pillbox_damage: 0.0, neutral_taken: 0.0, enemy_taken: 0.0, defend: 0.0, all_neutral: 0.0, ..self }
    }
}

/// One term of a seat's score: its name, the count it is paid on, its weight, and what it adds (17 December 2026: one
/// list of the terms, so the census's score, its reward log and the window's reward feed are one sum, not three).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    pub name: &'static str,
    pub count: f32,
    pub weight: f32,
    pub value: f32,
}

impl Term {
    fn of(name: &'static str, weight: f32, count: f32) -> Term {
        Term { name, count, weight, value: weight * count }
    }
}

/// How many reward terms there are, and how many base terms (`score_terms`).
pub const REWARD_TERMS: usize = 23;
pub const BASE_TERMS: usize = 7;

/// The rewards (LR 84), term by term, in the order they are summed: the order is the sum's, so `rewards` is the
/// same f32 it was when it was one line.
pub fn reward_terms(o: &Outcome, k: &ScoreWeights) -> [Term; REWARD_TERMS] {
    [
        Term::of("advance", k.advance, o.advanced as f32),
        Term::of("tow", k.tow, o.towed as f32),
        Term::of("forward build", k.forward_build, o.forward_built as f32),
        Term::of("advance stage", k.advance_stage, o.advance_stages as f32),
        Term::of("full sortie", k.full_sortie, o.full_sorties as f32),
        Term::of("low return", k.low_return, o.low_returns as f32),
        Term::of("rotation", k.rotation, o.rotations as f32),
        Term::of("base entry", k.base_entry, o.base_entries as f32),
        Term::of("raid", k.raid, o.raids as f32),
        Term::of("mine hit", k.mine_hit, o.mine_hits as f32),
        Term::of("direct hit", k.direct_hit, o.direct_hits as f32),
        Term::of("pillbox damage", k.pillbox_damage, o.pillbox_damage),
        Term::of("neutral taken", k.neutral_taken, o.neutral_taken as f32),
        Term::of("enemy taken", k.enemy_taken, o.enemy_taken as f32),
        Term::of("defend", k.defend, o.defends as f32),
        Term { name: "all neutral", count: o.all_neutral as u8 as f32, weight: k.all_neutral, value: if o.all_neutral { k.all_neutral } else { 0.0 } },
        Term::of("repair", k.repair, o.repairs as f32),
        Term::of("wood near", k.wood_near, o.wood_near as f32),
        Term::of("pillbox life", k.pillbox_life, o.pillbox_life),
        Term::of("turret longest", k.turret_longest, o.turret_longest),
        Term::of("turret kill", k.turret_kill, o.turret_kills as f32),
        Term::of("turret rate", k.turret_rate, o.turret_rate),
        Term::of("guns ready", k.guns_ready, o.guns_ready),
    ]
}

/// The score before the rewards, term by term in the order summed: the win, kills, deaths (a negative weight), ground
/// held and castles held over the match's `seconds`, works built and road laid.
pub fn score_terms(o: &Outcome, seconds: u32, k: &ScoreWeights) -> [Term; BASE_TERMS] {
    let t = seconds.max(1) as f32;
    [
        Term { name: "win", count: o.won as u8 as f32, weight: k.win, value: if o.won { k.win } else { 0.0 } },
        Term::of("kill", k.kill, o.kills as f32),
        Term::of("death", -k.death, o.deaths as f32),
        Term { name: "held", count: o.held_s as f32 / t, weight: k.held, value: k.held * o.held_s as f32 / t },
        Term::of("build", k.build, o.built as f32),
        Term::of("road", k.road, (o.road_tiles + o.bridge_tiles) as f32),
        Term { name: "castle", count: o.castle_s as f32 / t, weight: k.castle, value: k.castle * o.castle_s as f32 / t },
    ]
}

/// The rewards' part of a seat's score (LR 84).
pub fn rewards(o: &Outcome, k: &ScoreWeights) -> f32 {
    reward_terms(o, k).iter().fold(0.0, |a, t| a + t.value)
}

/// A seat's match score: the win, kills less deaths, ground held over
/// the match's length, works built and road laid, and the rewards, each
/// at its weight.
pub fn score(o: &Outcome, seconds: u32, k: &ScoreWeights) -> f32 {
    score_terms(o, seconds, k).iter().fold(0.0, |a, t| a + t.value) + rewards(o, k)
}

/// The census's weights, as `brain_census` reads them: the long game's blend (`CENSUS_LONG_GAME`, else the
/// weight's default), the rewards off with `CENSUS_REWARDS=0`. The window's reward feed scores with these too.
pub fn census_weights() -> ScoreWeights {
    let k = ScoreWeights::from_long_game(std::env::var("CENSUS_LONG_GAME").ok().and_then(|v| v.parse().ok()).unwrap_or(crate::weights::W::LongGame.default_value()));
    if std::env::var("CENSUS_REWARDS").map(|v| v == "0").unwrap_or(false) {
        k.without_rewards()
    } else {
        k
    }
}

/// The counts, as the match runs.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub seats: Vec<Outcome>,
    /// The pillboxes neutral at the start, and how many of them each
    /// team has taken (LR 84; a pillbox set down after a lift is another
    /// id, so they are counted as taken, not by id).
    neutral: usize,
    neutral_by_team: std::collections::HashMap<TeamId, usize>,
    /// Shells in flight and whose (LR 84).
    shells: std::collections::HashMap<EntityId, PlayerId>,
    /// By seat: inside an enemy base at the last look, and mines laid over the line on this trip.
    inside: Vec<bool>,
    laid_out: Vec<u32>,
    /// By seat: the depot it stands at, the last it stood at, and shells fired since it left.
    at_base: Vec<Option<EntityId>>,
    last_base: Vec<Option<EntityId>>,
    fired: Vec<u32>,
    /// (seat, base): the nearest it has yet stood.
    closest: std::collections::HashMap<(usize, EntityId), f32>,
    /// By seat: when its last capture's advance ends, and the stages done, a bit each.
    advance_until: Vec<Tick>,
    advance_done: Vec<u8>,
    /// The guns, by team (LR 139): each pillbox's seconds alive in the team's hands, the team's
    /// pillbox-seconds, its pillboxes' kills, and the sum of each second's share of base guns ready.
    pb_life: std::collections::HashMap<(TeamId, EntityId), u32>,
    pb_secs: std::collections::HashMap<TeamId, u32>,
    turret_kills: std::collections::HashMap<TeamId, u32>,
    ready_sum: std::collections::HashMap<TeamId, f32>,
    /// The teams that hold a fortress, as of the last second's look, and every completion and loss (`fortress_at`).
    fort: std::collections::BTreeSet<TeamId>,
    pub fort_events: Vec<FortEvent>,
}

/// A fortress completed or lost by a team, at a depot, at a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FortEvent {
    pub tick: Tick,
    pub team: TeamId,
    pub depot: V2,
    pub complete: bool,
}

/// THE FORTRESS (Paul, 17 December 2026: "a major reward for a complete fortress: a depot with walls and roads and
/// 4 pillboxes in a shape"). The shape is the rules' castle (fortify.rs `Plan::castle_capped`: towers 4 tiles out
/// either side of the gate, a rear and a flank pillbox 3 out, a curtain wall 5 out over 140 degrees, a road out
/// through the gate), with a tolerance. A depot of a team is a fortress when:
/// - `FORT_GUNS` (4) live pillboxes of the team stand within `FORT_GUN_R` (7 tiles) of it, all round it: no gap
///   between their bearings from the depot is more than `FORT_GAP` (180 degrees), so the depot is inside them (the
///   castle's widest gap is 148);
/// - `FORT_WALLS` (8) wall or concrete tiles stand between `FORT_WALL_IN` and `FORT_WALL_OUT` (3.5 and 6.5 tiles) of
///   it (the castle's curtain is about 11);
/// - `FORT_ROADS` (3) road or bridge tiles lie within `FORT_ROAD_R` (8 tiles) of it (the castle's road is 5).
pub const FORT_GUNS: usize = 4;
pub const FORT_GUN_R: f32 = 7.0;
pub const FORT_GAP: f32 = std::f32::consts::PI;
pub const FORT_WALLS: usize = 8;
pub const FORT_WALL_IN: f32 = 3.5;
pub const FORT_WALL_OUT: f32 = 6.5;
pub const FORT_ROADS: usize = 3;
pub const FORT_ROAD_R: f32 = 8.0;

/// Whether the depot at `at` is a fortress of `team` (above).
pub fn fortress_at(w: &World, at: V2, team: TeamId) -> bool {
    let mut bearings: Vec<f32> = w.pillboxes.iter().filter(|p| p.alive() && p.owner.and_then(|o| w.team_of(o)) == Some(team) && p.pos.dist(at) <= FORT_GUN_R).map(|p| (p.pos - at).heading()).collect();
    if bearings.len() < FORT_GUNS {
        return false;
    }
    bearings.sort_by(|a, b| a.total_cmp(b));
    let widest = bearings.windows(2).map(|p| p[1] - p[0]).chain(std::iter::once(bearings[0] + std::f32::consts::TAU - bearings[bearings.len() - 1])).fold(0.0f32, f32::max);
    if widest > FORT_GAP {
        return false;
    }
    let (cx, cy) = at.tile();
    let r = FORT_ROAD_R.ceil() as i32;
    let (mut walls, mut roads) = (0usize, 0usize);
    for ty in cy - r..=cy + r {
        for tx in cx - r..=cx + r {
            if !w.map.in_tile(tx, ty) {
                continue;
            }
            let d = V2::new(tx as f32 + 0.5, ty as f32 + 0.5).dist(at);
            let t = w.map.at_tile(tx as usize, ty as usize);
            if t.is_wall() && (FORT_WALL_IN..=FORT_WALL_OUT).contains(&d) {
                walls += 1;
            }
            if matches!(t, Terrain::Road | Terrain::Bridge) && d <= FORT_ROAD_R {
                roads += 1;
            }
        }
    }
    walls >= FORT_WALLS && roads >= FORT_ROADS
}

/// THE TRICKLE FOLLOWS THE ROAD (Paul, 17 December 2026: "The reward trickle is proportional to the road"). What a
/// kept fortress is worth a second: 1, and 1 more for each other site of the team -- a depot, a structure, or a
/// pillbox outside the fortress's guns -- within `LINK_NEAR` (2 tiles) of the road network that reaches the fortress
/// (the road and bridge tiles joined side to side to any within `FORT_ROAD_R` of its depot), at most `LINK_MOST` (8)
/// more. Road that links the fortress to the team's holdings pays; a blob of paving joins nothing and pays nothing,
/// and a longer road pays only when it reaches somewhere. The walk stops at `LINK_WALK` tiles.
pub const LINK_NEAR: f32 = 2.0;
pub const LINK_MOST: u32 = 8;
const LINK_WALK: usize = 6000;

pub fn fortress_link(w: &World, at: V2, team: TeamId) -> u32 {
    let road = |x: i32, y: i32| w.map.in_tile(x, y) && matches!(w.map.at_tile(x as usize, y as usize), Terrain::Road | Terrain::Bridge);
    let (cx, cy) = at.tile();
    let r = FORT_ROAD_R.ceil() as i32;
    let mut seen: std::collections::HashSet<(i32, i32)> = Default::default();
    let mut todo: Vec<(i32, i32)> = Vec::new();
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            if road(x, y) && V2::new(x as f32 + 0.5, y as f32 + 0.5).dist(at) <= FORT_ROAD_R && seen.insert((x, y)) {
                todo.push((x, y));
            }
        }
    }
    while let Some((x, y)) = todo.pop() {
        if seen.len() >= LINK_WALK {
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if road(n.0, n.1) && seen.insert(n) {
                todo.push(n);
            }
        }
    }
    let ours = |o: Option<PlayerId>| o.and_then(|p| w.team_of(p)) == Some(team);
    let sites = w
        .depots
        .iter()
        .filter(|d| ours(d.owner) && d.pos.dist(at) > 1.0)
        .map(|d| d.pos)
        .chain(w.structures.iter().filter(|s| ours(s.owner)).map(|s| s.pos))
        .chain(w.pillboxes.iter().filter(|p| p.alive() && ours(p.owner) && p.pos.dist(at) > FORT_GUN_R).map(|p| p.pos));
    let near_road = |p: V2| {
        let (px, py) = p.tile();
        let k = LINK_NEAR.ceil() as i32;
        (py - k..=py + k).any(|y| (px - k..=px + k).any(|x| seen.contains(&(x, y)) && V2::new(x as f32 + 0.5, y as f32 + 0.5).dist(p) <= LINK_NEAR + 0.75))
    };
    1 + (sites.filter(|p| near_road(*p)).count() as u32).min(LINK_MOST)
}

/// The fortress's two proposed rewards, outside the score: a completion, and each second one is kept at its road's
/// worth (`fortress_link`).
#[derive(Clone, Copy, Debug)]
pub struct FortressWeights {
    pub complete: f32,
    pub keep: f32,
}

/// Suggested (docs/reward-ledger.md): half a win for a completion, and 0.005 a second for each unit of the road's
/// worth (a fortress alone 3 over ten minutes; linked to three sites, 12).
pub const FORTRESS_WEIGHTS: FortressWeights = FortressWeights { complete: 5.0, keep: 0.005 };

pub fn fortress_terms(o: &Outcome, k: &FortressWeights) -> [Term; 2] {
    [Term::of("fortress complete", k.complete, o.fortresses as f32), Term::of("fortress kept", k.keep, o.fortress_link_s as f32)]
}

const FORWARD_BUILD: f32 = 20.0;
const ADVANCE_FOR: Tick = 90 * TICK_HZ as Tick;

/// A share of full at or over this leaves full; at or under `LOW_SHARE` comes back low.
const FULL_SHARE: f32 = 0.9;
const LOW_SHARE: f32 = 0.25;
/// A base with fewer shells than this is not a reason to have driven to it.
const STOCKED: u8 = 5;

/// Groups of a team's guns, as the sim's crowding has them: how many castles it stands, a castle
/// being a gun among walls, however many guns; and what it holds, a group counting at most
/// `TURRETS_FREE`, so a ring of eight earns no more than a pair.
fn castles_and_guns(w: &World, ours: impl Fn(Option<PlayerId>) -> bool) -> (u32, u32) {
    let mut groups: Vec<V2> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    for p in w.pillboxes.iter().filter(|p| p.alive() && ours(p.owner)) {
        match groups.iter().position(|g| g.dist(p.pos) <= TURRET_CROWD_R) {
            Some(i) => counts[i] += 1,
            None => {
                groups.push(p.pos);
                counts.push(1);
            }
        }
    }
    let castles = groups.iter().filter(|g| w.in_castle(**g)).count() as u32;
    (castles, counts.iter().map(|c| (*c).min(TURRETS_FREE) as u32).sum())
}

/// How far `p` stands on `seat`'s side of the battle line, as `front::side`, from the world.
fn world_side(w: &World, seat: PlayerId, p: V2) -> Option<f32> {
    let ground = || w.depots.iter().filter_map(|d| d.owner.map(|o| (o, d.pos))).chain(w.pillboxes.iter().filter(|b| b.alive()).filter_map(|b| b.owner.map(|o| (o, b.pos))));
    let near = |ours: bool| ground().filter(|(o, _)| w.allied(*o, seat) == ours).map(|(_, g)| g.dist(p)).min_by(f32::total_cmp);
    Some(near(false)? - near(true)?)
}

impl Tally {
    /// An empty count for each seat of the world, with its team.
    pub fn new(w: &World) -> Tally {
        Tally {
            seats: w.players.iter().map(|p| Outcome { team: w.team_of(p.id), ..Outcome::default() }).collect(),
            neutral: w.pillboxes.iter().filter(|p| p.owner.is_none()).count(),
            neutral_by_team: Default::default(),
            shells: Default::default(),
            inside: vec![false; w.players.len()],
            laid_out: vec![0; w.players.len()],
            at_base: vec![None; w.players.len()],
            last_base: vec![None; w.players.len()],
            fired: vec![1; w.players.len()],
            closest: Default::default(),
            advance_until: vec![0; w.players.len()],
            advance_done: vec![0; w.players.len()],
            pb_life: Default::default(),
            pb_secs: Default::default(),
            turret_kills: Default::default(),
            ready_sum: Default::default(),
            fort: Default::default(),
            fort_events: Vec::new(),
        }
    }

    /// After each `step`: the tick's events; once a second, the holdings.
    pub fn hear(&mut self, w: &World) {
        let n = self.seats.len();
        let seat = |p: PlayerId| -> Option<usize> { ((p as usize) < n).then_some(p as usize) };
        // Two players hostile: both on teams, not the same one.
        let hostile = |a: PlayerId, b: PlayerId| matches!((w.team_of(a), w.team_of(b)), (Some(x), Some(y)) if x != y);
        for e in &w.events {
            match e {
                Event::CrateTaken { owner, .. } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].crates_taken += 1;
                    }
                }
                Event::PillboxRepaired { by, .. } | Event::StructureRepaired { by, .. } => {
                    if let Some(i) = seat(*by) {
                        self.seats[i].repairs += 1;
                    }
                }
                Event::Harvested { owner, at, material } if *material > 0 => {
                    let near = w.depots.iter().any(|d| d.owner.is_some_and(|o| w.allied(o, *owner)) && d.pos.dist(*at) <= BASE_REACH);
                    if let (true, Some(i)) = (near, seat(*owner)) {
                        self.seats[i].wood_near += 1;
                    }
                }
                Event::MineLaid { owner, at, .. } => {
                    if let Some(i) = seat(*owner).filter(|_| world_side(w, *owner, *at).is_some_and(|s| s < 0.0)) {
                        self.laid_out[i] += 1;
                    }
                }
                Event::MineExploded { owner, hits, .. } => {
                    if let Some(i) = seat(*owner) {
                        let n = hits.iter().filter(|h| w.tank(**h).is_some_and(|t| hostile(t.owner, *owner))).count();
                        self.seats[i].mine_hits += n as u32;
                    }
                }
                // Game 11: the world names the pillbox whose shot finished a tank (before, a pillbox's
                // shot and its owner's kill in one tick were read as the turret's). The owner's seat
                // counts it among its kills as well.
                Event::PillboxKill { owner: Some(k), .. } => {
                    if let Some(t) = w.team_of(*k) {
                        *self.turret_kills.entry(t).or_insert(0) += 1;
                    }
                }
                Event::TankDestroyed { tank, owner, by } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].deaths += 1;
                        self.laid_out[i] = 0;
                        self.inside[i] = false;
                    }
                    if let Some(i) = by.and_then(seat) {
                        if Some(i as PlayerId) != Some(*owner) {
                            self.seats[i].kills += 1;
                            let killer = i as PlayerId;
                            let at = w.tank(*tank).map(|t| t.pos);
                            let defended = at.is_some_and(|at| w.pillboxes.iter().any(|p| p.alive() && p.owner.is_some_and(|o| !hostile(o, killer) && w.team_of(o).is_some()) && p.pos.dist(at) <= DEFEND_R));
                            if defended && hostile(*owner, killer) {
                                self.seats[i].defends += 1;
                            }
                        }
                    }
                }
                Event::ShellLaunched { shell, owner, .. } => {
                    self.shells.insert(*shell, *owner);
                    if let Some(i) = seat(*owner) {
                        self.fired[i] += 1;
                    }
                }
                Event::ShellImpact { shell, kind, hits, .. } => {
                    if let Some(owner) = self.shells.remove(shell) {
                        if *kind == ShellKind::Direct {
                            if let Some(i) = seat(owner) {
                                let n = hits.iter().filter(|h| w.tank(**h).is_some_and(|t| hostile(t.owner, owner))).count();
                                self.seats[i].direct_hits += n as u32;
                            }
                        }
                    }
                }
                Event::PillboxDamaged { pillbox, by: Some(by), damage, .. } => {
                    let theirs = w.pillbox(*pillbox).and_then(|p| p.owner).is_some_and(|o| hostile(o, *by));
                    if let (true, Some(i)) = (theirs, seat(*by)) {
                        self.seats[i].pillbox_damage += damage / PILLBOX_HEALTH;
                    }
                }
                Event::PillboxCaptured { by, from, .. } => {
                    if let Some(i) = seat(*by) {
                        match from {
                            None => {
                                self.seats[i].neutral_taken += 1;
                                if let Some(t) = w.team_of(*by) {
                                    let n = self.neutral_by_team.entry(t).or_insert(0);
                                    *n += 1;
                                    if *n >= self.neutral && self.neutral > 0 {
                                        self.seats.iter_mut().filter(|o| o.team == Some(t)).for_each(|o| o.all_neutral = true);
                                    }
                                }
                            }
                            Some(f) if hostile(*f, *by) => self.seats[i].enemy_taken += 1,
                            _ => {}
                        }
                    }
                }
                Event::Revived { by, .. } => {
                    if let Some(i) = seat(*by) {
                        self.seats[i].revives += 1;
                    }
                }
                Event::Built { owner, what, at } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].built += 1;
                        if *what == BuildKind::Road {
                            if w.map.at(*at) == Terrain::Bridge {
                                self.seats[i].bridge_tiles += 1;
                            } else {
                                self.seats[i].road_tiles += 1;
                            }
                        }
                    }
                }
                Event::PillboxBuilt { by, .. } | Event::StructureBuilt { by, .. } => {
                    if let Some(i) = seat(*by) {
                        self.seats[i].built += 1;
                    }
                }
                Event::Mined { owner, ore, .. } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].ore += *ore as u32;
                    }
                }
                Event::Smelted { owner, .. } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].smelted += 1;
                    }
                }
                Event::OreUnloaded { owner, ore, .. } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].ore_in += *ore as u32;
                    }
                }
                Event::Pumped { owner, oil, .. } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].oil += *oil as u32;
                    }
                }
                Event::WorkerLost { owner, .. } => {
                    if let Some(i) = seat(*owner) {
                        self.seats[i].workers_lost += 1;
                    }
                }
                Event::WorkerTaken { by, .. } => {
                    if let Some(i) = seat(*by) {
                        self.seats[i].workers_taken += 1;
                    }
                }
                _ => {}
            }
        }
        // The advance's stages, and what is built near the line.
        let (until, done) = (&mut self.advance_until, &mut self.advance_done);
        let seats = &mut self.seats;
        let mut stage = |p: PlayerId, bit: u8, seats: &mut Vec<Outcome>| {
            let i = p as usize;
            if i < n && w.tick <= until[i] && done[i] & (1 << bit) == 0 {
                done[i] |= 1 << bit;
                seats[i].advance_stages += 1;
            }
        };
        for e in &w.events {
            match e {
                Event::Pinged { player, .. } => stage(*player, 0, seats),
                Event::Chained { owner, on: true, .. } => stage(*owner, 1, seats),
                Event::Harvested { owner, .. } => stage(*owner, 2, seats),
                _ => {}
            }
            let built = match e {
                Event::Built { owner, what, at } => {
                    if *what == BuildKind::Road {
                        stage(*owner, 3, seats);
                    }
                    Some((*owner, *at))
                }
                Event::PillboxBuilt { by, at, .. } => Some((*by, *at)),
                _ => None,
            };
            if let Some((p, at)) = built.filter(|(p, _)| (*p as usize) < n) {
                if world_side(w, p, at).is_some_and(|s| s <= FORWARD_BUILD) {
                    seats[p as usize].forward_built += 1;
                }
            }
        }
        for e in &w.events {
            if let Event::DepotCaptured { by, .. } | Event::PillboxCaptured { by, .. } = e {
                if (*by as usize) < n {
                    until[*by as usize] = w.tick + ADVANCE_FOR;
                    done[*by as usize] = 0;
                }
            }
        }
        if w.tick % TICK_HZ as Tick == 0 {
            // The fortresses: each team's, completed, kept or lost this second.
            let teams: std::collections::BTreeSet<TeamId> = self.seats.iter().filter_map(|o| o.team).collect();
            for t in teams {
                let at = w.depots.iter().filter(|d| d.owner.and_then(|o| w.team_of(o)) == Some(t)).map(|d| d.pos).find(|p| fortress_at(w, *p, t));
                let was = self.fort.contains(&t);
                let second = (w.tick / TICK_HZ as Tick) as u32;
                let link = at.map(|p| fortress_link(w, p, t)).unwrap_or(0);
                for o in self.seats.iter_mut().filter(|o| o.team == Some(t)) {
                    if at.is_some() {
                        o.fortress_s += 1;
                        o.fortress_link_s += link;
                        if !was {
                            o.fortresses += 1;
                            if o.fortress_first_s == 0 {
                                o.fortress_first_s = second.max(1);
                            }
                        }
                    }
                }
                match (at, was) {
                    (Some(p), false) => {
                        self.fort.insert(t);
                        self.fort_events.push(FortEvent { tick: w.tick, team: t, depot: p, complete: true });
                    }
                    (None, true) => {
                        self.fort.remove(&t);
                        let p = self.fort_events.iter().rev().find(|e| e.team == t).map(|e| e.depot).unwrap_or_default();
                        self.fort_events.push(FortEvent { tick: w.tick, team: t, depot: p, complete: false });
                    }
                    _ => {}
                }
            }
            for o in self.seats.iter_mut() {
                let Some(t) = o.team else { continue };
                let ours = |x: Option<PlayerId>| x.and_then(|p| w.team_of(p)) == Some(t);
                let (castles, guns) = castles_and_guns(w, ours);
                o.castle_s += castles;
                o.held_s += guns + w.depots.iter().filter(|d| ours(d.owner)).count() as u32;
            }
            // The guns (LR 139): each pillbox alive in a team's hands a second more; and the base's
            // guns ready this second, those within BASE_REACH of a depot of the team, alive and stocked.
            for p in &w.pillboxes {
                let Some(t) = p.owner.and_then(|o| w.team_of(o)) else { continue };
                if p.alive() {
                    *self.pb_life.entry((t, p.id)).or_insert(0) += 1;
                    *self.pb_secs.entry(t).or_insert(0) += 1;
                }
            }
            let teams: std::collections::BTreeSet<TeamId> = self.seats.iter().filter_map(|o| o.team).collect();
            for t in teams {
                let base: Vec<&Pillbox> = w
                    .pillboxes
                    .iter()
                    .filter(|p| p.owner.and_then(|o| w.team_of(o)) == Some(t))
                    .filter(|p| w.depots.iter().any(|d| d.owner.and_then(|o| w.team_of(o)) == Some(t) && d.pos.dist(p.pos) <= BASE_REACH))
                    .collect();
                if !base.is_empty() {
                    let ready = base.iter().filter(|p| p.alive() && p.shells > 0).count();
                    *self.ready_sum.entry(t).or_insert(0.0) += ready as f32 / base.len() as f32;
                }
            }
            // Game 7: each seat's supply as it stands, so the end's is the last.
            for (i, o) in self.seats.iter_mut().enumerate() {
                o.supply = w.players.get(i).map(|p| p.supply).unwrap_or(o.supply);
            }
            // The line, once a second: going in counts once a visit, and a raid when its tank
            // is back on its own side alive.
            for pl in &w.players {
                let i = pl.id as usize;
                if i >= self.seats.len() {
                    continue;
                }
                let Some(t) = w.tanks.iter().find(|t| t.owner == pl.id && t.alive) else { continue };
                // A trip: left full after firing, back low, and to another base with something in it.
                let share = t.shells as f32 / TANK_SHELLS as f32;
                let here = w.depots.iter().find(|d| d.owner.is_some_and(|o| w.allied(o, pl.id)) && d.pos.dist(t.pos) <= DEPOT_RADIUS + 1.0);
                match (self.at_base[i], here) {
                    (None, Some(d)) => {
                        if share <= LOW_SHARE {
                            self.seats[i].low_returns += 1;
                        }
                        if self.last_base[i].is_some_and(|l| l != d.id) && d.stock.kinds[STOCK_SHELL] >= STOCKED {
                            self.seats[i].rotations += 1;
                        }
                        self.at_base[i] = Some(d.id);
                        self.last_base[i] = Some(d.id);
                    }
                    (Some(_), None) => {
                        if share >= FULL_SHARE && self.fired[i] > 0 {
                            self.seats[i].full_sorties += 1;
                            self.fired[i] = 0;
                        }
                        self.at_base[i] = None;
                    }
                    _ => {}
                }
                // A tile gained, on its best for the nearest base not its side's.
                let goal = w.depots.iter().filter(|d| !d.owner.is_some_and(|o| w.allied(o, pl.id))).min_by(|a, b| a.pos.dist(t.pos).total_cmp(&b.pos.dist(t.pos)));
                if let Some(d) = goal {
                    let now = d.pos.dist(t.pos);
                    let best = self.closest.entry((i, d.id)).or_insert(now);
                    let gained = (*best - now).floor();
                    if gained >= 1.0 {
                        *best -= gained;
                        self.seats[i].advanced += gained as u32;
                        if t.towing.is_some() {
                            self.seats[i].towed += gained as u32;
                        }
                    }
                }
                let inside = w.depots.iter().any(|d| d.owner.is_some_and(|o| !w.allied(o, pl.id)) && d.pos.dist(t.pos) <= crate::front::ENEMY_BASE_R);
                if inside && !self.inside[i] {
                    self.seats[i].base_entries += 1;
                }
                self.inside[i] = inside;
                if self.laid_out[i] > 0 && world_side(w, pl.id, t.pos).is_some_and(|s| s > 0.0) {
                    self.seats[i].raids += 1;
                    self.laid_out[i] = 0;
                }
            }
        }
    }

    /// The match is over (or out of time): a line per seat with a genome.
    pub fn records(&mut self, w: &World, map: &str, genomes: &[(PlayerId, Genome)], k: &ScoreWeights) -> Vec<Record> {
        let seconds = self.finish(w);
        genomes
            .iter()
            .filter_map(|(p, g)| {
                let o = self.seats.get(*p as usize)?.clone();
                let score = score(&o, seconds, k);
                Some(Record { seat: *p, map: map.to_string(), match_seed: w.scenario.seed, seconds, genome: g.clone(), outcome: o, score })
            })
            .collect()
    }

    /// The counts made whole at the world's tick, as the match's end makes them (the win, the guns' lives and rates);
    /// the match's seconds. `records` calls it at the end; the reward log and the window's feed call it on a copy as
    /// the match goes, so what they show is what the census would score if the match ended then.
    pub fn finish(&mut self, w: &World) -> u32 {
        let seconds = (w.tick / TICK_HZ as Tick) as u32;
        let secs = seconds.max(1) as f32;
        for o in self.seats.iter_mut() {
            o.won = w.winning_team.is_some() && o.team == w.winning_team;
            let Some(t) = o.team else { continue };
            // Sorted before they are summed (17 December): pb_life is a HashMap, whose order changes from run to
            // run, and an f32 sum in a changing order printed 0.18 in two runs of one seed and 0.19 in the third.
            let mut lives: Vec<f32> = self.pb_life.iter().filter(|((tt, _), _)| *tt == t).map(|(_, s)| *s as f32 / secs).collect();
            lives.sort_by(|a, b| a.total_cmp(b));
            o.pillbox_life = if lives.is_empty() { 0.0 } else { lives.iter().sum::<f32>() / lives.len() as f32 };
            o.turret_longest = lives.iter().copied().fold(0.0, f32::max);
            o.turret_kills = self.turret_kills.get(&t).copied().unwrap_or(0);
            // Kills a pillbox per ten minutes, over at least ten pillbox-minutes: one pillbox that
            // stood a minute and killed once is not ten times the castle that stood the match.
            let pb_min = self.pb_secs.get(&t).copied().unwrap_or(0) as f32 / 60.0;
            o.turret_rate = o.turret_kills as f32 * 10.0 / pb_min.max(10.0);
            o.guns_ready = self.ready_sum.get(&t).copied().unwrap_or(0.0) / secs;
        }
        seconds
    }

    /// Every seat's terms now (`finish` on a copy): the base terms then the rewards, in `score`'s order.
    pub fn terms_now(&self, w: &World, k: &ScoreWeights) -> Vec<Vec<Term>> {
        let mut c = self.clone();
        let seconds = c.finish(w);
        c.seats.iter().map(|o| score_terms(o, seconds, k).iter().chain(reward_terms(o, k).iter()).copied().collect()).collect()
    }
}

/// Append records to `dir/ledger.jsonl`.
pub fn write(dir: &std::path::Path, records: &[Record]) -> std::io::Result<()> {
    use std::io::Write;
    std::fs::create_dir_all(dir)?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("ledger.jsonl"))?;
    for r in records {
        writeln!(f, "{}", serde_json::to_string(r).map_err(std::io::Error::other)?)?;
    }
    Ok(())
}

/// Read a ledger; bad lines are skipped.
pub fn read(path: &std::path::Path) -> Vec<Record> {
    std::fs::read_to_string(path).map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default()
}

/// The mean of a sample and its standard error (the sample's standard
/// deviation over the root of its size); the error is 0 for fewer than
/// two. The census's differences a seed are the sample (LR 24).
pub fn mean_se(x: &[f32]) -> (f32, f32) {
    let n = x.len() as f32;
    if x.is_empty() {
        return (0.0, 0.0);
    }
    let mean = x.iter().sum::<f32>() / n;
    if x.len() < 2 {
        return (mean, 0.0);
    }
    let var = x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / (n - 1.0);
    (mean, (var / n).sqrt())
}

/// Elo ratings by genome over the ledger's matches: within a match, each
/// genome's best seat score against every other genome's, a win for the
/// higher. Sorted best first.
pub fn ratings(records: &[Record]) -> Vec<(String, f32, u32)> {
    use std::collections::BTreeMap;
    const K: f32 = 16.0;
    let mut r: BTreeMap<String, (f32, u32)> = BTreeMap::new();
    let mut matches: BTreeMap<(u64, String), Vec<&Record>> = BTreeMap::new();
    for x in records {
        matches.entry((x.match_seed, x.map.clone())).or_default().push(x);
    }
    for (_, rs) in matches {
        let mut best: BTreeMap<String, f32> = BTreeMap::new();
        for x in rs {
            let e = best.entry(x.genome.id.clone()).or_insert(f32::MIN);
            *e = e.max(x.score);
        }
        let ids: Vec<(String, f32)> = best.into_iter().collect();
        for i in 0..ids.len() {
            for j in i + 1..ids.len() {
                let (a, b) = (&ids[i], &ids[j]);
                let ra = r.get(&a.0).map(|v| v.0).unwrap_or(1500.0);
                let rb = r.get(&b.0).map(|v| v.0).unwrap_or(1500.0);
                let ea = 1.0 / (1.0 + 10f32.powf((rb - ra) / 400.0));
                let sa = if a.1 > b.1 {
                    1.0
                } else if a.1 < b.1 {
                    0.0
                } else {
                    0.5
                };
                let ea_ = r.entry(a.0.clone()).or_insert((1500.0, 0));
                ea_.0 += K * (sa - ea);
                ea_.1 += 1;
                let eb_ = r.entry(b.0.clone()).or_insert((1500.0, 0));
                eb_.0 += K * ((1.0 - sa) - (1.0 - ea));
                eb_.1 += 1;
            }
        }
    }
    let mut out: Vec<(String, f32, u32)> = r.into_iter().map(|(k, (v, n))| (k, v, n)).collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fortress is the rules' capped castle of four: built by hand from its own plan round a depot of seat 0 on
    /// the small proving ground, it holds; a pillbox fewer, the guns all on one side, or the wall gone, it does not.
    /// The tally says "complete" the second it first holds and "lost" when it stops, and counts the seconds.
    #[test]
    fn a_castle_of_four_is_a_fortress_and_a_fortress_is_counted() {
        let sc = Scenario { players: (0..2).map(|i| (format!("p{}", i), true)).collect(), map: MapSource::Text(include_str!("../../../maps/proving64.map").into()), ..Scenario::default() }.with_teams(2);
        let mut w = World::new(sc);
        let k = w.depots.iter().position(|d| d.owner.is_none()).unwrap();
        w.depots[k].owner = Some(0);
        let at = w.depots[k].pos;
        let plan = crate::fortify::Plan::castle_capped(at, V2::new(32.0, 32.0), 4, 0);
        let mut tally = Tally::new(&w);
        w.tick = TICK_HZ as Tick;
        tally.hear(&w);
        assert!(!fortress_at(&w, at, 0) && tally.fort_events.is_empty(), "a bare depot is no fortress");
        for i in &plan.items {
            match i.what {
                BuildKind::Pillbox => {
                    let id = 90_000 + w.pillboxes.len() as EntityId;
                    w.pillboxes.push(Pillbox { id, pos: i.at, owner: Some(0), health: PILLBOX_HEALTH, reload: 0, capture: 0, capturer: None, shells: PILLBOX_SHELLS, mods: Default::default(), veterancy: 0 });
                }
                BuildKind::Wall => {
                    w.map.set(i.at, Terrain::Wall);
                }
                BuildKind::Road => {
                    w.map.set(i.at, Terrain::Road);
                }
                _ => {}
            }
        }
        assert_eq!(w.pillboxes.iter().filter(|p| p.owner == Some(0)).count(), 4);
        assert!(fortress_at(&w, at, 0), "the castle of four is a fortress");
        assert!(!fortress_at(&w, at, 1), "and not the other team's");
        w.tick = 2 * TICK_HZ as Tick;
        tally.hear(&w);
        w.tick = 3 * TICK_HZ as Tick;
        tally.hear(&w);
        assert_eq!(tally.fort_events.len(), 1);
        assert!(tally.fort_events[0].complete && tally.fort_events[0].team == 0);
        assert_eq!((tally.seats[0].fortresses, tally.seats[0].fortress_s, tally.seats[0].fortress_first_s), (1, 2, 2));
        assert!(tally.seats[0].fortress_link_s >= 2, "the road links the depot to the fortress at least: {}", tally.seats[0].fortress_link_s);
        assert_eq!(tally.seats[1].fortresses, 0);
        // A pillbox fewer: lost.
        let gone = w.pillboxes.iter().rposition(|p| p.owner == Some(0)).unwrap();
        let kept = w.pillboxes.remove(gone);
        assert!(!fortress_at(&w, at, 0), "three guns are not four");
        w.tick = 4 * TICK_HZ as Tick;
        tally.hear(&w);
        assert!(!tally.fort_events[1].complete);
        w.pillboxes.push(kept);
        assert!(fortress_at(&w, at, 0));
        // All four on one side of the depot: not round it.
        let mut bent = w.clone();
        for p in bent.pillboxes.iter_mut().filter(|p| p.owner == Some(0)) {
            let d = p.pos - at;
            p.pos = at + V2::new(d.x.abs().max(1.0), d.y);
        }
        assert!(!fortress_at(&bent, at, 0), "the guns all east of the depot");
        // No wall.
        let mut bare = w.clone();
        for i in plan.items.iter().filter(|i| i.what == BuildKind::Wall) {
            bare.map.set(i.at, Terrain::Grass);
        }
        assert!(!fortress_at(&bare, at, 0), "no wall");
    }

    /// The terms sum to the very f32s the one-line score and rewards gave (17 December 2026): the formulas as they
    /// were, copied here, against `score` and `rewards` over many drawn outcomes and four sets of weights, bit for bit.
    #[test]
    fn the_terms_sum_to_the_score_as_it_was_bit_for_bit() {
        fn rewards_was(o: &Outcome, k: &ScoreWeights) -> f32 {
            k.advance * o.advanced as f32 + k.tow * o.towed as f32 + k.forward_build * o.forward_built as f32 + k.advance_stage * o.advance_stages as f32 + k.full_sortie * o.full_sorties as f32 + k.low_return * o.low_returns as f32 + k.rotation * o.rotations as f32 + k.base_entry * o.base_entries as f32 + k.raid * o.raids as f32 + k.mine_hit * o.mine_hits as f32 + k.direct_hit * o.direct_hits as f32 + k.pillbox_damage * o.pillbox_damage + k.neutral_taken * o.neutral_taken as f32 + k.enemy_taken * o.enemy_taken as f32 + k.defend * o.defends as f32 + if o.all_neutral { k.all_neutral } else { 0.0 }
                + k.repair * o.repairs as f32
                + k.wood_near * o.wood_near as f32
                + k.pillbox_life * o.pillbox_life
                + k.turret_longest * o.turret_longest
                + k.turret_kill * o.turret_kills as f32
                + k.turret_rate * o.turret_rate
                + k.guns_ready * o.guns_ready
        }
        fn score_was(o: &Outcome, seconds: u32, k: &ScoreWeights) -> f32 {
            let t = seconds.max(1) as f32;
            (if o.won { k.win } else { 0.0 }) + k.kill * o.kills as f32 - k.death * o.deaths as f32 + k.held * o.held_s as f32 / t + k.build * o.built as f32 + k.road * (o.road_tiles + o.bridge_tiles) as f32 + k.castle * o.castle_s as f32 / t + rewards_was(o, k)
        }
        let mut r = Rng::new(0x1217);
        let mut n = |m: u32| (r.f32() * m as f32) as u32;
        let ks = [ScoreWeights::default(), ScoreWeights::from_long_game(0.0), ScoreWeights::from_long_game(0.83), ScoreWeights::default().without_rewards()];
        for i in 0..20_000 {
            let mut o = Outcome::default();
            o.won = n(2) == 1;
            o.kills = n(30);
            o.deaths = n(30);
            o.held_s = n(900);
            o.built = n(20);
            o.road_tiles = n(60);
            o.bridge_tiles = n(10);
            o.castle_s = n(900);
            o.advanced = n(9);
            o.towed = n(5);
            o.forward_built = n(5);
            o.advance_stages = n(9);
            o.full_sorties = n(9);
            o.low_returns = n(9);
            o.rotations = n(9);
            o.base_entries = n(9);
            o.raids = n(5);
            o.mine_hits = n(5);
            o.direct_hits = n(40);
            o.pillbox_damage = n(1000) as f32 / 137.0;
            o.neutral_taken = n(6);
            o.enemy_taken = n(4);
            o.defends = n(4);
            o.all_neutral = n(5) == 0;
            o.repairs = n(9);
            o.wood_near = n(30);
            o.pillbox_life = n(1000) as f32 / 999.0;
            o.turret_longest = n(1000) as f32 / 997.0;
            o.turret_kills = n(6);
            o.turret_rate = n(1000) as f32 / 331.0;
            o.guns_ready = n(1000) as f32 / 1009.0;
            let k = &ks[i % ks.len()];
            let secs = 1 + n(1200);
            assert_eq!(rewards(&o, k).to_bits(), rewards_was(&o, k).to_bits(), "rewards of {:?}", o);
            assert_eq!(score(&o, secs, k).to_bits(), score_was(&o, secs, k).to_bits(), "score of {:?}", o);
        }
    }

    /// The hall of fame: the ledger's genomes by Elo, best first, with
    /// the weights each changed (`LEDGER`, default
    /// reports/ledger/ledger.jsonl). `cargo test -p treadcore-brain
    /// --release -- --ignored ledger_ratings --nocapture`.
    #[test]
    #[ignore]
    fn ledger_ratings() {
        let path = std::env::var("LEDGER").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reports/ledger/ledger.jsonl"));
        let rs = read(&path);
        eprintln!("{} lines in {}", rs.len(), path.display());
        for (id, elo, games) in ratings(&rs).iter().take(16) {
            let Some(r) = rs.iter().find(|r| &r.genome.id == id) else { continue };
            let changed: Vec<String> = crate::weights::W::ALL.iter().filter(|w| r.genome.weights.get(**w as usize).map(|v| *v != w.default_value()).unwrap_or(false)).map(|w| format!("{}={}", w.name(), r.genome.weights[*w as usize])).collect();
            eprintln!("{:>7.1}  {:>4} games  {}  caps [{}]  {}", elo, games, id, crate::weights::Caps(r.genome.caps).names(), changed.join(" "));
        }
    }

    #[test]
    fn the_standard_error_of_a_sample() {
        assert_eq!(mean_se(&[]), (0.0, 0.0));
        assert_eq!(mean_se(&[2.0]), (2.0, 0.0), "one seed has no error");
        assert_eq!(mean_se(&[0.0; 12]), (0.0, 0.0), "a null run reads exactly even");
        // 1 and 3: mean 2, sample deviation sqrt(2), error sqrt(2)/sqrt(2) = 1.
        let (m, se) = mean_se(&[1.0, 3.0]);
        assert!((m - 2.0).abs() < 1e-6 && (se - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_ledger_line_round_trips_and_rates() {
        let s = Settings::pinned();
        let g = Genome::of(&s, 7, "leader", None);
        let mut s2 = Settings::pinned();
        s2.w[crate::weights::W::Wounded] = 2.0;
        let g2 = Genome::of(&s2, 7, "leader", Some(g.id.clone()));
        assert_ne!(g.id, g2.id, "a weight changed is another genome");
        let rec = |ge: &Genome, sc: f32, seed: u64| Record { seat: 0, map: "naval".into(), match_seed: seed, seconds: 600, genome: ge.clone(), outcome: Outcome::default(), score: sc };
        let rs = vec![rec(&g, 1.0, 1), rec(&g2, 3.0, 1), rec(&g, 0.5, 2), rec(&g2, 2.0, 2)];
        let dir = std::env::temp_dir().join(format!("treadcore-ledger-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, &rs).unwrap();
        let back = read(&dir.join("ledger.jsonl"));
        assert_eq!(back, rs);
        let r = ratings(&back);
        assert_eq!(r[0].0, g2.id, "the genome that won both matches rates first");
        assert!(r[0].1 > 1500.0 && r[1].1 < 1500.0);
        let _ = std::fs::remove_dir_all(&dir);
        let o = Outcome { won: true, kills: 3, deaths: 1, held_s: 600, ..Outcome::default() };
        assert!((score(&o, 600, &ScoreWeights::default()) - (10.0 + 3.0 - 1.0 + 2.0)).abs() < 1e-4);
        let half = ScoreWeights::from_long_game(0.5);
        let d = ScoreWeights::default();
        assert_eq!((half.win, half.kill, half.held), (d.win, d.kill, d.held), "long_game 0.5 is the default score");
        assert!(score(&o, 600, &ScoreWeights::from_long_game(1.0)) < score(&o, 600, &ScoreWeights::from_long_game(0.0)), "a short win counts for less in a long game");
    }

    /// Each reward counts what it says, for the seat that did it, and
    /// only against a hostile (LR 84); `without_rewards` is the score
    /// before them.
    #[test]
    fn the_base_and_its_guns_count_repairs_wood_near_life_turret_kills_and_guns_ready() {
        let mut w = World::new(Scenario::bots(4).with_teams(2));
        assert_eq!(w.team_of(0), w.team_of(2), "0 and 2 a team");
        assert!(!w.depots.is_empty(), "a match has depots");
        let base = V2::new(30.5, 30.5);
        w.depots[0].owner = Some(0);
        w.depots[0].pos = base;
        let mk = |owner: PlayerId, at: V2, id: EntityId, shells: u16| Pillbox { id, pos: at, owner: Some(owner), health: PILLBOX_HEALTH, reload: 0, capture: 0, capturer: None, shells, mods: Default::default(), veterancy: 0 };
        // Team 0's two guns at the base, one stocked and one dry; team 1's one far off.
        w.pillboxes = vec![mk(0, base + V2::new(3.0, 0.0), 91_001, 5), mk(2, base + V2::new(5.0, 0.0), 91_002, 0), mk(1, V2::new(90.5, 90.5), 91_003, 5)];
        let mut t = Tally::new(&w);
        let t1 = w.tanks.iter().find(|x| x.owner == 1).unwrap().id;
        w.events = vec![
            Event::PillboxRepaired { pillbox: 91_001, by: 0 },
            Event::StructureRepaired { structure: 5, kind: StructureKind::Harvester, by: 2 },
            // Wood felled by seat 0's squad: near the base, far from it, and near it but nothing gained.
            Event::Harvested { owner: 0, at: base + V2::new(2.0, 2.0), material: 4 },
            Event::Harvested { owner: 0, at: V2::new(80.5, 80.5), material: 4 },
            Event::Harvested { owner: 0, at: base + V2::new(1.0, 1.0), material: 0 },
            // Seat 0's pillbox kills seat 1's tank: the seat's kill, and team 0's turret kill.
            Event::PillboxFired { pillbox: 91_001, owner: 0, tank: t1, damage: PILLBOX_DAMAGE },
            Event::TankDestroyed { tank: t1, owner: 1, by: Some(0) },
            Event::PillboxKill { pillbox: 91_001, owner: Some(0), tank: t1, bounty: 0 },
        ];
        // From one second in: at tick 0 an advance's window (the capture's ninety seconds) reads as open.
        for sec in 1..=60u64 {
            w.tick = sec * TICK_HZ as Tick;
            t.hear(&w);
            w.events.clear();
        }
        w.tick = 60 * TICK_HZ as Tick;
        // A genome is only what the line records beside the outcome: no weights are read here.
        let g: Vec<(PlayerId, Genome)> = (0..4u8).map(|p| (p, Genome { id: format!("seat{}", p), weights: vec![], caps: 0, seed: 1, role: "test".into(), parent: None })).collect();
        let k = ScoreWeights::default();
        let r = t.records(&w, "test", &g, &k);
        let (a, c, b) = (&r[0].outcome, &r[2].outcome, &r[1].outcome);
        assert_eq!((a.repairs, c.repairs, a.wood_near), (1, 1, 1), "a repair each, one load near the base");
        assert_eq!((a.kills, a.turret_kills, c.turret_kills, b.turret_kills), (1, 1, 1, 0), "the seat's kill, and its team's turret's");
        assert!((a.pillbox_life - 1.0).abs() < 1e-6 && (a.turret_longest - 1.0).abs() < 1e-6, "both guns stood the whole minute");
        assert!((a.guns_ready - 0.5).abs() < 1e-6, "one of the base's two guns ready: {}", a.guns_ready);
        assert!((a.turret_rate - 1.0).abs() < 1e-6, "a kill over two pillbox-minutes, counted over ten: {}", a.turret_rate);
        assert_eq!(b.guns_ready, 0.0, "team 1 has no depot: no base");
        let want = 0.25 + 0.2 + 3.0 + 2.0 + 1.0 + 2.0 * 1.0 + 3.0 * 0.5;
        assert!((rewards(a, &k) - want).abs() < 1e-5, "{} for {}", rewards(a, &k), want);
        assert_eq!(rewards(a, &k.without_rewards()), 0.0);
        assert_eq!((k.build, k.without_rewards().build), (0.5, 0.1), "a thing built is half a kill; the old score keeps its tenth");
    }

    #[test]
    fn the_rewards_count_their_events() {
        let mut w = World::new(Scenario::bots(4).with_teams(2));
        assert_eq!((w.team_of(0), w.team_of(2)), (w.team_of(2), w.team_of(0)), "0 and 2 a team");
        assert_ne!(w.team_of(0), w.team_of(1));
        let tank = |w: &World, p: PlayerId| w.tanks.iter().find(|t| t.owner == p).unwrap().id;
        // Two pillboxes only: one neutral, one seat 1's.
        let mk = |owner: Option<PlayerId>, at: V2, id: EntityId| Pillbox { id, pos: at, owner, health: PILLBOX_HEALTH, reload: 0, capture: 0, capturer: None, shells: PILLBOX_SHELLS, mods: Default::default(), veterancy: 0 };
        w.pillboxes = vec![mk(None, V2::new(10.5, 10.5), 90_001), mk(Some(1), V2::new(40.5, 40.5), 90_002)];
        let mut t = Tally::new(&w);
        let (t1, t2) = (tank(&w, 1), tank(&w, 2));
        w.events = vec![
            // Seat 0's direct shell hits seat 1 (hostile) and seat 2 (a teammate).
            Event::ShellLaunched { shell: 7, owner: 0, kind: ShellKind::Direct, spotted: false, eta_ticks: 1 },
            Event::ShellImpact { shell: 7, at: V2::new(0.0, 0.0), kind: ShellKind::Direct, hits: vec![t1, t2] },
            // An indirect shell's hit is not a direct hit.
            Event::ShellLaunched { shell: 8, owner: 0, kind: ShellKind::Indirect, spotted: false, eta_ticks: 1 },
            Event::ShellImpact { shell: 8, at: V2::new(0.0, 0.0), kind: ShellKind::Indirect, hits: vec![t1] },
            // Half a pillbox of damage to seat 1's, and some to the neutral one.
            Event::PillboxDamaged { pillbox: 90_002, by: Some(0), damage: PILLBOX_HEALTH / 2.0, health_left: PILLBOX_HEALTH / 2.0 },
            Event::PillboxDamaged { pillbox: 90_001, by: Some(0), damage: 10.0, health_left: 50.0 },
            // Seat 2 takes the neutral one: every neutral pillbox, for team 0.
            Event::PillboxCaptured { pillbox: 90_001, by: 2, from: None },
            Event::PillboxCaptured { pillbox: 90_002, by: 0, from: Some(1) },
        ];
        // Seat 1's tank by seat 2's pillbox, killed by seat 0: a defence.
        w.tanks.iter_mut().find(|x| x.owner == 1).unwrap().pos = V2::new(12.5, 10.5);
        w.pillboxes[0].owner = Some(2);
        w.events.push(Event::TankDestroyed { tank: t1, owner: 1, by: Some(0) });
        t.hear(&w);
        let (a, b, c) = (&t.seats[0], &t.seats[1], &t.seats[2]);
        assert_eq!(a.direct_hits, 1, "one hostile tank hit, direct");
        assert!((a.pillbox_damage - 0.5).abs() < 1e-6, "half a hostile pillbox: {}", a.pillbox_damage);
        assert_eq!((a.enemy_taken, a.neutral_taken, c.neutral_taken), (1, 0, 1));
        assert_eq!((a.kills, a.defends), (1, 1));
        assert!(a.all_neutral && c.all_neutral && !b.all_neutral, "team 0 took every neutral pillbox");
        let k = ScoreWeights::default();
        let r = rewards(a, &k);
        assert!((r - (1.5 + 0.75 + 6.0 + 1.5 + 15.0)).abs() < 1e-5, "{}", r);
        assert!((score(a, 600, &k) - score(a, 600, &k.without_rewards()) - r).abs() < 1e-5);
        assert_eq!(rewards(a, &k.without_rewards()), 0.0);
    }
}
