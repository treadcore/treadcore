//! A CRUCIBLE CHAMPION AT TREADCORE'S WHEEL (orrery's docs/one-net-plan.md, phase U2): the rules crucible's hybrid
//! corrects, and the Brain that plays a crucible net in the game. With onenet.rs (the net, equal to the GPU's to
//! 2.83e-7) and onenet_senses.rs (its senses from the game), a champion of the GPU islands drives a treadcore
//! tank: the loop between the two trainers begins here.
//!
//! THE RULES are crucible's `scripted` with the yardstick's skill (style 0, the script; WORLD: aim within 0.12
//! rad, stand off at 8): turn toward the enemy (the bearing, as a heading error), close to the stand-off and
//! back off inside it, fire when aimed and in the gun's reach; an enemy hidden in the trees is neither steered at
//! nor shot at, and no shot through trees. The maze's errand (NAV) comes with the route's senses.
//!
//! A MAZE NET (64 inputs) gets its route too (onenet_route.rs): the route toward its goal, the arcs, the memory it
//! wrote, and the rules' errand round walls, as crucible's NAV build gives them.
//!
//! THE BRAIN, every 0.1 s (two ticks): the senses, the net, and the hybrid's gate -- the net's corrections reach
//! the tank only while its gate output is above 0, as in crucible's `decide` -- then the driver's three numbers
//! as treadcore's commands: a Move toward a point DRIVE_STEP ahead along the heading error asked (a shorter step
//! at a lower speed), Stop when the speed asked is nil, and a direct shot at the enemy when it fires.
use crate::onenet::OneNet;
use crate::onenet_route::{goal_of, Field, Goal, NavState, NAV_IN, NEAR_IN};
use crate::onenet_senses::{self, crucible_senses, WORLD_HYBRID};
use crate::Brain;
use treadcore_sim::map::Map;
use treadcore_sim::rules::*;
use treadcore_sim::*;

/// The yardstick's skill under WORLD (crucible's YARDSTICK): how true it must aim, where it stands off.
pub const AIM_TOL: f32 = 0.12;
pub const STAND_OFF: f32 = 8.0;
/// How far ahead a Move is laid at full speed, tiles.
pub const DRIVE_STEP: f32 = 6.0;
/// A turn on the spot is laid this far along the new heading, tiles.
pub const TURN_STEP: f32 = 0.4;
/// Ticks between decisions: crucible's step of 0.1 s.
pub const DECIDE_TICKS: Tick = (TICK_HZ / 10) as Tick;

/// THE AIR GUARD (20 December 2026): the interceptors kept on station, and how many with a hostile drone near, as the
/// RuleBot keeps them (lib.rs, "1. The bubble"). A crucible net has no output that launches a drone and no sense that
/// sees one, so the Pilot went to war with its six interceptors in the bay: 1,003 of 1,195 deaths (84%) were by strike
/// drones, 4% by a tank's direct shot, and it was out of lives by 300 s of 900 in 97% of its games. It is the tank's
/// reflex, not the rules' judgment: where to go and when to shoot stay the net's.
pub const GUARD: usize = 2;
pub const GUARD_PRESSED: usize = 4;

/// The orders that keep the bubble up: an interceptor when one is wanting, and the bubble wide while a swarm is in.
pub fn air_guard(obs: &Observation, me: &Tank) -> Vec<Command> {
    let mut cmds = Vec::new();
    let hostile = obs.hostile_drones().filter(|d| d.pos.dist(me.pos) <= me.bubble + DETECT_MARGIN + 6.0).count();
    let up = obs.my_drones().filter(|d| d.kind == DroneKind::Interceptor).count();
    // Inside a jammer of its own side a drone is lost as it leaves (the RuleBot's rule, step 10i).
    let grounded = obs.structures.iter().any(|x| {
        x.kind == StructureKind::Jammer && x.working() && x.owner.map(|o| obs.allied(o)).unwrap_or(false) && x.pos.dist(me.pos) <= JAMMER_RANGE + me.bubble + 1.0
    });
    if up < if hostile > 0 { GUARD_PRESSED } else { GUARD } && me.bay.interceptor > 0 && !grounded {
        cmds.push(Command::Launch { kind: DroneKind::Interceptor, task: DroneTask::Return });
    }
    let bubble = if hostile >= 3 { 8.0 } else { BUBBLE_DEFAULT };
    if (me.bubble - bubble).abs() > 0.5 {
        cmds.push(Command::SetBubble { radius: bubble });
    }
    cmds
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

fn nearest_enemy<'a>(obs: &'a Observation, me: &Tank) -> Option<&'a Tank> {
    obs.tanks.iter().filter(|t| t.alive && !obs.allied(t.owner)).min_by(|a, b| a.pos.dist(me.pos).partial_cmp(&b.pos.dist(me.pos)).unwrap())
}

