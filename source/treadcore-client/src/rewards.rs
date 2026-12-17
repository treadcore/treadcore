//! THE REWARDS ON SCREEN (Paul, 17 December 2026: "We need a better way to measure success and rewards, at least
//! show it on screen. We should know what small actions give rewards"; and "the general score goes up due to good
//! activities"). `I` (Key Setup's "rewards") shows a panel at the right of the map: my seat's score as the census
//! would give it if the match ended now, my team's a seat, a line of each over the match, every term of mine that is
//! not nothing (its count, its weight, what it adds, and my team's a seat), and the feed: each change of a term of
//! mine as it happens ("+1.50 direct hit"), fading after a few seconds.
//!
//! One source of truth: the census's own count (treadcore-brain ledger.rs `Tally`, heard every tick), its own terms
//! (`score_terms`, `reward_terms`) and its own weights (`census_weights`), so what the panel shows is what the census
//! scores. The world is the host's: a window that hosts (solo, or hosting peers) counts; a seat joined to another's
//! host has no world to count and says so.

use crate::session::View;
use bevy::prelude::*;
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use treadcore_brain::ledger::{census_weights, ScoreWeights, Tally, Term, BASE_TERMS};
use treadcore_sim::{PlayerId, Tick, World, TICK_HZ};

/// How long a feed line stays, and how many are shown.
const FEED_FOR: Duration = Duration::from_secs(5);
const FEED_LINES: usize = 8;
/// The bars of the score's line over the match.
const BARS: usize = 60;
/// A term's change is shown once it adds up to this much: a step for a counted thing; for a share of the match (ground
/// held, the guns' life), which moves a little every second, once it has moved a quarter.
const SHOW_STEP: f32 = 0.05;
const SHOW_SHARE: f32 = 0.25;
const SHARES: [&str; 6] = ["held", "castle", "pillbox life", "turret longest", "turret rate", "guns ready"];

/// The count and what it has shown, kept in the window's View (a new round is a new View, so a new count).
#[derive(Default)]
pub struct Feed {
    tally: Option<Tally>,
    k: Option<ScoreWeights>,
    last_tick: Tick,
    /// My terms and my team's a seat, as of the last look.
    pub mine: Vec<Term>,
    pub team: Vec<f32>,
    /// What each of my terms has moved since the feed last said so.
    unseen: Vec<f32>,
    /// The feed: when, what, and whether it was a gain.
    pub lines: VecDeque<(Instant, String, bool)>,
    /// My score and my team's a seat, once a game second.
    pub history: Vec<(f32, f32)>,
    /// Shown: looked at every tick; hidden, once a second (the history's).
    pub shown: bool,
}

fn sum(r: &[Term]) -> f32 {
    // The census's order: the base terms, then the rewards, each folded as ledger.rs folds them.
    r.iter().take(BASE_TERMS).fold(0.0, |a, t| a + t.value) + r.iter().skip(BASE_TERMS).fold(0.0, |a, t| a + t.value)
}

impl Feed {
    /// After each step of the host's world: hear its events, and look at the terms.
    pub fn hear(&mut self, w: &World, me: PlayerId) {
        if self.tally.is_none() || w.tick < self.last_tick {
            *self = Feed { shown: self.shown, ..Feed::default() };
            self.tally = Some(Tally::new(w));
            self.k = Some(census_weights());
        }
        self.last_tick = w.tick;
        let (Some(tally), Some(k)) = (self.tally.as_mut(), self.k.as_ref()) else { return };
        tally.hear(w);
        let second = w.tick % TICK_HZ as Tick == 0;
        if !self.shown && !second {
            return;
        }
        let rows = tally.terms_now(w, k);
        let Some(mine) = rows.get(me as usize) else { return };
        let my_team = w.team_of(me);
        let mates: Vec<&Vec<Term>> = rows.iter().enumerate().filter(|(s, _)| w.team_of(*s as PlayerId) == my_team).map(|(_, r)| r).collect();
        let n = mates.len().max(1) as f32;
        self.team = (0..mine.len()).map(|j| mates.iter().map(|r| r[j].value).sum::<f32>() / n).collect();
        if self.unseen.len() != mine.len() {
            self.unseen = vec![0.0; mine.len()];
            self.mine = mine.iter().map(|t| Term { value: 0.0, count: 0.0, ..*t }).collect();
        }
        let now = Instant::now();
        for (j, t) in mine.iter().enumerate() {
            self.unseen[j] += t.value - self.mine[j].value;
            let step = if SHARES.contains(&t.name) { SHOW_SHARE } else { SHOW_STEP };
            if self.unseen[j].abs() >= step {
                let v = self.unseen[j];
                self.lines.push_back((now, format!("{:+.2} {}", v, t.name), v > 0.0));
                self.unseen[j] = 0.0;
            }
        }
        self.mine = mine.clone();
        while self.lines.len() > FEED_LINES {
            self.lines.pop_front();
        }
        if second {
            let team_score = mates.iter().map(|r| sum(r)).sum::<f32>() / n;
            self.history.push((sum(mine), team_score));
        }
    }

