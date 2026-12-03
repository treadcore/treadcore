//! ONE NET, TWO TARGETS (orrery's docs/one-net-plan.md, phase U1; Paul, 3 December 2026: "we want to unify them, to
//! use the same data. to run in a GPU environemnt or CPU ... use the same net. and coefficients", then "yes one
//! weights for both, they both update"). crucible's net, run on the CPU: the same shape, the same weights in the
//! same order, the same arithmetic, so a champion of the GPU islands plays here as it played there.
//!
//! The net is crucible's `think`: NIN inputs, two hidden layers of H, NOUT outputs, `tanh` after every layer,
//! each sum begun at the bias and grown by fused multiply-adds in input order (`fmaf` there, `mul_add` here).
//! The weights, row-major, as crucible keeps them: W1 (H rows of NIN), b1, W2 (H of H), b2, W3 (NOUT of H), b3.
//!
//! THE FILE, `TCNET2`: eight bytes of magic, then four little-endian u32 (the spec's version, NIN, H, NOUT),
//! then the weights as f32. A crucible champion is the weights alone (no header); `load` reads either, the
//! bare file's shape found from its length among crucible's kinds, as crucible's own `dims_of` does.
//!
//! PARITY (U1's confirming result: "equal to 1e-5 on 1,000 random inputs"): `fixture` writes a net and inputs
//! from a seed; crucible's `--parity-net FIXTURE OUT` runs them through the GPU's `think` and writes its outputs;
//! `compare` reads them back against this file's own. The test `onenet_parity_against_crucible` does the
//! comparing when `ONENET_CUDA` names crucible's output (`--ignored`: it needs an island to have run first).
use std::io::{Read, Write};

pub const MAGIC: &[u8; 8] = b"TCNET2\0\0";
pub const FIXTURE_MAGIC: &[u8; 8] = b"TCPAR1\0\0";
/// The spec's version a `TCNET2` file names: 1 is crucible's layout as it stands (64 in with NAV and HYBRID, 71 with
/// NEAR), before the shared spec of phase U2 renames anything.
pub const SPEC: u32 = 1;

/// crucible's kinds of net by inputs and outputs (`dims_of`): plain, hybrid, world, world hybrid, maze, maze
/// hybrid, maze hybrid with NEAR.
pub const KINDS: [(usize, usize); 7] = [(32, 3), (35, 4), (52, 3), (55, 4), (61, 5), (64, 6), (71, 6)];

#[derive(Clone, Debug, PartialEq)]
pub struct OneNet {
    pub nin: usize,
    pub h: usize,
    pub nout: usize,
    pub w: Vec<f32>,
}

pub fn nw_of(nin: usize, h: usize, nout: usize) -> usize {
    nin * h + h + h * h + h + h * nout + nout
}

impl OneNet {
    pub fn new(nin: usize, h: usize, nout: usize, w: Vec<f32>) -> Result<OneNet, String> {
        if w.len() != nw_of(nin, h, nout) {
            return Err(format!("{} weights, not the {} of a {}-{}-{}-{} net", w.len(), nw_of(nin, h, nout), nin, h, h, nout));
        }
        Ok(OneNet { nin, h, nout, w })
    }