/// Is the line clear of tiles that stop a direct shot?
fn shot_clear(map: &Map, a: V2, b: V2) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let n = ((dx * dx + dy * dy).sqrt() * 4.0) as i32;
    (1..n.max(1)).all(|k| {
        let f = k as f32 / n as f32;
        !map.at(V2::new(a.x + dx * f, a.y + dy * f)).blocks_fire()
    })
}

/// The rules' turn, speed and fire for this step: crucible's `scripted` with the yardstick's skill.
pub fn rules_of(obs: &Observation, map: &Map) -> [f32; 3] {
    let Some(me) = obs.me.as_ref().filter(|t| t.alive) else { return [0.0, 0.0, -1.0] };
    let Some(en) = nearest_enemy(obs, me) else { return [0.0, 0.0, -1.0] };
    let (dx, dy) = (en.pos.x - me.pos.x, en.pos.y - me.pos.y);
    let d = (dx * dx + dy * dy).sqrt();
    let b = wrap(dy.atan2(dx) - me.heading);
    let mut out = [
        (b / std::f32::consts::PI).clamp(-1.0, 1.0),
        if d > STAND_OFF + 3.0 { 1.0 } else if d < STAND_OFF - 3.0 { -0.5 } else { 0.0 },
        if b.abs() < AIM_TOL && d < DIRECT_RANGE { 1.0 } else { -1.0 },
    ];
    // The trees: an enemy hidden in them is not seen (crucible's hidden_from), and no shot goes through them.
    let deep = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(ox, oy)| map.at(V2::new(en.pos.x + ox, en.pos.y + oy)) == map::Terrain::Forest);
    if d > onenet_senses::CONCEAL_RANGE && deep {
        out[0] = 0.0;
        out[2] = -1.0;
    } else if out[2] > 0.0 && !shot_clear(map, me.pos, en.pos) {
        out[2] = -1.0;
    }
    out
}

/// One step of the net at the wheel (`OneNetBrain::step`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// The driver's turn, speed and fire, corrected through the gate when it stood open.
    pub out: [f32; 3],
    /// The rules' own turn, speed and fire, as the net read them.
    pub rules: [f32; 3],
    /// The net's gate output (tanh, -1..1).
    pub gate: f32,
    /// Whether the corrections reached the tank: the gate above 0, and the watchdog not holding it shut.
    pub open: bool,
}

pub struct OneNetBrain {
    name: String,
    net: OneNet,
    /// What a shot this step is at: the enemy the script fires on, else the pillbox the errand shells.
    target: Option<V2>,
    /// A maze net's route: its state between steps, and the field toward its goal (made again when the goal
    /// moves to another cell).
    nav: NavState,
    field: Option<Field>,
    /// What the brain did last, for its status line.
    last: String,
    /// The gate's watchdog (crucible's ANTI_SPIN): how long the gate has spun the tank on the spot, and how long it is
    /// held shut.
    spin_t: f32,
    spin_hold: f32,
    /// The tiles driven since it was set down: the watchdog guards a journey stopped (SPIN_WENT), not a tank that has
    /// not set out.
    went: f32,
    /// Going home to its depot before a pillbox (crucible's READY), held until it is ready.
    ready: bool,
    /// Steps it has read its senses: ONENET_SENSE_LOG keeps every SENSE_EVERY-th.
    logged: u64,
}

