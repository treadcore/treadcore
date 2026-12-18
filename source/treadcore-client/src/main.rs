//! treadcore -- the window.
//!
//! An overhead view of the island, the player's tank, the drones it has
//! up, and the telemetry the drones send back, drawn as an overlay on the
//! world: a ring where the interceptors hold station, a line from each
//! drone to its tank coloured by link quality, a disc where the recon
//! drone can see, an arc for every shell in the air.
//!
//! Three modes, by flag:
//!   --solo   this process hosts; three bots fill the other seats.
//!   --lan    this process joins the lobby on the LAN, helps elect a host,
//!            then either hosts (bots in empty seats) or plays as a client.
//!   neither  and no other flag: the launch menu, which starts one of these.
//!
//! The world is simulated here only when this process is the host. A
//! client draws the last observation it received and sends orders; the
//! one thing it runs itself is its own tank, driven ahead of the
//! snapshots and corrected by each (treadcore-net's Predictor). See
//! treadcore-net for the protocol.

// Bevy systems take their resources and queries as arguments, and the
// queries are long types; both lints count what Bevy asks for.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod menu;
mod hud;
mod battlefield;
mod chat;
mod commander;
mod goal;
mod input;
mod keys;
mod metal;
mod proposals;
mod render;
mod rewards;
mod session;
mod sound;
mod speed;
mod tune;
mod voxel;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowPosition, WindowResolution};
use treadcore_sim::TICK_HZ;

/// The default match's map (`maps/naval.map`), built in so an installed
/// window has it.
pub const NAVAL_MAP: &str = include_str!("../../../maps/naval.map");
/// The maps carried in the program, by name, so `--map NAME` and the menu work from anywhere: an
/// app on a Mac starts in no particular directory. "island" is generated, and is not here.
pub const MAPS: &[(&str, &str)] = &[
    ("naval", NAVAL_MAP),
    ("industry", include_str!("../../../maps/industry.map")),
    ("world", include_str!("../../../maps/world/world.map")),
    ("europe", include_str!("../../../maps/world/europe.map")),
    ("atlantic", include_str!("../../../maps/world/atlantic.map")),
    ("big-lizard", include_str!("../../../maps/prior-art/big-lizard.map")),
    ("fortress-isles", include_str!("../../../maps/prior-art/fortressisles2.map")),
    ("constanine", include_str!("../../../maps/prior-art/constanine.map")),
    ("fidos-airstrip", include_str!("../../../maps/prior-art/fidos-airstrip.map")),
];
/// The menu's order: its first three are named by hand, the rest as they are.
pub const MAP_NAMES: &[&str] = &["naval", "island", "industry", "world", "europe", "atlantic", "big-lizard", "fortress-isles", "constanine", "fidos-airstrip"];


/// Pixels per tile at zoom 1.
pub const TILE: f32 = 8.0;