    /// The two hidden layers and the outputs, as crucible's `think` computes them.
    pub fn layers(&self, x: &[f32]) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
        let (nin, h, nout) = (self.nin, self.h, self.nout);
        let w1 = 0;
        let b1 = w1 + nin * h;
        let w2 = b1 + h;
        let b2 = w2 + h * h;
        let w3 = b2 + h;
        let b3 = w3 + h * nout;
        let w = &self.w;
        let layer = |rows: usize, cols: usize, wa: usize, ba: usize, input: &[f32]| -> Vec<f32> {
            (0..rows)
                .map(|j| {
                    let mut s = w[ba + j];
                    for i in 0..cols {
                        s = w[wa + j * cols + i].mul_add(input.get(i).copied().unwrap_or(0.0), s);
                    }
                    s.tanh()
                })
                .collect()
        };
        let h1 = layer(h, nin, w1, b1, x);
        let h2 = layer(h, h, w2, b2, &h1);
        let y = layer(nout, h, w3, b3, &h2);
        (h1, h2, y)
    }

    pub fn think(&self, x: &[f32]) -> Vec<f32> {
        self.layers(x).2
    }

    /// The `TCNET2` bytes of this net.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(24 + 4 * self.w.len());
        b.extend_from_slice(MAGIC);
        for v in [SPEC, self.nin as u32, self.h as u32, self.nout as u32] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for v in &self.w {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b
    }

    /// A net from `TCNET2` bytes, or from a crucible champion's bare weights (its shape from its length).
    pub fn from_bytes(b: &[u8]) -> Result<OneNet, String> {
        if b.len() >= 24 && &b[..8] == MAGIC {
            let u = |k: usize| u32::from_le_bytes([b[8 + 4 * k], b[9 + 4 * k], b[10 + 4 * k], b[11 + 4 * k]]) as usize;
            let (spec, nin, h, nout) = (u(0), u(1), u(2), u(3));
            if spec as u32 > SPEC {
                return Err(format!("a net of spec {}, newer than this build's {}", spec, SPEC));
            }
            return OneNet::new(nin, h, nout, floats(&b[24..])?);
        }
        let w = floats(b)?;
        for (nin, nout) in KINDS {
            for h in 1..=512 {
                let n = nw_of(nin, h, nout);
                if n == w.len() {
                    return OneNet::new(nin, h, nout, w);
                }
                if n > w.len() {
                    break;
                }
            }
        }
        Err(format!("{} weights: of no crucible net's shape", w.len()))
    }

    pub fn load(path: &str) -> Result<OneNet, String> {
        let mut b = Vec::new();
        std::fs::File::open(path).and_then(|mut f| f.read_to_end(&mut b)).map_err(|e| format!("{}: {}", path, e))?;
        OneNet::from_bytes(&b).map_err(|e| format!("{}: {}", path, e))
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        std::fs::File::create(path).and_then(|mut f| f.write_all(&self.to_bytes())).map_err(|e| format!("{}: {}", path, e))
    }
}

