//! THE GAME'S GROUND IN THE ARENA (Paul, 17 December 2026: "uniformity, unity, perhaps even something like scrolling
//! terrain for the windows. I don't want to slow down the computation, but we do need them to represent the same
//! world."). Crucible's duels were fought on an open 64-tile square with six round pillars, six round groves and three
//! bars of wall: whiskers and arcs met something in about 1% of its steps against 35% in the game, and the route was
//! walled off 0.5% of the time against 34%. This cuts the game's own ground into 64 x 64 windows -- every map the
//! census plays (MAP=all: every map file but the world's, and a generated map) -- and writes them for crucible, which
//! lays one under each duel (turned and mirrored by the dice: the scrolling), so the arena's walls, water, bridges,
//! roads and forest are the game's.
//!
//!   ONENET_WINDOWS=crucible/windows.bin cargo test -p treadcore-brain --release onenet_windows -- --ignored --nocapture
//!
//! The file (magic TCWIN1, then the count and the side, 64): each window's tiles, two to a byte (the low nibble first,
//! west to east, north row first), each the map's own Terrain number (map.rs), so crucible reads the ground as the
//! game does: Water, Wall and Concrete stop a tank; Forest, Wall and Concrete stop a flat shot; Road and Pad are
//! fast, Forest slow.
//!
//! THE SMALL PROVING GROUND'S SHARE (Paul, 17 December 2026: "a very specific small 64 x 64 map with all the
//! features"): maps/proving64.map is one window whole, so it is not drawn in the turn of the sources; the last
//! `PROVING_SHARE` windows (32 of the 256, one in eight) are it, in its eight turns (four quarter turns, each as it is
//! and mirrored), four of each. The first 224 are the 224 the file held before. Its crates are not ground and are not in
//! the file; its walls are the game's Wall, which crucible's gun brings down as the game's does (WALL_GAP).
use treadcore_sim::map::{Map, Terrain};

pub const SIDE: usize = 64;
pub const COUNT: usize = 256;
pub const MAGIC: &[u8; 8] = b"TCWIN1\0\0";
/// A window is kept when at least this share of it can be driven: a tank must have somewhere to be.
pub const MIN_OPEN: f32 = 0.4;
const SEED: u64 = 0x5c20_1217;
/// The windows of the small proving ground, at the end of the file.
pub const PROVING_SHARE: usize = 32;
/// Its file's stem.
pub const PROVING: &str = "proving64";

/// A square window in one of its eight turns: `k` quarter turns clockwise, then mirrored west to east when `k >= 4`.
pub fn turn(t: &[u8], k: usize) -> Vec<u8> {
    let mut out = vec![0u8; SIDE * SIDE];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (mut sx, mut sy) = (x, y);
            if k >= 4 {
                sx = SIDE - 1 - sx;
            }
            for _ in 0..k % 4 {
                let (a, b) = (sy, SIDE - 1 - sx);
                sx = a;
                sy = b;
            }
            out[y * SIDE + x] = t[sy * SIDE + sx];
        }
    }
    out
}

/// The census's MAP=all, in its order: every map file under maps/ and one folder down but the world's, then `gen`.
pub fn sources() -> Vec<(String, Option<Map>)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../maps");
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for dir in std::iter::once(root.clone()).chain(std::fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_dir())) {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if p.extension().map(|x| x == "map").unwrap_or(false) && !name.starts_with("._") && !p.ends_with("world/world.map") {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut v: Vec<(String, Option<Map>)> =
        files.iter().map(|p| (p.file_stem().unwrap().to_string_lossy().to_string(), Some(Map::from_text(&std::fs::read_to_string(p).unwrap()).unwrap_or_else(|e| panic!("{}: {}", p.display(), e))))).collect();
    v.push(("generated".to_string(), None));
    v
}

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 11) % n.max(1) as u64) as usize
    }
}

/// One window of a map at (x0, y0): its terrain numbers, row by row.
pub fn cut(map: &Map, x0: usize, y0: usize) -> Vec<u8> {
    let mut t = Vec::with_capacity(SIDE * SIDE);
    for y in y0..y0 + SIDE {
        for x in x0..x0 + SIDE {
            t.push(map.at_tile(x, y) as u8);
        }
    }
    t
}

/// The share of a window a tank can drive on.
pub fn open_share(t: &[u8]) -> f32 {
    t.iter().filter(|c| Terrain::from_u8(**c).passable()).count() as f32 / t.len() as f32
}