#[derive(Resource, Clone, Debug)]
pub struct Args {
    pub lan: bool,
    pub name: String,
    pub game: String,
    pub want: usize,
    pub peers: Vec<String>,
    pub seed: u64,
    pub swarm: u32,
    /// Seats in a solo or hosted match, 1 to 16; bots fill what people do not.
    pub players: usize,
    /// The text of a map file (`--map FILE`), checked at start.
    pub map: Option<String>,
    /// Deal the seats into this many teams; 0 is everyone alone.
    pub teams: usize,
    /// Teams of unequal sizes, in seat order; empty deals `teams` round robin.
    pub team_sizes: Vec<usize>,
    /// An introducer ("host:port") for peers no broadcast reaches.
    pub introducer: Option<String>,
    /// Shout on the LAN while looking (`--no-beacon` turns it off).
    pub beacon: bool,
    /// A file holding this peer's id across restarts (`--identity`).
    pub identity: Option<String>,
    /// The match's time limit in game seconds, when hosting (`--seconds`).
    pub seconds: Option<u64>,
    /// Where the window opens and how big, `--window X,Y,W,H` in pixels:
    /// for tiling several clients on one screen (`make quad`).
    pub window: Option<[i32; 4]>,
    /// Start with the sound off (`--mute`; M toggles it in play).
    pub mute: bool,
    /// Give a map with no structures an economy (`--industry`).
    pub industry: bool,
    /// Times a destroyed tank may come back, when this window hosts
    /// (`--respawns N|unlimited`; V in play).
    pub respawns: u8,
    /// Where the key bindings are kept (`--keys FILE`; else the config
    /// directory's treadcore/keys).
    pub keys: Option<String>,
    /// How many of the bot seats are rookies (`--rookies N`,
    /// PLAYABILITY item 9): the first N after the people.
    pub rookies: usize,
    /// How well the bots against the person play (`--skill 0..1`, the
    /// brain's weight `skill`, LR 67): 1 in full, 0 a rookie's; the
    /// person's allies always in full.
    pub skill: f32,
    /// How many of the bot seats are wingmen (`--wingmen N`, step 11a):
    /// the first N after the people, each following the player, asking
    /// to join the player's side and fighting beside it.
    pub wingmen: usize,
    /// Sixteen seats as three base-building teams of five and one aggro
    /// bot alone (`--fleets`; `treadcore-brain::fleet`): the player
    /// leads team 0, assisted by a builder, a guard and two wingmen.
    pub fleets: bool,
    /// The bots' weights and capabilities, from a file (`--weights FILE`;
    /// `treadcore-brain::weights`, roadmap 12c): every Commander the
    /// window deals plays by them.
    pub weights: Option<String>,
    /// My side's chassis (`--style bulwark|strider|rattler`; T in play):
    /// how this window draws its own side's tanks (battlefield.rs).
    pub style: voxel::TankStyle,
    /// Start with the bot driving my tank (`--autopilot`; O in play).
    pub autopilot: bool,
    /// The autopilot drives with this bot style's brain instead of the
    /// rules' Commander (`--autopilot-style pilot`: the net alone at the
    /// wheel of my own tank; Paul, 17 December). None: the Commander.
    pub autopilot_style: Option<&'static treadcore_brain::styles::Style>,
    /// Bot teammates and rivals as plain RuleBots, not fleet roles
    /// (`--plain-bots`).
    pub plain_bots: bool,
    /// Which named bot style each team plays (`--bots TEAM=STYLES`, `--bots all=STYLES`; styles.rs):
    /// a style by number or name, or several, one a seat in turn. No word for a team: style 0.
    pub bots: Vec<(Option<usize>, Vec<&'static treadcore_brain::styles::Style>)>,
    /// The game's speed asked for (`--speed 1|2|4`, `SPEED`; ` in play).
    pub speed: f32,
    /// A learned tank from a file for every bot seat not on my side (`--brain-file nets/map7.bin`;
    /// the plan of 2 November, chapter 14: the game-side slot). My own side's bots stay the rules,
    /// so the wingmen still follow. Off unless asked.
    pub brain_file: Option<String>,
}

fn parse_args() -> Args {
    let mut a = Args {
        lan: false,
        // USER on Unix, USERNAME on Windows.
        name: std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| treadcore_sim::lingo::GEEKER.into()),
        game: "treadcore".into(),
        want: 4,
        peers: vec![],
        seed: 0x7EAD_C0DE,
        swarm: 45 * TICK_HZ,
        players: treadcore_sim::MAX_PLAYERS,
        // The default match is the naval one: three teams, every tank
        // at sea on a landing craft, respawns without limit (the match
        // ends on its fifteen minutes; Paul's quad ran out of tanks at
        // three each). `--map island` is the generated island, `--teams
        // 0` everyone alone, `--respawns 0` the prior art's elimination.
        map: Some(NAVAL_MAP.into()),
        teams: 3,
        team_sizes: Vec::new(),
        introducer: None,
        beacon: true,
        identity: None,
        seconds: None,
        window: None,
        mute: false,
        industry: false,
        respawns: treadcore_sim::RESPAWNS_UNLIMITED,
        rookies: 0,
        skill: 1.0,
        wingmen: 0,
        fleets: false,
        weights: None,
        keys: None,
        style: voxel::TankStyle::default(),
        autopilot: false,
        autopilot_style: None,
        plain_bots: false,
        brain_file: None,
        bots: Vec::new(),
        speed: std::env::var("SPEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0),
    };
    let mut it = std::env::args().skip(1);
    while let Some(f) = it.next() {
        let mut val = || it.next().unwrap_or_default();
        match f.as_str() {
            "--lan" => a.lan = true,
            "--solo" => a.lan = false,
            "--name" => a.name = val(),
            "--game" => a.game = val(),
            "--want" => a.want = val().parse().unwrap_or(4),
            "--peer" => a.peers.push(val()),
            "--seed" => {
                let v = val();
                a.seed = v.strip_prefix("0x").and_then(|h| u64::from_str_radix(h, 16).ok()).or_else(|| v.parse().ok()).unwrap_or(a.seed);
            }
            "--swarm" => a.swarm = val().parse::<u32>().unwrap_or(45) * TICK_HZ,
            "--players" => a.players = val().parse::<usize>().unwrap_or(treadcore_sim::MAX_PLAYERS).clamp(1, treadcore_sim::MAX_PLAYERS),
            "--teams" => a.teams = val().parse().unwrap_or(0),
            // Teams of unequal sizes, seat by seat: `--team-sizes 2,2,4,8`.
            "--team-sizes" => {
                a.team_sizes = val().split(',').filter_map(|n| n.trim().parse().ok()).collect();
                a.teams = a.team_sizes.len();
            }
            "--introducer" => a.introducer = Some(val()),
            "--no-beacon" => a.beacon = false,
            "--identity" => a.identity = Some(val()),
            "--seconds" => a.seconds = val().parse().ok(),
            "--mute" => a.mute = true,
            "--industry" => a.industry = true,
            "--respawns" => {
                let w = val();
                match treadcore_sim::parse_respawns(&w) {
                    Some(n) => a.respawns = n,
                    None => eprintln!("{} (going on without respawns)", treadcore_sim::chair::usage("treadcore", &format!("--respawns {}: a number or unlimited", w))),
                }
            }
            "--rookies" => a.rookies = val().parse().unwrap_or(0),
            "--skill" => a.skill = val().parse().unwrap_or(1.0),
            "--wingmen" => a.wingmen = val().parse().unwrap_or(0),
            "--fleets" => a.fleets = true,
            "--weights" => a.weights = Some(val()),
            "--autopilot" => a.autopilot = true,
            "--autopilot-style" => {
                let w = val();
                match treadcore_brain::styles::find(&w) {
                    Some(s) => a.autopilot_style = Some(s),
                    None => {
                        eprintln!("{}", treadcore_sim::chair::usage("treadcore", &format!("--autopilot-style: no style {:?}: {}", w, treadcore_brain::styles::names())));
                        std::process::exit(2)
                    }
                }
            }
            "--plain-bots" => a.plain_bots = true,
            "--brain-file" => a.brain_file = Some(val()),
            "--bots" => {
                let w = val();
                let parsed = w.split_once('=').ok_or_else(|| format!("--bots wants TEAM=STYLES, as 1=raider or all=1,2,6: {}", treadcore_brain::styles::names())).and_then(|(team, list)| {
                    let team = if team == "all" { None } else { Some(team.parse::<usize>().map_err(|_| format!("--bots: no team {:?}", team))?) };
                    Ok((team, treadcore_brain::styles::parse_list(list)?))
                });
                match parsed {
                    Ok(b) => a.bots.push(b),
                    Err(e) => eprintln!("{} (going on without it)", e),
                }
            }
            "--speed" => a.speed = val().trim_end_matches('x').parse().unwrap_or(1.0),
            "--style" => {
                let w = val();
                match voxel::TankStyle::from_word(&w) {
                    Some(s) => a.style = s,
                    None => eprintln!("{} (going on with {})", treadcore_sim::chair::usage("treadcore", &format!("no tank style {}: bulwark, strider or rattler", w)), a.style.word()),
                }
            }
            "--keys" => a.keys = Some(val()),
            "--write-sounds" => {
                // Every sound the window makes, as WAV files, and out:
                // no window, no audio device (`make sounds`).
                let dir = val();
                if let Err(e) = sound::write_all(&dir) {
                    eprintln!("treadcore: write-sounds {}: {}", dir, e);
                    std::process::exit(2)
                }
                std::process::exit(0)
            }
            "--window" => {
                let v: Vec<i32> = val().split(',').filter_map(|n| n.trim().parse().ok()).collect();
                if let [x, y, w, h] = v[..] {
                    a.window = Some([x, y, w.max(320), h.max(240)]);
                } else {
                    eprintln!("{}", treadcore_sim::chair::usage("treadcore", "--window wants X,Y,W,H"));
                    std::process::exit(2)
                }
            }
            "--map" => {
                let path = val();
                // The generated island, the old default, by name.
                if path == "island" || path == "generated" {
                    a.map = None;
                    continue;
                }
                if let Some((_, text)) = MAPS.iter().find(|(n, _)| *n == path) {
                    a.map = Some(text.to_string());
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
                    eprintln!("{}", treadcore_sim::chair::usage("treadcore", &format!("map {}: {}", path, e)));
                    std::process::exit(2)
                });
                if let Err(e) = treadcore_sim::Map::from_text(&text) {
                    eprintln!("{}", treadcore_sim::chair::usage("treadcore", &format!("map {}: {}", path, e)));
                    std::process::exit(2)
                }
                a.map = Some(text);
            }

            "-h" | "--help" => {
                println!("treadcore [--solo | --lan] [--name N] [--game G] [--want N] [--peer HOST:PORT] [--introducer HOST:PORT] [--no-beacon] [--identity FILE] [--seed S] [--seconds N] [--window X,Y,W,H] [--swarm SECONDS] [--players 1..16] [--teams N] [--rookies N] [--skill 0..1] [--wingmen N] [--fleets] [--weights FILE] [--style bulwark|strider|rattler] [--autopilot] [--autopilot-style STYLE] [--plain-bots] [--speed 1|2|4] [--keys FILE] [--map FILE|island] [--industry] [--respawns N|unlimited] [--mute] [--write-sounds DIR]");


                std::process::exit(0);
            }
            // The server's lobby flags, which run.sh passes to a LAN
            // window too: the host's business, skipped with their value.
            "--defenders" | "--game-type" => {
                val();
            }
            // Anything else that looks like a flag is a typo: said
            // kindly, and the window goes on without it.
            other if other.starts_with('-') => {
                eprintln!("{} (going on without it)", treadcore_sim::chair::usage("treadcore", &format!("unknown flag {}", other)));
            }
            _ => {}
        }
    }
    a
}