/// The watchdog's numbers, as crucible's: a turn past SPIN_TURN (of pi) with under SPIN_V tiles a second, for SPIN_S
/// seconds, holds the gate shut SPIN_HOLD_S.
pub const SPIN_TURN: f32 = 0.6;
pub const SPIN_V: f32 = 1.0;
pub const SPIN_S: f32 = 1.5;
pub const SPIN_HOLD_S: f32 = 2.0;
/// Only the net's spin: the rules want way made (their speed past SPIN_GO) and their own turn would not pivot.
pub const SPIN_GO: f32 = 0.3;
/// Tiles driven since it was set down before the watchdog wakes: a journey, not a nudge.
pub const SPIN_WENT: f32 = 2.0;
/// READY, as crucible's: before a pillbox, home first at READY_SHELLS shells or fewer (the Commander's LOW_SHELLS) or
/// armour one shell would end (DIRECT_DAMAGE); on with MEND_FULL of its armour and a full gun.
pub const READY_SHELLS: u16 = crate::commander::LOW_SHELLS;
pub const MEND_FULL: f32 = 0.9;

/// THE SENSES AS THE NET SEES THEM IN THE GAME (the world gap; Paul, 17 December 2026: "the computation in the GPU and
/// CPU should be of the same sensors, nets and inputs. How much do they differ?"): with ONENET_SENSE_LOG=PATH every
/// SENSE_EVERY-th step's NIN numbers are appended, little-endian f32, to PATH.PID (one file a process, so a census's
/// jobs never interleave), as crucible's --sense-log keeps every tenth step of training's duels.
pub const SENSE_EVERY: u64 = 10;
fn sense_log(x: &[f32], n: &mut u64) {
    use std::io::Write;
    static LOG: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> = std::sync::OnceLock::new();
    let log = LOG.get_or_init(|| {
        let path = std::env::var("ONENET_SENSE_LOG").ok().filter(|p| !p.is_empty())?;
        let path = format!("{}.{}", path, std::process::id());
        Some(std::sync::Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&path).unwrap_or_else(|e| panic!("ONENET_SENSE_LOG={}: {}", path, e))))
    });
    let Some(f) = log else { return };
    *n += 1;
    if (*n - 1) % SENSE_EVERY != 0 {
        return;
    }
    let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
    f.lock().unwrap().write_all(&b).unwrap();
}

impl OneNetBrain {
    pub fn new(name: &str, net: OneNet) -> OneNetBrain {
        OneNetBrain { name: name.to_string(), net, target: None, nav: NavState::default(), field: None, last: String::new(), spin_t: 0.0, spin_hold: 0.0, went: 0.0, ready: false, logged: 0 }
    }

    fn maze(&self) -> bool {
        self.net.nin >= WORLD_HYBRID + NAV_IN
    }