fn floats(b: &[u8]) -> Result<Vec<f32>, String> {
    if b.len() % 4 != 0 {
        return Err(format!("{} bytes, not whole floats", b.len()));
    }
    Ok(b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

/// A small generator of the house's (an xorshift), so a fixture is the same on every machine from its seed.
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    /// A float in [-1, 1).
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

/// A parity fixture: a net of the shape asked, its weights of the size a trained net's are (a hidden unit's
/// inputs summing to tanh's working range, not its flat ends), and `n` inputs in [-1, 1).
pub fn fixture(nin: usize, h: usize, nout: usize, n: usize, seed: u64) -> (OneNet, Vec<Vec<f32>>) {
    let mut d = Dice::new(seed);
    let w: Vec<f32> = (0..nw_of(nin, h, nout)).map(|_| d.f() * 0.25).collect();
    let net = OneNet::new(nin, h, nout, w).expect("the shape's own size");
    let xs = (0..n).map(|_| (0..nin).map(|_| d.f()).collect()).collect();
    (net, xs)
}

/// The fixture's bytes, as crucible's `--parity-net` reads them: magic, the count as a u32, the net's `TCNET2`
/// bytes, then the inputs, NIN floats each.
pub fn fixture_bytes(net: &OneNet, xs: &[Vec<f32>]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(FIXTURE_MAGIC);
    b.extend_from_slice(&(xs.len() as u32).to_le_bytes());
    b.extend_from_slice(&net.to_bytes());
    for x in xs {
        for v in x {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    b
}

/// The largest difference between this net's outputs for the fixture's inputs and another target's (`theirs`,
/// NOUT floats an input, in order).
pub fn compare(net: &OneNet, xs: &[Vec<f32>], theirs: &[f32]) -> Result<f32, String> {
    if theirs.len() != xs.len() * net.nout {
        return Err(format!("{} outputs, not {} inputs x {}", theirs.len(), xs.len(), net.nout));
    }
    let mut worst = 0.0f32;
    for (k, x) in xs.iter().enumerate() {
        for (j, v) in net.think(x).iter().enumerate() {
            worst = worst.max((v - theirs[k * net.nout + j]).abs());
        }
    }
    Ok(worst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tcnet2_file_reads_back_to_the_same_net() {
        let (net, _) = fixture(64, 48, 6, 0, 7);
        assert_eq!(OneNet::from_bytes(&net.to_bytes()).unwrap(), net);
    }

    #[test]
    fn a_bare_crucible_champion_reads_by_its_length() {
        let (net, _) = fixture(64, 48, 6, 0, 8);
        let bare: Vec<u8> = net.w.iter().flat_map(|v| v.to_le_bytes()).collect();
        let back = OneNet::from_bytes(&bare).unwrap();
        assert_eq!((back.nin, back.h, back.nout), (64, 48, 6));
        assert_eq!(back.w, net.w);
    }

    #[test]
    fn the_forward_pass_is_crucibles_think_by_hand() {
        // One hidden unit each, one input: tanh(b3 + w3 tanh(b2 + w2 tanh(b1 + w1 x))).
        let net = OneNet::new(1, 1, 1, vec![0.5, 0.1, -0.7, 0.2, 1.3, -0.4]).unwrap();
        let x = 0.8f32;
        let h1 = (0.5f32 * x + 0.1).tanh();
        let h2 = (-0.7f32 * h1 + 0.2).tanh();
        let y = (1.3f32 * h2 - 0.4).tanh();
        assert!((net.think(&[x])[0] - y).abs() < 1e-7);
    }

    /// U1's confirming result: crucible's `--parity-net` output for the fixture `ONENET_FIXTURE` writes, within
    /// 1e-5 of this file's. Run on the Mac after an island has run crucible on the fixture:
    /// `ONENET_FIXTURE=/tmp/f.bin cargo test -p treadcore-brain onenet_fixture -- --ignored` writes it;
    /// `ONENET_FIXTURE=/tmp/f.bin ONENET_CUDA=/tmp/out.bin cargo test ... onenet_parity -- --ignored` reads.
    #[test]
    #[ignore]
    fn onenet_fixture() {
        let path = std::env::var("ONENET_FIXTURE").expect("ONENET_FIXTURE: where to write the fixture");
        let nin: usize = std::env::var("ONENET_NIN").ok().and_then(|v| v.parse().ok()).unwrap_or(64);
        let (net, xs) = fixture(nin, 48, 6, 1000, 20261203);
        std::fs::write(&path, fixture_bytes(&net, &xs)).unwrap();
        println!("onenet: fixture of {} inputs, a {}-48-48-6 net, at {}", xs.len(), nin, path);
    }

    /// U4's converter: ONENET_FROM (a champion, bare or TCNET2) written as TCNET2 to ONENET_TO.
    #[test]
    #[ignore]
    fn onenet_convert() {
        let from = std::env::var("ONENET_FROM").expect("ONENET_FROM");
        let to = std::env::var("ONENET_TO").expect("ONENET_TO");
        let net = OneNet::load(&from).unwrap();
        net.save(&to).unwrap();
        assert_eq!(OneNet::load(&to).unwrap(), net);
        println!("onenet: {} ({}-{}-{}-{}) written as TCNET2 to {}", from, net.nin, net.h, net.h, net.nout, to);
    }

    #[test]
    #[ignore]
    fn onenet_parity_against_crucible() {
        let fx = std::env::var("ONENET_FIXTURE").expect("ONENET_FIXTURE");
        let out = std::env::var("ONENET_CUDA").expect("ONENET_CUDA: crucible's outputs");
        let nin: usize = std::env::var("ONENET_NIN").ok().and_then(|v| v.parse().ok()).unwrap_or(64);
        let (net, xs) = fixture(nin, 48, 6, 1000, 20261203);
        assert_eq!(std::fs::read(&fx).unwrap(), fixture_bytes(&net, &xs), "the fixture on disk is not this seed's");
        let theirs = floats(&std::fs::read(&out).unwrap()).unwrap();
        let worst = compare(&net, &xs, &theirs).unwrap();
        println!("onenet: the GPU's think and the CPU's differ by at most {:.2e} over {} inputs", worst, xs.len());
        assert!(worst <= 1e-5, "parity: {:.3e} > 1e-5", worst);
    }
}