fn main() {
    if std::env::args().len() == 1 {
        return menu::run();
    }
    let args = parse_args();
    if let Some(path) = &args.weights {
        match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| treadcore_brain::weights::Settings::parse(&t).map_err(|e| e.to_string())) {
            Ok(s) => treadcore_brain::fleet::set_settings(s),
            Err(e) => {
                eprintln!("{}", treadcore_sim::chair::usage("treadcore", &format!("--weights {}: {}", path, e)));
                std::process::exit(2)
            }
        }
    }
    // `name` is the Wayland app_id and the X11 WM_CLASS: it must match the
    // desktop entry make install writes (org.treadcore.treadcore.desktop)
    // for launchers and taskbars to give the window its name and icon.
    let mut window = Window { title: "treadcore".into(), name: Some("org.treadcore.treadcore".into()), present_mode: PresentMode::AutoVsync, ..default() };
    if let Some([x, y, w, h]) = args.window {
        window.title = format!("treadcore -- {}", args.name);
        window.position = WindowPosition::At(IVec2::new(x, y));
        window.resolution = WindowResolution::new(w as u32, h as u32);
    }
    let muted = args.mute;
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                .set(bevy::log::LogPlugin {
                    filter: std::env::var("RUST_LOG").unwrap_or_else(|_| "info,wgpu=error,naga=warn,bevy_render=warn,bevy_app=warn".into()),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.07)))
        .insert_resource(Time::<Fixed>::from_hz(TICK_HZ as f64))
        .insert_resource(keys::Keys::load(args.keys.as_ref().map(std::path::PathBuf::from).or_else(keys::Keys::default_path)))
        .add_plugins(speed::SpeedPlugin { want: args.speed })
        .insert_resource(args)
        .add_plugins((session::SessionPlugin, render::RenderPlugin, hud::HudPlugin, input::InputPlugin, sound::SoundPlugin { muted }, commander::CommanderPlugin, goal::GoalPlugin, tune::TunePlugin, battlefield::BattlefieldPlugin, rewards::RewardsPlugin))
        .run();
}