    /// READY (crucible's): a pillbox is gone for ready -- with a depot of its own, a tank that a living enemy tank's one
    /// shell would end, or with READY_SHELLS or fewer, goes home to it first (its goal the depot, a point to stand on),
    /// and on with MEND_FULL of its armour (while an enemy tank lives) and a full gun. It goes out of a fight, never
    /// from one: `engaged`, a guard in the gun's reach in a clear shot, holds it where it is. An enemy tank is fought as
    /// before; with no pillbox to go for, nothing is held.
    pub fn ready_goal(&mut self, obs: &Observation, me: &Tank, goal: Goal, engaged: bool) -> Goal {
        let home = obs.depots.iter().filter(|d| d.owner.map(|o| obs.allied(o)).unwrap_or(false)).map(|d| d.pos).min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos)));
        let guard = obs.tanks.iter().any(|t| t.alive && !obs.allied(t.owner));
        match (goal, home) {
            (Goal::Pillbox(_), Some(home)) => {
                let low = (guard && me.armor <= DIRECT_DAMAGE) || me.shells <= READY_SHELLS;
                if low && !engaged {
                    self.ready = true;
                } else if (!guard || me.armor >= MEND_FULL * TANK_ARMOR) && me.shells >= TANK_SHELLS {
                    self.ready = false;
                }
                if self.ready {
                    Goal::Point(home)
                } else {
                    goal
                }
            }
            (Goal::Enemy(_), _) => goal,
            _ => {
                self.ready = false;
                goal
            }
        }
    }

    /// The driver's three numbers for this step: the rules (with the maze's errand, for a maze net), corrected by
    /// the net through its gate; a maze net's memory kept for the next step.
    pub fn drive(&mut self, obs: &Observation, map: &Map) -> Option<[f32; 3]> {
        self.step(obs, map).map(|s| s.out)
    }

    /// The NIN numbers the net reads this step, and the rules' own three among them: the rules (with the maze's
    /// errand), the route, the arcs and NEAR's seven worked out as crucible's decide does, then crucible's senses.
    /// It moves the route's state on a step, as `step` does (which calls it).
    pub fn inputs(&mut self, obs: &Observation, map: &Map) -> Option<(Vec<f32>, [f32; 3])> {
        let me = obs.me.as_ref().filter(|t| t.alive)?.clone();
        let mut rules = rules_of(obs, map);
        self.target = nearest_enemy(obs, &me).map(|e| e.pos);
        if self.maze() {
            // The guard first: an enemy seen within the gun's reach, in a clear shot, is fought before a pillbox.
            let guard = nearest_enemy(obs, &me).filter(|e| e.pos.dist(me.pos) < DIRECT_RANGE && shot_clear(map, me.pos, e.pos)).map(|e| e.pos);
            let goal = self.ready_goal(obs, &me, goal_of(obs, &me), guard.is_some());
            if let crate::onenet_route::Goal::Pillbox(p) = goal {
                self.target = Some(p);
            }
            let stale = self.field.as_ref().map(|f| f.cell_of(f.goal) != f.cell_of(goal.at())).unwrap_or(true);
            if stale {
                self.field = Some(Field::new(map, goal.at()));
                self.nav.tick = 0;
            }
            if let Some(f) = self.field.as_mut() {
                f.goal = goal.at();
            }
            self.nav.update(map, &me, self.field.as_ref().unwrap());
            self.nav.errand_with(&me, goal, guard, &mut rules);
        }
        let mut x = crucible_senses(obs, map, rules)?;
        if self.maze() {
            x.extend_from_slice(&self.nav.senses(&me));
            if self.net.nin >= WORLD_HYBRID + NAV_IN + NEAR_IN {
                x.extend_from_slice(&self.nav.near_senses());
            }
        }
        x.resize(self.net.nin, 0.0);
        Some((x, rules))
    }

    /// What the net wrote to its memory, set by hand (the senses' parity test lays a situation's memory out).
    pub fn set_mem(&mut self, mem: [f32; crate::onenet_route::MEM]) {
        self.nav.mem = mem;
    }

    /// One step, told whole: the driver's three numbers as `drive` gives them, the rules' own three, the net's gate
    /// output, and whether the gate stood open (the gate above 0 and the watchdog not holding it). The Duelist reads
    /// the gate against its dial (`duel_gate`) and leaves the rules be when the net is not sure enough.
    pub fn step(&mut self, obs: &Observation, map: &Map) -> Option<Step> {
        let me = obs.me.as_ref().filter(|t| t.alive)?.clone();
        let (x, rules) = self.inputs(obs, map)?;
        sense_log(&x, &mut self.logged);
        let y = self.net.think(&x);
        if self.maze() && y.len() >= 6 {
            self.nav.mem = [y[4], y[5]];
        }
        let mut open = y.len() > 3 && y[3] > 0.0;
        if self.maze() {
            // The gate's watchdog (crucible's ANTI_SPIN), a step of 0.1 s.
            let dt = 0.1;
            if self.went < SPIN_WENT {
                self.went += me.speed * dt;
            }
            if self.spin_hold > 0.0 {
                self.spin_hold -= dt;
                open = false;
            } else if open && self.went >= SPIN_WENT && rules[1] > SPIN_GO && rules[0].abs() <= SPIN_TURN && (rules[0] + y[0]).clamp(-1.0, 1.0).abs() > SPIN_TURN && me.speed < SPIN_V {
                self.spin_t += dt;
                if self.spin_t >= SPIN_S - 1e-4 {
                    self.spin_hold = SPIN_HOLD_S;
                    self.spin_t = 0.0;
                    open = false;
                }
            } else {
                self.spin_t = 0.0;
            }
        }
        let out = [0, 1, 2].map(|i| if open { (rules[i] + y[i]).clamp(-1.0, 1.0) } else { rules[i] });
        Some(Step { out, rules, gate: y.get(3).copied().unwrap_or(0.0), open })
    }

    /// A fight begins at nothing, as each of crucible's runs does: the memory the net wrote is forgotten.
    pub fn forget(&mut self) {
        self.nav.mem = [0.0; crate::onenet_route::MEM];
    }

    /// What the net wrote to its memory last step.
    pub fn mem(&self) -> [f32; crate::onenet_route::MEM] {
        self.nav.mem
    }

    /// The net it plays.
    pub fn net(&self) -> &OneNet {
        &self.net
    }

    /// What its shot this step is at (the enemy the rules fire on, or the pillbox the errand shells).
    pub fn target(&self) -> Option<V2> {
        self.target
    }
}