/// COUNT windows, the sources in turn (a generated map a new seed each turn), each at an offset drawn until at least
/// MIN_OPEN of it can be driven. The same windows every time: the dice are fixed.
pub fn windows() -> Vec<(String, Vec<u8>)> {
    let all = sources();
    let proving = all.iter().find(|(n, _)| n == PROVING).and_then(|(_, m)| m.clone()).expect("maps/proving64.map");
    let src: Vec<(String, Option<Map>)> = all.into_iter().filter(|(n, _)| n != PROVING).collect();
    let mut d = Dice(SEED.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut out = Vec::new();
    let mut turn = 0usize;
    while out.len() < COUNT - PROVING_SHARE {
        let (name, map) = &src[turn % src.len()];
        let generated;
        let map = match map {
            Some(m) => m,
            None => {
                generated = Map::generate(0x6e00_0000 + turn as u64);
                &generated
            }
        };
        turn += 1;
        if map.w < SIDE || map.h < SIDE {
            continue;
        }
        for _ in 0..64 {
            let (x0, y0) = (d.below(map.w - SIDE + 1), d.below(map.h - SIDE + 1));
            let t = cut(map, x0, y0);
            if open_share(&t) >= MIN_OPEN {
                out.push((format!("{} {} {}", name, x0, y0), t));
                break;
            }
        }
    }
    let whole = cut(&proving, 0, 0);
    for i in 0..PROVING_SHARE {
        out.push((format!("{} turn {}", PROVING, i % 8), self::turn(&whole, i % 8)));
    }
    out
}

pub fn file_bytes(ws: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(MAGIC);
    b.extend_from_slice(&(ws.len() as u32).to_le_bytes());
    b.extend_from_slice(&(SIDE as u32).to_le_bytes());
    for (_, t) in ws {
        for pair in t.chunks(2) {
            b.push((pair[0] & 15) | ((pair[1] & 15) << 4));
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn onenet_windows() {
        let path = std::env::var("ONENET_WINDOWS").expect("ONENET_WINDOWS: where to write the windows");
        let ws = windows();
        std::fs::write(&path, file_bytes(&ws)).unwrap();
        let mut count = [0usize; 10];
        for (_, t) in &ws {
            for c in t {
                count[*c as usize] += 1;
            }
        }
        let all: usize = count.iter().sum();
        println!("windows: {} of {} x {} at {}", ws.len(), SIDE, SIDE, path);
        for (k, n) in count.iter().enumerate() {
            println!("  {:<9} {:5.1}%", format!("{:?}", Terrain::from_u8(k as u8)), 100.0 * *n as f32 / all as f32);
        }
        let mut per: std::collections::BTreeMap<String, usize> = Default::default();
        for (n, _) in &ws {
            *per.entry(n.split(' ').next().unwrap().to_string()).or_default() += 1;
        }
        println!("  from {:?}", per);
    }

    #[test]
    fn every_window_is_driven_on_and_the_file_says_it_whole() {
        let ws = windows();
        assert_eq!(ws.len(), COUNT);
        assert!(ws.iter().all(|(_, t)| t.len() == SIDE * SIDE && open_share(t) >= MIN_OPEN && t.iter().all(|c| *c <= 9)));
        let b = file_bytes(&ws);
        assert_eq!(b.len(), 16 + COUNT * SIDE * SIDE / 2);
        // A tile read back from its nibble is the tile.
        let (k, i) = (17, 64 * 33 + 9);
        let byte = b[16 + k * SIDE * SIDE / 2 + i / 2];
        assert_eq!(if i % 2 == 0 { byte & 15 } else { byte >> 4 }, ws[k].1[i]);
    }

    /// The proving ground's share: the last 32 windows, its eight turns four times over. The ground is the same turned
    /// half round (scripts/proving64.py), so the eight turns are four different windows; four quarter turns come back
    /// to the start.
    #[test]
    fn the_proving_ground_is_one_window_in_eight_in_its_eight_turns() {
        let ws = windows();
        let tail = &ws[COUNT - PROVING_SHARE..];
        assert!(tail.iter().all(|(n, _)| n.starts_with(PROVING)));
        assert!(ws[..COUNT - PROVING_SHARE].iter().all(|(n, _)| !n.starts_with(PROVING)));
        let turns: std::collections::BTreeSet<Vec<u8>> = tail.iter().map(|(_, t)| t.clone()).collect();
        assert_eq!(turns.len(), 4);
        assert_eq!(turn(&tail[0].1, 2), tail[0].1, "a half turn is the ground itself");
        let t = &tail[0].1;
        assert_eq!(&turn(&turn(&turn(&turn(t, 1), 1), 1), 1), t);
        assert_eq!(&turn(&turn(t, 4), 4), t);
    }
}