    pub fn counting(&self) -> bool {
        self.tally.is_some()
    }
}

/// Whether the panel is up; kept across rounds.
#[derive(Resource, Default)]
pub struct Shown(pub bool);

#[derive(Component)]
struct Panel;
#[derive(Component)]
struct Totals;
#[derive(Component)]
struct FeedLine(usize);
#[derive(Component)]
struct Bar(usize, bool);

pub struct RewardsPlugin;

impl Plugin for RewardsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>().add_systems(Startup, setup).add_systems(Update, (toggle, draw).chain());
    }
}

const INK: Color = Color::srgb(0.92, 0.9, 0.8);
const GAIN: Color = Color::srgb(0.45, 0.9, 0.45);
const LOSS: Color = Color::srgb(0.95, 0.45, 0.4);
const ME: Color = Color::srgb(0.95, 0.75, 0.3);
const TEAM: Color = Color::srgb(0.45, 0.65, 0.95);

fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(220.0),
                top: Val::Px(crate::hud::TOP + 8.0),
                width: Val::Px(300.0),
                padding: UiRect::all(Val::Px(6.0)),
                flex_direction: FlexDirection::Column,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.06, 0.78)),
            ZIndex(5),
            Panel,
        ))
        .with_children(|p| {
            p.spawn((Text::new(""), TextFont { font_size: 11.0, ..default() }, TextColor(INK), Totals));
            // The score over the match: mine above, my team's a seat below.
            for mine in [true, false] {
                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, height: Val::Px(24.0), margin: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|row| {
                    for i in 0..BARS {
                        row.spawn((Node { width: Val::Px(4.0), height: Val::Percent(0.0), margin: UiRect::right(Val::Px(0.5)), ..default() }, BackgroundColor(if mine { ME } else { TEAM }), Bar(i, mine)));
                    }
                });
            }
            for i in 0..FEED_LINES {
                p.spawn((Text::new(""), TextFont { font_size: 12.0, ..default() }, TextColor(GAIN), FeedLine(i)));
            }
        });
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, bind: Res<crate::keys::Keys>, mut shown: ResMut<Shown>, mut view: ResMut<View>) {
    if !view.keys_taken() && keys.just_pressed(bind.key(crate::keys::Action::Rewards)) {
        shown.0 = !shown.0;
    }
    if view.rewards.shown != shown.0 {
        view.rewards.shown = shown.0;
    }
}

/// The totals' text: my score and my team's, then each term of mine that is not nothing.
pub fn totals(f: &Feed, key: &str) -> String {
    if !f.counting() {
        return format!("REWARDS ({})\nthe score is counted where the world is: the host's window", key);
    }
    let me: f32 = sum(&f.mine);
    let team: f32 = f.team.iter().take(BASE_TERMS).fold(0.0, |a, v| a + v) + f.team.iter().skip(BASE_TERMS).fold(0.0, |a, v| a + v);
    let mut s = format!("REWARDS ({})   you {:.2}   team {:.2} a seat\n", key, me, team);
    s.push_str("kind             count x weight =  you   team\n");
    for (j, t) in f.mine.iter().enumerate() {
        let tm = f.team.get(j).copied().unwrap_or(0.0);
        if t.value == 0.0 && tm == 0.0 {
            continue;
        }
        s.push_str(&format!("{:<15} {:>6.1} x {:>5.2} = {:>5.2} {:>6.2}\n", t.name, t.count, t.weight, t.value, tm));
    }
    s
}

