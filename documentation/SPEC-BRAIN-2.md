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
| U4 | `TCNET2` everywhere | crucible reads it; writing it is next |
| U5 | both yardsticks, the scatter, the election | next |
| U6 | one line, both trainers | next |

The plan in full is orrery's `docs/one-net-plan.md`; the work left, as prompts, orrery's `docs/prompt-backlog.md`;
the state at its declaration, orrery's lab report *Halfway to One Net*.