impl Brain for OneNetBrain {
    fn name(&self) -> &str {
        &self.name
    }

    fn think(&mut self, _obs: &Observation) -> Vec<Command> {
        // The net's senses need the map: a brain without one keeps its last orders.
        Vec::new()
    }

    fn think_on(&mut self, obs: &Observation, map: Option<&Map>) -> Vec<Command> {
        if obs.tick % DECIDE_TICKS != 0 {
            return Vec::new();
        }
        let (Some(map), Some(me)) = (map, obs.me.as_ref().filter(|t| t.alive)) else { return Vec::new() };
        let guard = air_guard(obs, me);
        let Some([turn, speed, fire]) = self.drive(obs, map) else { return guard };
        let mut cmds = Vec::new();
        let ahead = V2::from_heading(me.heading + turn * std::f32::consts::PI);
        if speed > 0.05 {
            cmds.push(Command::Move { to: me.pos + ahead.scale(DRIVE_STEP * speed.max(0.25)) });
        } else if turn.abs() > 0.02 {
            // Crucible's tank turns where it stands toward the heading error it is asked; treadcore's Stop does not
            // turn, so the turn is a Move a few tenths of a tile along the new heading.
            cmds.push(Command::Move { to: me.pos + ahead.scale(TURN_STEP) });
        } else {
            cmds.push(Command::Stop);
        }
        if fire > 0.0 {
            if let Some(at) = self.target {
                cmds.push(Command::FireDirect { at });
            }
        }
        cmds.extend(guard);
        self.last = format!("turn {:+.2} speed {:.2}{}", turn, speed, if fire > 0.0 { " fire" } else { "" });
        cmds
    }

