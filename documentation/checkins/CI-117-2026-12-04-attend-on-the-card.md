# ATTEND on the Card: the Anchor Expanded Plays as Itself

**Check-in report CI-117.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, in a Claude Code session on the Mac
driving orrery. 4 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 170; journal 0145;
orrery's *Where the Tank Looks*, Sections X to XV and the plan's A2-A6.

---

## Abstract

crucible can now build a net that attends. With `R_ATTEND=1` each of
the 71 senses becomes a token with its bearing. Four heads read them
through latent attention, as DeepSeek's MLA does, with a cache of
eight remembered moments. Today's tail then decides from the 71
inputs and the heads' 32 numbers. Any MLP the build reads is expanded
with the new weights at zero, so it plays exactly as before. On
boburner's card the anchor M0083, expanded, passed the gauntlet as
the training build does on all 24 files. The card agreed with orrery's
reference to 1.92e-6. A generation cost 1.37 times today's.

## I. Intent

Paul, after the third edition of *Where the Tank Looks*: "wow. looks
like we should start a plan. lets impliment". On the attention trial's
island: "boburner (Recommended)". Then: "continue", and "so. continue.
improvements. look at back log. continue coding." This is the plan's
A2 (the forward pass), A3 (the play), A4 (parity), A5 (the start) and
A6 (the cost).

## II. Decision log

| Decision | Cause |
| --- | --- |
| ATTEND-plus: the tail keeps all 71 inputs and adds the heads' 32 | the expansion is then exact: with the heads' columns at zero it is M0083 bit for bit, so the trial starts from the anchor, not from nothing |
| One shape a build; every MLP expanded as it is read | the ladder, imports, migrants and NEAR states all play in an ATTEND build with no rule about kinds |
| The learner in shared memory, the opponent from global | ATTEND-plus (32.4 KB) and an MLP (23.8 KB) do not both fit a Pascal block's 48 KB |
| Queries absorbed into the heads (A_h, 8 x 11) | the tank's own query is always at bearing 0 and age 0, so absorbing it is exact and saves the keys |
| The cache keeps the decision with each moment | Paul: earlier inputs "or output decision are correlated to current action, that would be the attention" |
| Proved through orrery's bench, not on an island | one job between two segments; nothing trains on it until Paul's word |
| Off by default, against the house rule of features on | ATTEND is a net's shape, like NAV and NEAR: the planner chooses it per home. Turning it on for all is G1's question, and the trial answers it |
| `ATTEND_T0` 4.0, held to 1..16 in breeding | Paul, D4: "1 to 16, start 4 (Recommended)"; a crucible constant, so in crucible.cu, not treadcore-brain's RANGES |
| Rebased onto the census branch | the records' numbers follow #6 and #7; with `CENSUS=0` the source preprocesses to the one tested, but for host parsing |

## III. Method

The forward pass was written from orrery's `tools/report/attend.py`.
It was held to that file off the card first: `tools/report/attend_port.py`
compiles crucible's `think` and `think_attend` natively with clang++
`-ffp-contract=off` and plays attend.py's fixtures (random genes; M0083
expanded on 300 recorded steps). On the card, orrery's bench (kind
attend) built crucible twice from one source on boburner (GTX 1070 Ti,
sm_61, CUDA 12.9) with the NEAR home's flags, once plain and once with
`R_ATTEND=1`. It then ran four things:
1. M0083 through the 24 gauntlet files, 256 runs each, seed 20261204,
   by each build.
2. `--parity-attend` on a 60-step fixture from a recorded run.
3. Two generations by each build from a copy of boburner's own island
   state (pop 2048, eps 256, seed 7, tasks at 0.5).
4. A read of the play kernel's registers from ptxas.

## IV. Results

| Test | Result |
| --- | --- |
| A5, the start | 24 of 24 files the same passes; mean share 0.838 |
| A4, parity | worst 1.92e-6 over 60 steps |
| A6, the cost | play 85.4 s a generation against 62.4 s (1.37) |
| Registers | 128 a thread, as before; occupancy 25%, as before |
| Spills | 2,192 B stored and 2,800 loaded, against 1,596 and 1,940 |
| Stack | 11.9 KB against 9.8 KB |
| Shared memory | 33,192 B a block, against 48,816 |

Off the card: random genes within 2.05e-6 of attend.py; M0083
expanded, bit for bit `think` on 300 steps.

## V. Discussion

The trial starts from what boburner has already learned, not from a
fresh net: its own population is expanded as it is read, and an
expanded net plays as itself, as M0083 did on every file. A third more time a
generation means a two-week trial makes about three quarters of the
generations NEAR would in that time. T2 compares at equal generations
for that reason. Paul decided both the same afternoon: the temperatures start at 4
and are held to 1..16 (D4), and the trial starts now on boburner
("Start now (Recommended)"), through orrery's planner (A7).
