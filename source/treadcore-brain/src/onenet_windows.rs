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
use treadcore_sim::map::{Map, Terrain};

pub const SIDE: usize = 64;
pub const COUNT: usize = 256;
pub const MAGIC: &[u8; 8] = b"TCWIN1\0\0";
/// A window is kept when at least this share of it can be driven: a tank must have somewhere to be.
pub const MIN_OPEN: f32 = 0.4;
const SEED: u64 = 0x5c20_1217;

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
    let src = sources();
    let mut d = Dice(SEED.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut out = Vec::new();
    let mut turn = 0usize;
    while out.len() < COUNT {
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
}