    fn status(&self) -> String {
        format!("{} ({}-{}-{}-{}){}{}", self.name, self.net.nin, self.net.h, self.net.h, self.net.nout,
                if self.net.nin > WORLD_HYBRID + NAV_IN { ", with NEAR's seven" } else { "" },
                if self.last.is_empty() { String::new() } else { format!(": {}", self.last) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::onenet::nw_of;
    use treadcore_sim::map::Terrain;

    fn world() -> World {
        let mut w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
        w.pillboxes.clear();
        w.depots.clear();
        let c = w.tanks[0].pos;
        for dy in -25..=25 {
            for dx in -25..=25 {
                w.map.set(V2::new(c.x.floor() + dx as f32 + 0.5, c.y.floor() + dy as f32 + 0.5), Terrain::Grass);
            }
        }
        w
    }

    /// The observation with the second tank in it, sighted (an enemy 20 tiles off is past a tank's own eyes; these
    /// tests are of the rules and the gate, not the fog).
    fn sighted(w: &World) -> Observation {
        let mut obs = w.observe(0);
        if !obs.tanks.iter().any(|t| t.id == w.tanks[1].id) {
            obs.tanks.push(w.tanks[1].clone());
        }
        obs.tick = 0;
        obs
    }

    /// A net of zeros has its gate at tanh(0) = 0, shut: it plays the rules exactly.
    fn zero_brain(nin: usize) -> OneNetBrain {
        OneNetBrain::new("zero", OneNet::new(nin, 48, 6, vec![0.0; nw_of(nin, 48, 6)]).unwrap())
    }

    /// The Pilot's bubble goes up, two on station and no more while the sky is clear.
    #[test]
    fn the_pilot_keeps_its_bubble_up() {
        let mut w = world();
        w.tanks[1].alive = false;
        let mut b = zero_brain(WORLD_HYBRID);
        for _ in 0..10 * TICK_HZ {
            let obs = w.observe(0);
            let orders: Vec<Order> = b.think_on(&obs, Some(&w.map)).into_iter().map(|cmd| Order { player: 0, cmd }).collect();
            w.step(&orders);
        }
        let up = w.drones.iter().filter(|d| d.owner == 0 && d.kind == DroneKind::Interceptor).count();
        assert_eq!(up, GUARD, "interceptors on station in a clear sky");
    }

    #[test]
    fn a_far_enemy_is_closed_on() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].heading = 0.0;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        let obs = sighted(&w);
        let [turn, speed, fire] = zero_brain(55).drive(&obs, &w.map).unwrap();
        assert!((turn - 0.5).abs() < 1e-4, "a quarter turn clockwise (south), asked {}", turn);
        assert_eq!(speed, 1.0);
        assert_eq!(fire, -1.0);
        let mut b = zero_brain(55);
        let cmds = b.think_on(&obs, Some(&w.map));
        assert!(matches!(cmds.first(), Some(Command::Move { .. })), "{:?}", cmds);
    }

    #[test]
    fn an_enemy_in_the_sights_and_in_reach_is_shot() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].heading = 0.0;
        w.tanks[1].pos = c + V2::new(7.0, 0.0);
        let mut obs = w.observe(0);
        obs.tick = 0;
        let [_, speed, fire] = zero_brain(55).drive(&obs, &w.map).unwrap();
        assert_eq!(speed, 0.0, "inside the stand-off's band");
        assert_eq!(fire, 1.0);
        let cmds = zero_brain(55).think_on(&obs, Some(&w.map));
        assert!(cmds.iter().any(|c| matches!(c, Command::FireDirect { .. })), "{:?}", cmds);
    }

    #[test]
    fn an_open_gate_lets_the_net_correct_the_rules() {
        // A net whose only weight is the gate's bias and the speed's: gate open, speed pulled down by 0.5.
        let (nin, h, nout) = (55, 48, 6);
        let mut wts = vec![0.0f32; nw_of(nin, h, nout)];
        let b3 = nin * h + h + h * h + h + h * nout;
        wts[b3 + 1] = (-0.5f32).atanh();
        wts[b3 + 3] = 1.0;
        let mut b = OneNetBrain::new("open", OneNet::new(nin, h, nout, wts).unwrap());
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].heading = 0.0;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        let obs = sighted(&w);
        let [_, speed, _] = b.drive(&obs, &w.map).unwrap();
        assert!((speed - 0.5).abs() < 1e-4, "the rules' 1, corrected by -0.5: {}", speed);
    }

    /// A GPU champion plays the game (U2's end to end): ONENET_CHAMPION names a crucible champion's file (bare
    /// weights, or TCNET2); it takes seat 0 against treadcore's rule bot for two minutes of a generated map.
    /// `ONENET_CHAMPION=M0083.bin cargo test -p treadcore-brain onenet_champion -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn onenet_champion_plays_a_game() {
        let path = std::env::var("ONENET_CHAMPION").expect("ONENET_CHAMPION: a crucible champion's file");
        let net = OneNet::load(&path).unwrap();
        let (nin, h, nout) = (net.nin, net.h, net.nout);
        let mut w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
        let mut bots: Vec<(PlayerId, Box<dyn Brain>)> = vec![
            (0, Box::new(OneNetBrain::new("champion", net))),
            (1, Box::new(crate::RuleBot::new(7, "rulebot"))),
        ];
        let start = w.tanks[0].pos;
        let (mut far, mut shots, mut moves) = (0.0f32, 0usize, 0usize);
        let mut status = String::new();
        for _ in 0..(TICK_HZ * 120) {
            let orders = crate::run_bots(&w, &mut bots);
            shots += orders.iter().filter(|o| o.player == 0 && matches!(o.cmd, Command::FireDirect { .. })).count();
            moves += orders.iter().filter(|o| o.player == 0 && matches!(o.cmd, Command::Move { .. })).count();
            w.step(&orders);
            far = far.max(w.tanks[0].pos.dist(start));
            status = bots[0].1.status();
        }
        println!("onenet: {} ({}-{}-{}-{}) played 120 s against the rule bot: {} moves, {} shots, {:.1} tiles from its start at most, alive {}, armour {:.0}, pillboxes it holds {}; last: {}",
                 path, nin, h, h, nout, moves, shots, far, w.tanks[0].alive, w.tanks[0].armor, w.pillboxes.iter().filter(|p| p.owner == Some(0)).count(), status);
        assert!(moves > 0, "the champion never moved");
    }

    #[test]
    fn a_net_that_spins_on_the_spot_has_its_gate_held_shut() {
        // A maze net whose gate is open and whose turn is a full turn, always: after 1.5 s of no way made the rules
        // drive for 2 s.
        let (nin, h, nout) = (64, 48, 6);
        let mut wts = vec![0.0f32; nw_of(nin, h, nout)];
        let b3 = nin * h + h + h * h + h + h * nout;
        wts[b3] = 5.0;
        wts[b3 + 3] = 5.0;
        let mut b = OneNetBrain::new("spinner", OneNet::new(nin, h, nout, wts).unwrap());
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].speed = 0.0;
        w.tanks[0].heading = 0.0;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        // Standing from the start, the watchdog sleeps: a tank that has not set out is not stalled.
        let still: Vec<f32> = (0..30).map(|_| b.drive(&sighted(&w), &w.map).unwrap()[0]).collect();
        assert!(still.iter().all(|t| (*t - 1.0).abs() < 1e-5), "a tank that has not set out spins as its net asks: {:?}", still);
        // Half a tile's roll is a nudge, not a journey: still left alone.
        w.tanks[0].speed = 1.0;
        for _ in 0..5 {
            b.drive(&sighted(&w), &w.map);
        }
        w.tanks[0].speed = 0.0;
        let nudged: Vec<f32> = (0..20).map(|_| b.drive(&sighted(&w), &w.map).unwrap()[0]).collect();
        assert!(nudged.iter().all(|t| (*t - 1.0).abs() < 1e-5), "after a nudge, still its net's: {:?}", nudged);
        // Once it has driven two tiles, a spin on the spot is a journey stopped.
        w.tanks[0].speed = 2.0;
        for _ in 0..8 {
            b.drive(&sighted(&w), &w.map);
        }
        w.tanks[0].speed = 0.0;
        let obs = sighted(&w);
        // The rules ask a quarter turn (the enemy due south); the net's correction pushes it to a full turn.
        let turns: Vec<f32> = (0..40).map(|_| b.drive(&obs, &w.map).unwrap()[0]).collect();
        assert!(turns[..14].iter().all(|t| (*t - 1.0).abs() < 1e-5), "the net's full turn first: {:?}", &turns[..14]);
        assert!(turns[15..34].iter().all(|t| (*t - 0.5).abs() < 1e-5), "then the rules' quarter turn, the gate held shut: {:?}", &turns[14..36]);
        assert!(turns[36..].iter().all(|t| (*t - 1.0).abs() < 1e-5), "then the net's again: {:?}", &turns[34..]);
    }

    #[test]
    fn a_maze_net_short_of_armour_or_shells_goes_home_before_a_pillbox() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        let mut obs = sighted(&w);
        let mut me = obs.me.clone().unwrap();
        let home = me.pos + V2::new(-5.0, 0.0);
        obs.depots.push(Depot { id: 9901, pos: home, owner: Some(me.owner), capture: 0, capturer: None, stores: false, stock: DepotStock::default() });
        let pb = Goal::Pillbox(me.pos + V2::new(15.0, 0.0));
        let mut b = zero_brain(64);
        me.armor = TANK_ARMOR;
        me.shells = TANK_SHELLS;
        assert_eq!(b.ready_goal(&obs, &me, pb, false), pb, "whole and full: to the pillbox");
        me.armor = DIRECT_DAMAGE;
        assert_eq!(b.ready_goal(&obs, &me, pb, true), pb, "in a fight: it stays in it");
        assert_eq!(b.ready_goal(&obs, &me, pb, false), Goal::Point(home), "out of it, one shell would end it: home");
        me.armor = 0.85 * TANK_ARMOR;
        assert_eq!(b.ready_goal(&obs, &me, pb, true), Goal::Point(home), "mended part way: still home");
        me.armor = TANK_ARMOR;
        me.shells = READY_SHELLS;
        assert_eq!(b.ready_goal(&obs, &me, pb, false), Goal::Point(home), "a near-empty gun: home");
        me.shells = TANK_SHELLS;
        assert_eq!(b.ready_goal(&obs, &me, pb, false), pb, "ready: on to the pillbox");
        let e = Goal::Enemy(me.pos + V2::new(5.0, 0.0));
        me.shells = 0;
        assert_eq!(b.ready_goal(&obs, &me, e, false), e, "an enemy tank is fought as before");
        me.shells = TANK_SHELLS;
        obs.tanks.retain(|t| t.owner == me.owner);
        me.armor = DIRECT_DAMAGE;
        assert_eq!(b.ready_goal(&obs, &me, pb, false), pb, "no enemy tank alive: a pillbox's shot does not end it");
        me.shells = 0;
        obs.depots.clear();
        assert_eq!(b.ready_goal(&obs, &me, pb, false), pb, "no depot of its own: as before");
    }

    #[test]
    fn a_maze_net_plays_with_its_route_sensed() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        let obs = w.observe(0);
        let mut b = zero_brain(64);
        assert!(b.drive(&obs, &w.map).is_some());
        assert!(b.status().contains("64-48-48-6"));
        assert!(!b.status().contains("at zero"), "a maze net's route is sensed: {}", b.status());
    }
}

