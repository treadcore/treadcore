# The Brain, Version 2: One Net

*Paul Richeson, treadcore.org · Declared 3 December 2026 · Claude Code (Claude Opus 5.5) as the pair*

Paul, 3 December 2026: "we want to unify them, to use the same data. to run in a GPU environemnt or CPU ... use the
same net. and coefficients"; "yes one weights for both, they both update"; "Perhaps a declartion of new major version
spec."

## What version 2 is

Version 1 had two learned brains that shared treadcore's rules by number and nothing else: the learned tank in
`treadcore-brain` (`net.rs`, `senses.rs`: 160 senses, 64 > 64, ReLU, discrete heads, on the CPU) and crucible's net
(`crucible/src/crucible.cu`: 64 senses in its maze build, 48 > 48, tanh, a hybrid's corrections to the rules, on the
GPU). A champion of one could not play in the other.

Version 2 is **one net with two targets**:

1. **One spec.** The net's senses and actions are written once, as data, in `source/treadcore-brain/net-spec.toml`:
   both nets as they stand, and the union each will compute. A sense is added only at the end of its block, so an
   older net widens with zeros and plays as it did.
2. **One weights file.** `TCNET2`: eight bytes of magic (`TCNET2\0\0`), four little-endian u32 (the spec's version,
   NIN, H, NOUT), then the weights as f32 in crucible's order (W1, b1, W2, b2, W3, b3, row-major). Both targets read it;
   both still read a bare crucible champion.
3. **Two targets held equal by tests, not by shared code** (the zero-dependency rule: rustc and nvcc only).
   `treadcore-brain`'s `onenet.rs` is crucible's `think` on the CPU; `crucible --parity-net` is the GPU's. They must
   agree to 1e-5 on a fixture of 1,000 inputs (they agree to 2.83e-7). Senses, routes and rules are held the same way,
   by fixtures.
4. **Both trainers on one line, one election.** The GPU islands and the CPU's trainer both start from the one
   champion. Every candidate is read on both yardsticks (crucible's fixed scripted tank, and the same opponent in
   treadcore-sim on fixed seeds) and is a point on their scatter; the next champion is chosen from the effective front,
   a step that loses on one axis allowed ("we allow degration, we still pick from the effective on the yardstick"). The
   families and the gauntlet floors still guard it.

## What it keeps

Every version 1 net plays as it did. A crucible champion is still a valid file; with every new switch off, crucible
is the old one to the bit on every gauntlet file and trace. The game's own version (GAME_VERSION, its rules) is
untouched by this declaration: version 2 is the brain's, not the game's.

## Where it stands, at its declaration

| Phase | What | State |
|---|---|---|
| U0 | the spec, `net-spec.toml` | written |
| U1 | the forward pass in both | proved: 2.83e-7 over 1,000 inputs |
| U2 | crucible's senses, route and rules in Rust; a Brain that plays a crucible champion | built and tested; the champion plays but does not yet fight |
| U3 | the rules' parity, path by path | next |
| U4 | `TCNET2` everywhere | crucible reads it; the anchor and the challenger are kept as TCNET2 in orrery's vault (4 December); crucible writing it is next |
| U5 | both yardsticks, the scatter, the election | next |
| U6 | one line, both trainers | next |

The plan in full is orrery's `docs/one-net-plan.md`; the work left, as prompts, orrery's `docs/prompt-backlog.md`;
the state at its declaration, orrery's lab report *Halfway to One Net*.

## SENSES-71: the senses locked (4 December 2026)

Paul, 4 December, deciding the questions of orrery's *Where the Tank Looks* (Section XVII): the 71 senses locked as
they are, the enemy's compass tested before anything about it changes ("Lock as is; test the compass"); M0083 the
anchor and calber's segment 4348 the challenger; brain-3 to pin crucible's source; boburner for the attention trial.

**The lock.** crucible's NEAR build (`HYBRID=1 WORLD=1 FOREST=1 NAV=1 NEAR=1 H=48`) reads these 71 numbers, in this
order, each step (`sense`, `crucible/src/crucible.cu`:918-1001; the route's, the arcs' and NEAR's at 1219-1288). A
sense is added only at the end of its block, so a locked net widens with zeros and plays as it did.

| Inputs | Sense | How it is measured |
|---|---|---|
| 0-23 | 12 rays, two numbers each: `in[2r]` the nearest wall, pillar or tank; `in[2r+1]` the enemy on that ray | ray r at the heading + r x 30 deg, cast to `RANGE` 40 tiles; 1 - t/40. The enemy only within `VISION` 10 and not deep in trees beyond `CONCEAL_RANGE` 3 |
| 24-26 | own speed, armour, gun ready | / VMAX; / HP; 1 when the reload is done |
| 27-29 | the enemy's armour; the sine and cosine of its bearing | at any range, through walls and trees: the compass (E4 tests it masked by sight) |
| 30 | the enemy shell's nearness | within 10 tiles |
| 31 | a constant 1 | |
| 32-34 | the rules' turn, throttle and fire | the script or the errand, decided first |
| 35-46 | 12 pillbox rays | a live pillbox not its own on ray r, within 40 |
| 47-52 | the nearest live pillbox: sine, cosine of its bearing; nearness; its reload; its health; "it has you" | the last: inside its 8-tile ring with a clear line |
| 53-54 | own shells / 24; own reload / 4 s | |
| 55-58 | the route: the waypoint's sine and cosine; the route's length / 40; the goal walled off | the straight line when the hull's way is clear; else breadth-first on 32 x 32 cells of 2 tiles, made lazily (`NAV_EVERY` 30) |
| 59-61 | three arcs: the share of 1.5 s the tank can drive turning one way, straight, the other | `arc_free`: six steps of 0.25 s at half the turn rate, at least half the top speed |
| 62-63 | the two memories | the net's own `out[4..5]` from the step before |
| 64-68 | five whiskers: the clear share of 4 tiles at the heading + (k - 2) x 45 deg | sampled every half tile (`NEAR_RANGE` 4) |
| 69 | the route's bend | the turn at the waypoint to the next leg, / pi |
| 70 | the waypoint's distance | / 40 |

The flags whose meanings feed it are part of the lock: `CLEARANCE`, `NEAR_RANGE` 4, `READY`, `ROUTE_NEAR_ONLY`, as
on main at f45bf75. A change to what any of them reports is a version change of the brain, not a quiet edit.

**The anchor and the challenger.** Kept as `TCNET2` spec 1 in orrery's vault (`tools/nets.py`, roles "anchor" and
"challenger"), the weights byte for byte the islands' files:

| Role | Net | Shape | Weights' sha256, first twelve |
|---|---|---|---|
| anchor | M0083-boburner-cuda-g177700 (made 30 November) | 64-48-48-6, widened with zeros to 71 | e51b1df9edd0 |
| challenger | x-calber-cuda-4348, generation 371,700, the NEAR home | 71-48-48-6 | be09dbdeca9a |

Every change to the GPU line is read against the anchor: its gauntlet shares are the floors, and its yardstick, its
trials and its sense census are the baseline. The challenger is the reference for the duel.

**Still open.** brain-3, the version that pins `crucible.cu` for the islands (each segment ships the live file
today); the sense census (E1) and the compass's test (E4).

