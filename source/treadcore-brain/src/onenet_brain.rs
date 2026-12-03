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
//! THE BRAIN, every 0.1 s (two ticks): the senses, the net, and the hybrid's gate -- the net's corrections reach
//! the tank only while its gate output is above 0, as in crucible's `decide` -- then the driver's three numbers
//! as treadcore's commands: a Move toward a point DRIVE_STEP ahead along the heading error asked (a shorter step
//! at a lower speed), Stop when the speed asked is nil, and a direct shot at the enemy when it fires.
use crate::onenet::OneNet;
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
/// Ticks between decisions: crucible's step of 0.1 s.
pub const DECIDE_TICKS: Tick = (TICK_HZ / 10) as Tick;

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
    obs.tanks.iter().filter(|t| t.alive && t.owner != me.owner).min_by(|a, b| a.pos.dist(me.pos).partial_cmp(&b.pos.dist(me.pos)).unwrap())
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

pub struct OneNetBrain {
    name: String,
    net: OneNet,
    /// What the brain did last, for its status line.
    last: String,
}

impl OneNetBrain {
    pub fn new(name: &str, net: OneNet) -> OneNetBrain {
        OneNetBrain { name: name.to_string(), net, last: String::new() }
    }

    /// The driver's three numbers for this step: the rules, corrected by the net through its gate.
    pub fn drive(&self, obs: &Observation, map: &Map) -> Option<[f32; 3]> {
        let rules = rules_of(obs, map);
        let mut x = crucible_senses(obs, map, rules)?;
        // A maze net (64 inputs) reads its route's nine after the world's; until the route is sensed here (U2b)
        // they are zero, as a net read them before NAV was built.
        x.resize(self.net.nin.max(WORLD_HYBRID), 0.0);
        x.truncate(self.net.nin);
        let y = self.net.think(&x);
        let open = y.len() > 3 && y[3] > 0.0;
        Some([0, 1, 2].map(|i| if open { (rules[i] + y[i]).clamp(-1.0, 1.0) } else { rules[i] }))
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
        let Some([turn, speed, fire]) = self.drive(obs, map) else { return Vec::new() };
        let mut cmds = Vec::new();
        if speed > 0.05 {
            let to = me.pos + V2::from_heading(me.heading + turn * std::f32::consts::PI).scale(DRIVE_STEP * speed.max(0.25));
            cmds.push(Command::Move { to });
        } else {
            cmds.push(Command::Stop);
        }
        if fire > 0.0 {
            if let Some(en) = nearest_enemy(obs, me) {
                cmds.push(Command::FireDirect { at: en.pos });
            }
        }
        self.last = format!("turn {:+.2} speed {:.2}{}", turn, speed, if fire > 0.0 { " fire" } else { "" });
        cmds
    }

    fn status(&self) -> String {
        format!("{} ({}-{}-{}-{}){}{}", self.name, self.net.nin, self.net.h, self.net.h, self.net.nout,
                if self.net.nin > WORLD_HYBRID { ", route senses at zero until U2b" } else { "" },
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
        let b = OneNetBrain::new("open", OneNet::new(nin, h, nout, wts).unwrap());
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[0].heading = 0.0;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        let obs = sighted(&w);
        let [_, speed, _] = b.drive(&obs, &w.map).unwrap();
        assert!((speed - 0.5).abs() < 1e-4, "the rules' 1, corrected by -0.5: {}", speed);
    }

    #[test]
    fn a_maze_net_plays_with_its_route_at_zero() {
        let mut w = world();
        let c = w.tanks[0].pos;
        w.tanks[1].pos = c + V2::new(0.0, 20.0);
        let obs = w.observe(0);
        let b = zero_brain(64);
        assert!(b.drive(&obs, &w.map).is_some());
        assert!(b.status().contains("64-48-48-6"));
    }
}