#[cfg(test)]
mod heading_check {
    use super::*;
    /// The two games turn the same way: a treadcore tank sent east faces heading 0, as crucible's does, and
    /// V2::from_heading(0) points east (the brain lays its Moves along me.heading + turn * pi).
    #[test]
    fn a_tank_sent_east_faces_heading_zero() {
        let mut w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
        let p0 = w.tanks[0].pos;
        for _ in 0..60 {
            w.step(&[Order { player: 0, cmd: Command::Move { to: p0 + V2::new(8.0, 0.0) } }]);
        }
        let t = &w.tanks[0];
        assert!((t.pos.x - p0.x - 8.0).abs() < 0.5 && (t.pos.y - p0.y).abs() < 0.5, "moved {:?}", t.pos - p0);
        assert!(t.heading.abs() < 0.1, "heading {}", t.heading);
        assert!((V2::from_heading(0.0).x - 1.0).abs() < 1e-6);
    }
}

#[cfg(test)]
mod champion_log {
    use super::*;
    /// A champion's game, logged every 2 s (a diagnosis, --ignored): ONENET_CHAMPION.
    #[test]
    #[ignore]
    fn onenet_champion_log() {
        let path = std::env::var("ONENET_CHAMPION").expect("ONENET_CHAMPION");
        let mut b = OneNetBrain::new("champion", OneNet::load(&path).unwrap());
        let mut w = World::new(Scenario { swarm_interval: 0, time_limit: 0, ..Scenario::bots(2) });
        let mut rule: Box<dyn Brain> = Box::new(crate::RuleBot::new(7, "rulebot"));
        for k in 0..(TICK_HZ * 60) {
            let obs0 = w.observe(0);
            let obs1 = w.observe(1);
            let mut orders: Vec<Order> = b.think_on(&obs0, Some(&w.map)).into_iter().map(|cmd| Order { player: 0, cmd }).collect();
            orders.extend(rule.think_on(&obs1, Some(&w.map)).into_iter().map(|cmd| Order { player: 1, cmd }));
            if k % (TICK_HZ * 2) == 0 {
                let me = obs0.me.clone().unwrap();
                let goal = crate::onenet_route::goal_of(&obs0, &me);
                let rules = rules_of(&obs0, &w.map);
                println!("t {:3}s pos ({:5.1},{:5.1}) head {:5.2} goal {:?} wp ({:5.1},{:5.1}) straight {} rules {:?} orders {:?} enemy seen {}",
                         k / TICK_HZ, me.pos.x, me.pos.y, me.heading, goal, b.nav.waypoint.x, b.nav.waypoint.y, b.nav.straight, rules,
                         orders.iter().filter(|o| o.player == 0).map(|o| format!("{:?}", o.cmd)).collect::<Vec<_>>(), obs0.tanks.iter().any(|t| !obs0.allied(t.owner) && t.alive));
            }
            w.step(&orders);
        }
    }
}