fn draw(
    shown: Res<Shown>,
    view: Res<View>,
    bind: Res<crate::keys::Keys>,
    mut panel: Query<&mut Node, (With<Panel>, Without<Bar>)>,
    mut text: Query<&mut Text, (With<Totals>, Without<FeedLine>)>,
    mut lines: Query<(&FeedLine, &mut Text, &mut TextColor), Without<Totals>>,
    mut bars: Query<(&Bar, &mut Node), Without<Panel>>,
) {
    let Ok(mut node) = panel.single_mut() else { return };
    let want = if shown.0 { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
    if !shown.0 {
        return;
    }
    let f = &view.rewards;
    if let Ok(mut t) = text.single_mut() {
        let s = totals(f, &crate::keys::label(bind.key(crate::keys::Action::Rewards)));
        if t.0 != s {
            t.0 = s;
        }
    }
    let now = Instant::now();
    let live: Vec<&(Instant, String, bool)> = f.lines.iter().filter(|(at, _, _)| now.duration_since(*at) < FEED_FOR).collect();
    for (FeedLine(i), mut t, mut c) in lines.iter_mut() {
        match live.iter().rev().nth(*i) {
            Some((at, s, gain)) => {
                let fade = 1.0 - now.duration_since(*at).as_secs_f32() / FEED_FOR.as_secs_f32();
                let base = if *gain { GAIN } else { LOSS };
                c.0 = base.with_alpha(fade.clamp(0.0, 1.0));
                if &t.0 != s {
                    t.0 = s.clone();
                }
            }
            None => {
                if !t.0.is_empty() {
                    t.0.clear();
                }
            }
        }
    }
    // The match in BARS: each bar the score at its share of the match, the tallest of both the top.
    let h = &f.history;
    let top = h.iter().map(|(a, b)| a.max(*b)).fold(1.0f32, f32::max);
    for (Bar(i, mine), mut n) in bars.iter_mut() {
        let v = if h.is_empty() { 0.0 } else { let k = (*i * h.len() / BARS).min(h.len() - 1); if *mine { h[k].0 } else { h[k].1 } };
        let pct = if h.len() < BARS && *i >= h.len() { 0.0 } else { (v.max(0.0) / top * 100.0).clamp(0.0, 100.0) };
        if n.height != Val::Percent(pct) {
            n.height = Val::Percent(pct);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use treadcore_sim::{Scenario, World};

    /// The panel's count is the census's: a hosted match stepped with the rules' bots, the feed heard every tick, and
    /// at the end its terms for every seat are `Tally::records`' scores, to the bit.
    #[test]
    fn the_feed_scores_what_the_census_scores() {
        let mut w = World::new(Scenario { swarm_interval: 0, ..Scenario::bots(4) }.with_teams(2));
        let mut bots: Vec<(PlayerId, Box<dyn treadcore_brain::Brain>)> = (0..4).map(|i| (i as PlayerId, treadcore_brain::fleet::brain(i, i as u64, false))).collect();
        let mut feed = Feed { shown: true, ..Feed::default() };
        let mut census = Tally::new(&w);
        let mut gains = 0;
        while w.tick < 90 * TICK_HZ as Tick && !w.over {
            let orders = treadcore_brain::run_bots(&w, &mut bots);
            w.step(&orders);
            census.hear(&w);
            feed.hear(&w, 0);
            gains += feed.lines.iter().filter(|(_, _, g)| *g).count().min(1);
        }
        let k = census_weights();
        let genomes: Vec<(PlayerId, treadcore_brain::ledger::Genome)> = (0..4).map(|p| (p as PlayerId, treadcore_brain::ledger::Genome::of(&Default::default(), 0, "x", None))).collect();
        let records = census.records(&w, "m", &genomes, &k);
        assert_eq!(sum(&feed.mine).to_bits(), records[0].score.to_bits(), "seat 0: the panel's score is the census's");
        assert!(feed.history.len() >= 89);
        assert!(gains > 0, "something was paid in ninety seconds");
        assert!(totals(&feed, "I").starts_with("REWARDS (I)"));
    }
}