/// Tile coordinates (y down, as the sim has them) to screen (y up): the
/// map hangs below the x axis, so no map height is needed and a map of
/// any size draws the same way.
pub fn to_screen(p: treadcore_sim::V2) -> Vec2 {
    Vec2::new(p.x * TILE, -p.y * TILE)
}

pub fn to_tile(p: Vec2) -> treadcore_sim::V2 {
    treadcore_sim::V2::new(p.x / TILE, -p.y / TILE)
}


/// Seat colours. Sixteen players spaced round the hue circle, the first
/// four as they always were, and the swarm in red.
pub fn player_color(p: treadcore_sim::PlayerId) -> Color {
    match p {
        // Seat 0 was sky blue, which is the river's cyan a shade over;
        // a violet blue reads against water and grass both.
        0 => Color::srgb(0.55, 0.58, 1.0),
        1 => Color::srgb(1.0, 0.80, 0.30),
        2 => Color::srgb(0.55, 1.0, 0.55),
        3 => Color::srgb(0.95, 0.55, 1.0),
        p if (p as usize) < treadcore_sim::MAX_PLAYERS => {
            // Seats 4..16: golden-angle steps round the hue circle, so
            // neighbours in seat order are far apart in colour.
            let hue = ((p as f32 - 4.0) * 137.5 + 20.0) % 360.0;
            Color::hsl(hue, 0.7, 0.62)
        }
        _ => Color::srgb(1.0, 0.25, 0.20),
    }
}

