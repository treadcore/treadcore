# The brain, part 3 of 12: sections 43 to 61, 19 to 21 October

Part 3 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 43 to 61, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

| Part | Sections | Dates | File |
|---|---|---|---|
| 1 | 1 to 23 | 17 to 18 October | [LAB-REPORT-BRAIN-PART-01.md](LAB-REPORT-BRAIN-PART-01.md) |
| 2 | 24 to 42 | 18 to 19 October | [LAB-REPORT-BRAIN-PART-02.md](LAB-REPORT-BRAIN-PART-02.md) |
| 3 | 43 to 61 | 19 to 21 October | [LAB-REPORT-BRAIN-PART-03.md](LAB-REPORT-BRAIN-PART-03.md) |
| 4 | 62 to 77 | 21 to 24 October | [LAB-REPORT-BRAIN-PART-04.md](LAB-REPORT-BRAIN-PART-04.md) |
| 5 | 78 to 89 | 24 to 26 October | [LAB-REPORT-BRAIN-PART-05.md](LAB-REPORT-BRAIN-PART-05.md) |
| 6 | 90 to 96 | 26 October | [LAB-REPORT-BRAIN-PART-06.md](LAB-REPORT-BRAIN-PART-06.md) |
| 7 | 97 to 105 | 26 to 27 October | [LAB-REPORT-BRAIN-PART-07.md](LAB-REPORT-BRAIN-PART-07.md) |
| 8 | 106 to 113 | 28 October | [LAB-REPORT-BRAIN-PART-08.md](LAB-REPORT-BRAIN-PART-08.md) |
| 9 | 114 to 128 | 28 October to 2 November | [LAB-REPORT-BRAIN-PART-09.md](LAB-REPORT-BRAIN-PART-09.md) |
| 10 | 129 to 137 | 2 to 3 November | [LAB-REPORT-BRAIN-PART-10.md](LAB-REPORT-BRAIN-PART-10.md) |
| 11 | 138 to 151 | 4 to 6 November | [LAB-REPORT-BRAIN-PART-11.md](LAB-REPORT-BRAIN-PART-11.md) |
| 12 | 152 to 170 | 6 November to 4 December | [LAB-REPORT-BRAIN-PART-12.md](LAB-REPORT-BRAIN-PART-12.md) |


## 43. The dodge's numbers by SPSA, 19 October

LR 42's long run: `dodge_horizon`, `dodge_margin` and `dodge_clear`
from their defaults (4 s, 0.8, 2.5 tiles), 16 steps of 24 fresh seeds
(2,000 on, used by no earlier run), A 1.0, C 0.5. The sixteen steps:

| k | Plus side (horizon, margin, clear) | Minus side | d a seat | Its error | After |
| --- | --- | --- | --- | --- | --- |
| 1 | 2.43, 1.32, 1.52 | 6.59, 0.49, 4.12 | +0.24 | 0.77 | 3.41, 0.94, 2.13 |
| 2 | 5.43, 1.50, 3.39 | 2.14, 0.59, 1.34 | -0.48 | 0.86 | 2.61, 0.72, 1.63 |
| 3 | 1.67, 1.13, 1.04 | 4.08, 0.46, 2.55 | -0.34 | 0.74 | 3.07, 0.61, 1.92 |
| 4 | 4.74, 0.94, 2.97 | 1.99, 0.40, 1.24 | +0.47 | 0.94 | 3.77, 0.75, 2.36 |
| 5 | 5.77, 1.15, 1.54 | 2.47, 0.49, 3.61 | -0.99 | 0.76 | 2.54, 0.50, 3.51 |
| 6 | 1.67, 0.77, 5.32 | 3.85, 0.33, 2.31 | +1.72 | 1.18 | 1.54, 0.83, 5.78 |
| 7 | 2.32, 1.26, 8.72 | 1.02, 0.55, 3.83 | +0.66 | 0.74 | 1.94, 1.05, 7.28 |
| 8 | 1.29, 0.70, 4.86 | 2.91, 1.57, 10.92 | +0.66 | 1.10 | 1.56, 0.84, 5.87 |
| 9 | 1.05, 0.57, 8.76 | 2.33, 1.26, 3.93 | **-2.49** | 0.94 | 2.58, 1.39, 3.56 |
| 10 | 1.73, 0.94, 5.29 | 3.83, 2.07, 2.39 | +0.24 | 0.88 | 2.40, 1.30, 3.82 |
| 11 | 3.55, 0.88, 2.58 | 1.62, 1.92, 5.66 | **-2.35** | 0.72 | 1.46, 2.14, 6.30 |
| 12 | 0.99, 3.16, 4.27 | 2.15, 1.45, 9.29 | +0.00 | 0.90 | 1.45, 2.14, 6.30 |
| 13 | 0.99, 3.15, 9.26 | 2.14, 1.46, 4.28 | -1.64 | 1.12 | 2.24, 1.39, 4.08 |
| 14 | 1.53, 2.03, 2.78 | 3.29, 0.95, 5.98 | +0.67 | 1.06 | 1.89, 1.65, 3.44 |
| 15 | 2.77, 1.12, 5.03 | 1.29, 2.41, 2.35 | -0.38 | 0.89 | 1.72, 1.81, 3.13 |
| 16 | 1.18, 2.64, 2.15 | 2.51, 1.24, 4.57 | -0.73 | 0.79 | 2.05, 1.52, 3.73 |

Step 9 is the first outside its error (2.7 errors): a horizon of about
1 s, with the narrower margin and the wider clearance, lost by 2.5 a
seat to one of about 2.3 s. The early noisy steps had walked the
horizon down to where a tank starts too late to get out from under a
shell, and SPSA walked it back. Before step 9, no step was outside
its error. The gain is too high for this noise: at
A 1.0, readings inside their errors move every weight by up to the cap
(steps 5 and 6 hit it). `dodge_clear` is the most consistent mover.
Signed toward the side with the larger clearance, the first seven
readings average +0.49 +/- 0.28 a seat (1.7 errors); with step 8,
which read the smaller clearance better, +0.35 +/- 0.28 (1.3 errors), though each also carries
the other two weights' perturbations. The run goes on; if it ends far
from the defaults on noise-sized readings, it runs again at A 0.3, and
any end point is confirmed against the defaults on 48 unused seeds
before it can be a default.

**Two steps of sixteen** were outside their errors, 9 and 11. In both,
the side with the larger margin won (1.26 over 0.57; 1.92 over 0.88).
On the horizon they disagree (step 9: about 1 s lost to 2.3 s; step
11: 3.6 s lost to 1.6 s), and step 13 (inside its error) had about 1
s lose again. The end point: **`dodge_horizon` 2.05 s, `dodge_margin`
1.52, `dodge_clear` 3.73 tiles**, against the defaults of 4, 0.8 and
2.5. Start later, count more near misses, and clear further.

**The confirmation**: the end point as the trial team's weights, the
defaults for the baselines, the 48 standard seeds (0 to 47, which the
search, on 2,000 to 2,383, never saw), `CENSUS_ACTS` on.

| | d a seat (48 seeds) | By range |
| --- | --- | --- |
| End point against the defaults | **+1.24 +/- 0.75** | +0.36 +/- 1.59, +1.96 +/- 1.24, +1.39 +/- 1.06 |

| Dodges taken ashore, 48 seeds | Begun | Hit before the shell landed | By the dodged shell | Killed |
| --- | --- | --- | --- | --- |
| The trial team (end point) | 8,730 | 29.0% | 20.2% | **6.4%** |
| The two baseline teams (defaults) | 17,457 | 35.0% | 16.9% | 7.4% |

**Promising, not confirmed.** +1.24 is 1.65 errors from zero, inside
the two-error rule, though all three ranges are positive. The meter
agrees in direction: with the end point a dodging tank is caught by
its own shell more often (it starts later), but hit by anything less
often and killed less often (6.4% against 7.4%). Starting a dodge 4 s
out takes a tank off its errand and into other fire; starting at 2 s
keeps it where it was until the shell is close.

The defaults stay. The decision rule, set before the next reading: a
second fixed batch of 48 seeds (48 to 95); the end point is promoted
if, and only if, the 96 seeds pooled read past two errors. No further
seeds are added after that.

On the tuner. SPSA moved three noisy weights to a point that reads
+1.24 on unseen seeds, from readings of which only two were outside
their errors. With A 1.0 the walk was rough, and steps 5, 6 and 11 hit
the cap. The next run should use A 0.3 and, for three weights, 32
seeds a step.

**The second batch** (seeds 48 to 95, the rule above set before it
ran):

| | d a seat | Errors from zero |
| --- | --- | --- |
| Seeds 0 to 47 | +1.24 +/- 0.75 | 1.65 |
| Seeds 48 to 95 | +0.53 +/- 0.69 | 0.76 |
| **All 96, pooled** | **+0.88 +/- 0.51** | **1.74** |

By range, second batch: +0.30 +/- 1.30, +1.89 +/- 1.18, -0.62 +/- 1.07.

**Not promoted.** By the rule set before it ran, the pooled 96 seeds
had to pass two errors, and they read 1.74. The defaults stay (4, 0.8,
2.5), and this end point gets no more seeds. If the dodge's numbers
are worth something, it is under a point a seat, smaller than the
census resolves at 96 seeds. A new search, at A 0.3 and 32 seeds a
step, would start a new hypothesis with its own confirmation. Backlog
23 closes: the tool is built, it found a lead, and the lead did not
hold.

## 44. Each switch alone, without running out of tanks, 20 October

Backlog 29, from LR 26: with 3 respawns, 46.7% of seat-time is dead,
and a part that pays late (the base cycle, the escort, bridge jobs,
the turrets) is cut off before it can. The census as set measures
attrition. The hypothesis: with unlimited respawns the late parts read
differently from LR 24.

**The run**: `RESPAWNS=255 JOBS=3 make switches`. That is every
capability off by default, alone, against today's defaults (the
landfall's three on, LR 38), 12 seeds of 900 s on naval.map,
`RESPAWNS_UNLIMITED` (255; the roadmap's 254 was a slip). Every match
runs the full 900 s. `team_rotate`, `bridge_jobs` and `posture` are
tried with `board` on for every team.

| Switch | Unlimited respawns: d a seat | Its error | Verdict | LR 24 (3 respawns, old defaults) |
| --- | --- | --- | --- | --- |
| `smooth` | **-3.32** | 1.47 | **outside: worse** | inside |
| `posture` (board) | -1.67 | 1.24 | inside | -0.81 +/- 0.65 (48 seeds) |
| `priced_crossing` | +1.37 | 1.23 | inside | inside |
| `team_rotate` (board) | +1.09 | 1.20 | inside | inside |
| `bridge_jobs` (board) | +1.06 | 0.91 | inside | inside |
| `forget` | +0.60 | 0.33 | inside (1.8) | inside |
| `cycle` | -0.60 | 0.46 | inside | inside |
| `duck` | -0.51 | 1.59 | inside | inside |
| `escort` | -0.34 | 0.34 | inside | never acted |
| `column` | +0.11 | 1.31 | inside | inside |
| `board` | 0.00 | 0.00 | never acts alone | never acted |
| `island_site` | 0.00 | 0.00 | never acts | never acted |

What it shows so far:
1. **The late parts are no better with time.** The base cycle reads
   -0.60, the escort -0.34, bridge jobs +1.06, all inside the noise.
   The escort now acts (LR 24: never), and does not pay.
2. **`smooth` is worse, outside the noise** (2.3 errors). It was off
   already; this is the first clear reading of its cost.
3. **Two parts still never act**: `board` alone (nothing reads it
   unless a part that uses it is on) and `island_site`.

**The side-by-side**: the same run at 3 respawns under today's
defaults (`RESPAWNS=3 JOBS=3 make switches`), and LR 24's figures (3
respawns, the defaults before the landfall's three), all 12 seeds.

| Switch | LR 24 | 3 respawns, today | Unlimited, today |
| --- | --- | --- | --- |
| `bridge_jobs` (board) | +0.44 +/- 0.91 | **+1.68 +/- 0.70** | +1.06 +/- 0.91 |
| `duck` | +0.39 +/- 1.04 | **-2.26 +/- 1.05** | -0.51 +/- 1.59 |
| `smooth` | -1.98 +/- 1.25 | -1.14 +/- 0.93 | **-3.32 +/- 1.47** |
| `team_rotate` (board) | -0.83 +/- 0.87 | +0.91 +/- 0.92 | +1.09 +/- 1.20 |
| `posture` (board) | (-0.81 +/- 0.65, 48 seeds) | -0.76 +/- 1.37 | -1.67 +/- 1.24 |
| `column` | -0.06 +/- 0.41 | +0.63 +/- 0.61 | +0.11 +/- 1.31 |
| `priced_crossing` | +0.11 +/- 0.56 | +0.36 +/- 0.67 | +1.37 +/- 1.23 |
| `cycle` | +0.31 +/- 0.43 | +0.02 +/- 0.19 | -0.60 +/- 0.46 |
| `escort` | +0.01 +/- 0.01 | +0.02 +/- 0.05 | -0.34 +/- 0.34 |
| `forget` | -0.36 +/- 0.23 | -0.00 +/- 0.15 | +0.60 +/- 0.33 |
| `board`, `island_site` | 0 | 0 | 0 |

Bold is outside two errors.

**Many tests, few findings.** Two passes of twelve are 24 tests at
the two-error line, where about one reading in twenty falls outside by
chance: about one false finding is expected, and three appeared.
Only `smooth` has the consistency to stand on: it is negative in all
four readings on record (-1.92 in LR 20's list, -1.98 in LR 24, and
both passes here). `bridge_jobs` (+1.68) and `duck` (-2.26) are each
outside in one pass and inside in the other. They are leads, to be
confirmed on 48 fresh seeds before anything changes (backlog 39).

**Backlog 29 answered.** The late parts do not read differently given
time: the base cycle +0.02 and -0.60, the escort +0.02 and -0.34, all
inside the noise. The hypothesis that the census hid them by
attrition is not confirmed. With today's landfall defaults the dead
share is already lower (LR 39), and unlimited respawns did not
uncover them either.

`smooth`: Paul, on reading the first pass, "smooth sounds like we
should remove it", then "maybe not remove it. give it an insignificant
coefficient". It becomes a weight (LR 45).

## 45. A frozen census binary, 20 October

Backlog 41, from Paul: "is there an improved and faster way for you to
test ?" Every census ran `cargo test`, which rebuilds the brain if the
source has changed. So no brain code could be edited while a census
ran, and every long run was idle time for the work.

**The part**: `census_bin DIR` (scripts/common.sh) builds the brain's
tests once, finds the test binary in cargo's JSON output, copies it to
`DIR/census-bin`, and prints the path. `switches.sh`, `spsa.sh` and
`tune.sh` run the copy (`"$BIN" --ignored brain_census --nocapture`).
A run then plays the code as it was when it began. The copy sits with
the run's logs, so the binary behind any result is kept beside it.

**The proof**: a 1-step SPSA plumbing run (`SET="landfall_memory=3"`,
3 seeds of 120 s) started, and 20 s in, a line that is not Rust was
appended to `fleet.rs`. The run finished. Its reading, d -0.4567 +/-
0.4054 with memory moved to 2.3940, is identical to the first plumbing
run of LR 40, which drew the same sign on the same seeds and code.
`fleet.rs` was then restored from a copy; `git diff` shows the tree
clean.

The other ways to test faster (LR 44's companion, CI-020 V.3) stay on
the list: metrics of the part's own counts, scenario files (backlog
24), more cores, a cheaper match (finding L2), sequential rules set in
advance.

## 46. `smooth` as a weight, 20 October

Backlog 40, from Paul on LR 44's table: "smooth sounds like we should
remove it.", then "ok. maybe not remove it. give it an insignificant
coefficient". `smooth` was one switch over six behaviours, and it read
negative in all four readings on record.

**The part**: the capability `smooth` is gone (its bit, 9, retired),
and a weight, `w_smooth`, 0 to 1, default **0.05**, takes its place.
Read through `Settings::smooth` (clamped) and `Settings::smooth_on`
(above 0.5).

| Behaviour | Where | How `w_smooth` acts |
| --- | --- | --- |
| The move's desire vector | `Commander::go` | the share of the new pull taken blends from 1 (at 0) to `alpha` (at 1): `smooth_alpha`; 0.97 at the default |
| The retreat thresholds | `Commander::needs_home` | blend from the constants (4 shells, 35 armour) to `retreat_shells` and `retreat_armor`; equal today, so no change until those are tuned |
| The rung's confirmation | `Commander::auto` | above 0.5 (a count) |
| The turret's confirmation | `Tactician.confirm` | above 0.5 (a count) |
| The stance's advance scalar | `Tactician.smooth` | above 0.5: at any share above 0 it is a different rule (press above the band's middle), not a softer one, so it is yes or no |
| Resupply by the doctrine alone | `RuleBot.own_resupply` | above 0.5 (yes or no) |

A file or census that names `smooth` as a capability reads it as
`w_smooth` 1, and `-smooth` as 0, so old weights files and `make
switches` still work. Proof: `smooth_is_a_weight_that_blends_and_thresholds`
(0.05 near off, the alpha blend in a line, the threshold strictly
above 0.5, clamped at 1); `a_weights_file_round_trips_and_names_its_mistakes`
(the old `caps = ..., smooth` reads as the weight).

**The reading**: today's play before the change was `smooth` off,
`w_smooth` 0. As the trial team, against two teams on the new default
0.05, 48 seeds, from a frozen binary (LR 45):

| Trial | Baselines | d a seat (48 seeds) | By range |
| --- | --- | --- | --- |
| `w_smooth` 0 (the old play) | 0.05 (the default) | +0.47 +/- 0.60 | -0.96 +/- 1.21, +0.46 +/- 0.89, +1.91 +/- 0.92 |

**Insignificant, as asked.** At 0.05 only the desire vector acts, a
move taking 97% of each new pull rather than all of it, and the census
cannot tell it from the old play. The behaviours stay in the brain,
reachable by one number, for the tuner or a slider.

Proof: `make test`: brain 74 passed and 8 ignored; client 31; net 14;
proto 3; sim 50. No warnings. 363 functions, 121 undocumented.

## 47. The two leads on fresh seeds, 20 October

Backlog 39, from LR 44: `bridge_jobs` (+1.68 +/- 0.70) and `duck`
(-2.26 +/- 1.05) were each outside two errors in one pass of 24 tests.
The rule, set before the run: each is confirmed only past two errors,
in the same direction, on 48 fresh seeds (96 to 143) alone. Each was
run as its trial team against today's defaults (`bridge_jobs` with
`board` on for every team), from a frozen binary.

| Lead | LR 44 (one pass) | Seeds 96 to 143 | Verdict |
| --- | --- | --- | --- |
| `bridge_jobs` helps | +1.68 +/- 0.70 | +0.07 +/- 0.41 | not confirmed |
| `duck` hurts | -2.26 +/- 1.05 | **+1.25 +/- 0.52** | not confirmed: past two errors the other way |

**Neither lead holds.** `bridge_jobs` reads nothing on fresh seeds: its
LR 44 reading was the chance finding the table predicted. `duck` reads
past two errors with the opposite sign. Its readings on record:
-0.51 (LR 21), +0.39 (LR 24), -0.51 and -2.26 (LR 44), +1.25 here. A
part whose sign changes with the seeds has an effect smaller than the
census resolves at 12 seeds, and possibly one that depends on the
map's starts. "`duck` helps" is a new hypothesis, set by this reading,
and needs its own fresh seeds before `duck` could be turned on
(backlog 42). Both stay off.

The lesson repeats LR 43's: a reading from a table of tests, or a
tuner's best point, regresses on fresh seeds. Of four leads confirmed
this way since LR 36, one held (the landfall's memory, consistent in
every run), and three did not.

Proof: no code changed.

## 48. Scenario files, 20 October

Backlog 24, from Paul (18 October): "is there a way to create
description and try to attempt these via playtests faster", and his
question of 20 October, "is there an improved and faster way for you
to test ?". A census answers "does it win?" in 25 minutes. A single
behaviour, such as "does the boat steer clear?", should be answerable in
seconds, written as text rather than as a Rust test.

**The part**: `scenario.rs`, and `scenarios/*.toml`.
- **The form**, a part of TOML read in the brain (no new crate):
  `key = value`, numbers, "strings", true and false, `[lists]`,
  `{ inline = tables }`, `[expect]`, and `[[brain]]`, `[[pillbox]]`,
  `[[depot]]`, `[[shell]]`, `[[event]]`. Positions are anchors with
  offsets: `"seat:0"`, `"depot:0"`, `"pillbox:0"`.
- **The setup**: `players`, `seconds`, `pillboxes = false`. A
  `[[brain]]` is a `rulebot` or a `commander` with a goal
  (`hunt_pillboxes`, `defend_depot:0`, `auto`, ...); a seat without
  one sits still, as in the Rust tests. A `[[pillbox]]` is placed as
  `one_pillbox` places it; a `[[depot]]` is the nearest, given an
  owner; a `[[shell]]` lands on an anchor after `lands_in` seconds; an
  `[[event]]` moves a seat's tank at a second.
- **The checks** (`[expect]`): `hits_on`, `hits`, `moved`,
  `shells_spent`, `pillbox_owned_by` (with `by`), `pillbox_damage`,
  `pillbox_alive`. A run reports every failed check in words, not the
  first.
- **The runners**: `every_scenario_holds` runs every file under
  `scenarios/` in `cargo test`; `make scenario S=file` runs one and
  prints each thinking seat's status code every 5 s, and when the
  match ends (the world stops then, as in the Rust tests; the trace now
  says so).

**The proof** (backlog 24: "three of today's tests rewritten as
scenarios pass and fail as they do"). Three tests rewritten:
`a_bot_drives_out_from_under_a_shell` (lib.rs),
`a_commander_takes_a_neutral_pillbox_without_a_shot` and
`a_commander_defends_its_depot` (commander.rs). Each Rust test and its
scenario was run unchanged, then under two deliberate breaks of the
code, the files restored by a trap on every path:

| | Rust test | Scenario |
| --- | --- | --- |
| Unmutated: the three | pass | pass |
| A, the dodge never acts: shell | FAIL | FAIL |
| B, the Commander never moves: neutral pillbox | FAIL | FAIL |
| B, the Commander never moves: depot | pass | pass |

They agree in every case. (Under B the defender still hits an intruder
placed 5 tiles from its depot without moving, in both.) The three run
in 0.02 s together: two tanks a world, so a step costs microseconds.

What this changes. A new behaviour can be specified as a scenario
before it is built, run in a second, and kept as a test, and the
census kept for whether it wins. The Rust tests stay for now; whether
to retire the ported three is Paul's call. Next for the form: a
`[[gun]]` or `[[tank]]` placement for the landfall's situations, and
a census-sized mode, a scenario over many seeds with its rate and
error.

Proof: `make test`: brain 76 passed and 9 ignored; client 31; net 14;
proto 3; sim 50. No warnings. 18 files, 374 functions, 121
undocumented.

## 49. The landfall as a scenario, 20 October

LR 48's next step: scenario placements for the landfall, so its
situations can be tested in seconds rather than by census.

**The form grows** (`scenario.rs`):
- `teams = [0, 1, 0]`: a team for each seat.
- `[[terrain]]`: a rectangle of tiles around an anchor, `x` and `y` in
  tiles from it, set to water or grass. A sea and its coasts are carved
  this way.
- `[[tank]]`: a seat's tank put at an anchor and offset at the start,
  afloat with `boat = true`.
- `"centre:0"`: the map's centre, as an anchor.
- `[[brain]] weights = { name = value }`: a Commander's Settings with
  those changed; on a RuleBot, which reads no Settings, the landfall's
  three, its only weights held as fields.
- `[[event]]` gains `boat = true` (put to sea) and `drones = "recall"`.
- `[expect]` gains `ends_near` (where a seat finishes) and
  `lands_near` (where it first comes ashore).
- The outcome keeps every order the world refused a thinking seat, and
  the trace shows a RuleBot's status text beside its code.

**The scenario**, `a-boat-remembers-the-gun-on-the-near-beach.toml`: a
RuleBot ashore beside a hostile tank sees it; at 1 s it is put to sea
between a near coast (12 tiles east, by the gun, now out of sight) and
a far one (22 west); its drones are recalled. With the landfall's
defaults it must come ashore within 10 tiles of the far coast.

| `landfall_memory` | Came ashore at | Verdict |
| --- | --- | --- |
| 30 (the default) | (42.8, 64.5), the far coast | holds |
| 0 | (76.2, 56.3), the near coast by the gun | fails: 35.1 tiles from the point |

**Three false starts, each a finding.** The first two versions held
with and without memory, so they tested nothing:
1. ~~A Commander on Auto that starts at sea never prices a beach.~~
   **Withdrawn (LR 50):** it does. The trace sampled every 5 s, and the
   boat had landed before the first sample, so every sample read the
   rung it took ashore. What was true: a Commander built by
   `Commander::new` ran the landfall's weights at 0 while its Settings
   said the defaults (LR 50).
2. **The first choice binds.** With the gun seen at t = 0 through a
   teammate, the boat chose the far coast at once. The landfall changes
   beach only after 2 s and for one 6 tiles better, and by then the
   distances had closed. Memory can only matter when the gun is seen
   and lost before the boat chooses.
3. **A drone sees for its tank.** A tank moved to sea by hand left its
   recon drone ashore, still seeing the gun, so even at memory 0 the
   boat knew it. Recalling the drones made the test honest.

One oddity is kept, not chased: at memory 0 the boat first headed west
and later turned east. The landing separates the two cases cleanly.

What this changes. The landfall's memory now has a test that runs in a
second and fails when the memory is off, beside its census result
(LR 36). The three false starts are why a scenario must be run broken
before it is trusted, and the first of them (withdrawn in LR 50) is
why a trace must sample faster than the thing it watches.

Proof: `make test`: brain 76 passed and 9 ignored. No warnings.

## 50. The circle at the edge of sight, 20 October

Backlog 43, from LR 49: "a Commander on Auto at sea never prices a
beach". The scenario runner gained `trace_every` (seconds between trace
lines) and each seat's position in the trace. At one line a second the
claim fell at once: the Commander's afloat branch runs before the
ladder, and the boat had landed in under 5 s, before the first 5 s
sample. LR 49's finding 1 and backlog 43 are withdrawn.

**What the fine trace found instead.**

1. **`Commander::new` held the default Settings but did not apply
   them.** Its inner RuleBot kept the landfall's weights at 0 while
   `settings` said the defaults. Dealt bots were not affected: `equip`
   (fleet.rs) and the window's tuning page (`tune.rs`) call
   `set_settings`. Tests, scenarios and any Commander built directly
   were. Fixed: `Commander::new` ends with
   `set_settings(Settings::default())`. The brain's tests all pass. A
   census re-run of LR 46's first range checks dealt play is unchanged.

2. **Without memory, a boat circles at the edge of sight.** A
   Commander on Auto at sea between a coast 12 tiles east, by a
   hostile tank it saw and lost, and one 22 tiles west, traced every
   second at `landfall_memory` 0:

   | s | Boat at | Making for |
   | --- | --- | --- |
   | 1.9 | (68.5, 63.9) | the near beach (76, 64) |
   | 3.0 | (74.2, 64.3) | (76, 64) |
   | 4.0 | (73.8, 67.1) | the far beach (42, 64): the gun seen at about 8 tiles |
   | 5.0 | (68.1, 66.7) | (42, 64) |
   | 6.0 | (68.6, 63.9) | (76, 66): the gun out of sight, forgotten |
   | 8.0 | (72.7, 68.5) | (42, 66) |
   | ... | ... | the same, every 4 s, drifting south |

   It sails toward the near beach, sees the gun, turns away, loses it
   at 10 tiles, forgets it, and turns back. It is ashore at **40 s**,
   beside the gun. With the default memory the same boat keeps the gun
   in mind, sails straight for the far coast, and is ashore at **6 s**.
   This is the mechanism behind LR 36's gain and LR 35's finding that
   the killer had been seen near there earlier: without memory, boats
   circled where the guns could reach them.

**The test**: `a-commander-boat-does-not-circle.toml`, the Commander
form of LR 49's scenario. It holds at the defaults, and with
`landfall_memory = 0` it fails ("came ashore 35.8 tiles from the
point").

The check of dealt play (LR 46's seeds 0 to 15, the same weights, the
new binary) is LR 51.

Proof: `make test`: brain 76 passed and 9 ignored. No warnings.

## 51. Dealt play unchanged by the Settings fix, 20 October

LR 50 changed `Commander::new` to apply its default Settings. A dealt
bot already had them applied (`equip`), so the census should play
exactly as before. The check: LR 46's first range (seeds 0 to 15,
`w_smooth` 0 as the trial against the defaults) again, from a binary
built after the fix.

| Run | The 16 per-seed differences |
| --- | --- |
| LR 46, before the fix | -1.68 -0.58 -0.18 +1.76 -3.31 +1.45 -0.59 -5.96 -0.60 +2.52 -4.61 +4.94 +2.74 -0.95 +6.65 +5.81 |
| After the fix | -1.68 -0.58 -0.18 +1.76 -3.31 +1.45 -0.59 -5.96 -0.60 +2.52 -4.61 +4.94 +2.74 -0.95 +6.65 +5.81 |

Identical to the hundredth: the census, and every measurement in this
report, played Commanders with their Settings applied all along. Only
Commanders built outside a deal were affected.

## 52. Scenarios over many seeds, and a dodge into water, 20 October

**The mode.** `scenario::many` runs a scenario over many seeds: the
world's seed (`Scenario::seed`, so the map outside what the file
carves) and every brain's (its seed xor the run's). It reports how
often it held and the binomial error, sqrt(p (1 - p) / n).
`SCENARIO_SET="name=value"` sets a weight on every brain
(`set_weights`), so two settings run on the same seeds. `make scenario
S=file RUNS=100 SET=...`; `SEED=n` traces one seed. Proof:
`a_weight_is_set_on_every_brain`. Brains in a scenario now think with
the map (`think_on`), as `run_bots` gives it in a match. That changed
no result.

**Every scenario over 100 seeds** (each takes 0.2 to 2.5 s):

| Scenario | Held |
| --- | --- |
| a boat remembers the gun on the near beach | 100 |
| a bot drives out from under a shell | 97 (before the fix below) |
| a commander's boat does not circle | 100; with `landfall_memory` 0, **0** |
| a commander defends its depot | 99 |
| a commander takes a neutral pillbox | 100 |

**The memory's curve**, the circling scenario at each memory, 100 seeds:
0 s holds 0 times; 2, 4, 6, 8, 10, 15, 20, 30 and 60 s each hold 100
times. In this geometry it is a step, not a slope: any memory longer
than the landfall's two-second commitment breaks the circle. That is
also why LR 41's planted test found nothing to climb between 3 and 7
s. The census's view (LR 35: killers seen 10 to 60 s before) still
argues for a long memory in matches, where guns move and boats cross
far.

**The dodge into water.** On 3 of 100 seeds the shell scenario failed.
`SEED=8` traced at a quarter second: the dodge's point, across the
shell's line on the near side, was water. The world refused the move
("refused: water"), the shell was already marked dodged, and the tank
sat under it for 3 s. `Dodge::order_on` (lib.rs) now takes the map,
which both callers hold. It tries the near side, the far side, back
along the line, and forward, and takes the first point the tank can
reach: passable ground ashore; afloat, water or a beach (a boat that
runs ashore lands). Without a map it acts as before (`order_with`).
The shell scenario then held on **1,000 of 1,000** seeds.

**Its effect in matches.** A change to a reflex every team has cannot
be paired against itself in the census, so the same 48 seeds were run
as a null before and after, from two frozen binaries (the tree without
the fix by `git stash`, then with it), `CENSUS_ACTS` on. The first
version required water afloat; it made boats worse, so it was
corrected to water or a beach.

| Same 48 seeds, every team | Before | Water only afloat | Water or a beach afloat |
| --- | --- | --- | --- |
| Deaths (the trial seat's team) | 2,472 | 2,390 | **2,297 (-7.1%)** |
| Dead share of seat-time | 42.5% | 40.9% | **40.6%** |
| Ashore dodges: hit / by the dodged shell / killed | 32.3% / 15.7% / 6.5% | 24.0% / 10.6% / 4.1% | **25.5% / 10.4% / 5.1%** |
| Afloat dodges: hit / by the dodged shell / killed | 16.3% / 7.1% / 14.8% | 17.4% / 7.9% / 16.6% | **15.4% / 6.6% / 14.0%** |

Ashore, a third fewer dodges are caught by their own shell. Afloat,
the beach restores and slightly betters the old rate. 175 fewer deaths
on the same seeds. These are absolute counts from two unpaired runs:
no error is given, and the mean score a seat (8.70, 8.81) is relative
to how every team plays, so it says nothing here.

What this changes. The census needed an hour to show the memory's
gain; a scenario over 100 seeds shows its mechanism in under two
seconds, and its first use found a bug that had been in the dodge
since it was written. A fix to a reflex every team shares is read by
before-and-after nulls on the same seeds, with absolute counts.

Proof: `make test`: brain 77 passed and 10 ignored; client 31; net 14;
proto 3; sim 50. No warnings. 378 functions, 121 undocumented.

## 53. The dodge planned by the tank's own motion, and a hold that lets go, 20 October

LR 52 left ashore dodges caught by their own shell at 10.4% after the
water fix. The dodge picks its point from the shell's line alone: 5
tiles from the impact, across the line, on the side the tank is on. It
reads neither the tank's heading nor its speed. Since the scatter is
drawn at launch (treadcore-sim `impact: *at + scatter`), the impact a
bot reads is exactly where the shell lands, and the line it came in on
says nothing once it is fired.

**The instrument.** Two scenario families, each one file that draws
its situation from the run's seed (`scenario.rs`): `[[tank]]` gains
`speed`, `heading` (degrees, or `"any"`) and a goal `drive` tiles on,
so it starts rolling; `[[shell]]` gains `offset`, `scatter` (up to that
many tiles off, by the dice), `from_any` (the direction by the dice)
and `lands_in = [lo, hi]`. A Commander on Auto, a shell from 30 tiles
landing within 2.5 tiles of its tank in 1.5 to 3.5 s, rolling at full
speed on any heading or standing (`scenarios/families/`). The
trace now shows where each tank's route ends and where each shell lands.

| 1,000 seeds each | Rolling | Standing |
| --- | --- | --- |
| Today's dodge | 89.6% +/- 1.0% | 96.2% +/- 0.6% |

**Two failures, traced at a quarter second.**
- **F1, the turnaround** (rolling, seed 2): the point across the line
  was behind a tank rolling the other way. The world routes a Move by
  tiles in eight directions with a waypoint at each turn (`Map::route_by`),
  so the point was two legs off, the first beside the tank; it looped
  round it and was 0.9 tiles from the impact when the shell landed.
- **F2, the release** (standing, seed 5): the tank reached its point at
  1.7 s with 1.65 s of flight left. At `dodge_hold` 0 the hold ends on
  arrival; the Auto ladder's fortify errand was routed back across the
  impact, and the shell landed on it. LR 28's blunt answer, holding for
  the whole flight (`dodge_hold` 1), cost 1.18 a seat.

**The parts.**
- `drive_to` (lib.rs): where a tank will be after n ticks sent to a
  point, by the sim's rules of motion: the route the world will plan
  (`route_by`, without the pillbox and mine prices the brain cannot
  read), then turn rate, easing for a corner and braking before the
  next, the pivot past 2 rad, momentum, the ground's cost, stopping
  where the way is shut. `drive_to_foresees_the_world`: 96 drives (at
  rest and rolling, four headings, twelve points 5 tiles round) end
  exactly where the world puts them, worst 0.000 tiles; broken two
  ways it fails (no corner braking: 1.7 tiles off; a straight line in
  place of the route: 4.7).
- `dodge_plan` (weights.rs, thresholded at 0.5, default 0): the dodge's
  candidates (today's four, then straight on to where the heading
  leaves the 5-tile circle, then twelve round the impact) are each
  driven by `drive_to` for the shell's flight; the first that ends past
  the splash and the margin is taken, so today's point stands wherever
  it works; failing all, the one ending farthest off.
- `dodge_release` (default 0): after the Commander's think, while a
  dodged shell is in flight and this tick was not the dodge's own
  order, a Move that `drive_to` says has the tank inside the splash and
  the margin at the landing is struck, and asked for again next think
  (`Commander::think_released`, `Dodge::release`). An errand that keeps
  clear goes at once, unlike `dodge_hold`.

Two false starts, each a finding. `dodge_plan` driving a straight line
moved nothing (89.6% to 89.7%): the plan kept today's point because it
foresaw a straight drive, and the world drove a route. And the first
"straight on" point, the tank's speed times the flight plus 5 tiles,
ran one tank 14 tiles out into a neutral pillbox's reach (the family's
one failure left with both parts on); straight on now stops at the
5-tile circle.

| 1,000 seeds each | Rolling | Standing |
| --- | --- | --- |
| Today's dodge | 89.6% +/- 1.0% | 96.2% +/- 0.6% |
| `dodge_plan` 1 | 94.5% +/- 0.7% | 97.0% +/- 0.5% |
| `dodge_release` 1 | 95.0% +/- 0.7% | 99.2% +/- 0.3% |
| both | **100.0%** (1,000) | **100.0%** (1,000) |

Each part mends about half the failures, and together they mend all of
them. The traced case of F2 with both on: the tank waits at its point
from 1.2 s, the errand is let go at 2.2 s when `drive_to` finds it
still short of the splash at the landing, and the shell lands 3.4 tiles
off.

**The tests.** `seed = n` in a scenario file pins it to one of
`many`'s seeds, so a family's case is kept as a test.
`a-dodge-does-not-turn-back-under-its-shell.toml` (rolling, seed 2,
`dodge_plan` 1) and `a-dodge-waits-out-its-shell.toml` (standing, seed
5, `dodge_release` 1) each hold, and fail with their weight at 0.

**The census.** The trial team on `dodge_plan` 1 and `dodge_release` 1
against today's defaults, the fair census from a frozen binary,
`CENSUS_ACTS` on. The first run left out `CENSUS_MAP` and
`CENSUS_RESPAWNS` and so played the census's own defaults, a generated
map without respawns; it is kept as a reading on a second map (backlog
25), and the standard run followed. The meter's dodge counts are the
trial team's against the rest of the seats (disjoint groups, `meter.rs`).

| 48 seeds | naval.map, 900 s, 3 respawns (0 to 47) | generated map, no respawns (0 to 47) |
| --- | --- | --- |
| Difference a seat | **+0.92 +/- 0.47** (1.94 errors) | **+1.20 +/- 0.60** (2.00 errors) |
| Ashore, caught by its own shell: trial / rest | 5.7% / 10.1% | 6.2% / 10.6% |
| Ashore, killed: trial / rest | 3.8% / 4.9% | 4.2% / 4.8% |
| Afloat, caught by its own shell: trial / rest | 4.2% / 6.9% | (9 dodges in all) |
| Afloat, killed: trial / rest | 11.6% / 14.7% | |

**Fresh seeds.** The rule, set before the run (LR 47): confirmed only
past two errors, the same way, on 48 seeds not used before (240 to
287; 144 to 239 are kept for `duck`, backlog 42), alone.

| naval.map | Seeds | Difference a seat | Ashore, own shell: trial / rest | Afloat, killed: trial / rest |
| --- | --- | --- | --- | --- |
| First | 0 to 47 | +0.92 +/- 0.47 | 5.7% / 10.1% | 11.6% / 14.7% |
| Fresh | 240 to 287 | +0.70 +/- 0.66 (1.06 errors) | 6.3% / 10.2% | 11.7% / 14.4% |
| Pooled | 96 | +0.81 +/- 0.40 (2.00 errors) | | |

**On the score, not confirmed.** The mechanism repeats to the tenth on
the fresh seeds: own-shell catches ashore cut by 40%, boats killed in
a dodge by a fifth. All three score readings are positive (+0.92,
+0.70, +1.20), and pooled they reach two errors, but alone the fresh
seeds do not. A seed's spread is 3.9 a seat, so an effect of 0.8 needs
about 95 fresh seeds, (2 x 3.9 / 0.8)^2, to pass two errors by itself.
Both weights stay 0, today's. Whether to turn them on, as the
landfall's three were (LR 38), is Paul's choice; what argues for it is
that the dodge is a reflex every team has, measured here by its own
counts as well as the score, and that the scenarios show no case it
makes worse.

What this changes. The dodge's last two failures in the scenarios have
a cause and a mend, each proved in seconds, and the census shows them
acting in matches as the scenarios predicted. `drive_to` gives the
brain a way to ask where a tank will be, exactly, which the duck and
the landfall choose points without (backlog 46). A scenario family, a
situation drawn from the seed, measured a part to a tenth of a percent
in three seconds.

Proof: `make test`: brain 78 passed and 10 ignored; client 31; net 14;
proto 3; sim 50. No warnings. 382 functions, 121 undocumented, 88
tests.

## 54. The planned dodge on by default, and a new rule, 20 October

Paul, on LR 53's question: "yes. keep all the new behavior. keep
adding. we need to finish writing the brain. but ofcourse it still must
work. even if slightly less. We will continue to adjsut scalars after
all features are added. but we need to add them wile finding a sensible
starting numbers."

`dodge_plan` and `dodge_release` default to 1. The old dodge is one
weight away (`dodge_plan = 0`, `dodge_release = 0`). With the defaults,
both scenario families of LR 53 hold on 1,000 of 1,000 seeds.

**The rule changes.** Since LR 11 a part landed off and waited for a
census to promote it; of the eighteen parts built that way, three were
promoted (`castle_cap`, the landfall's three, now the dodge's two) and
the rest wait at the noise floor that 48 seeds cannot see past (LR 24,
47, 53). From here a part lands on, with numbers started where a
scenario family or a short sweep puts them; the census guards that the
brain still works, at a small cost at most; the tuner follows once the
brain is written. The parts already built and off are next (LR 55).

Proof: `make test`: brain 78 passed and 10 ignored; client 31; net 14;
proto 3; sim 50. No warnings.

## 55. Every part on, and the guard, 20 October

By LR 54's rule the eleven parts built and still off go on: `forget`,
`board`, `team_rotate`, `priced_crossing`, `column`, `cycle`,
`island_site`, `escort`, `bridge_jobs`, `duck`, `posture`. Every bit of
`Caps` is now on by default; each old method is one switch away
(`caps = baseline, -name`).

Two tests compared a part on against `Caps::BASELINE` as the part off
(`a_tank_ducks_a_gun_ready_before_its_own`, its duel too, and
`a_teammate_finishes_a_part_laid_bridge`); their off cases now name the
part off. No other test moved.

**The guard.** The trial team on the new defaults against the defaults
of LR 54 (`caps = baseline` minus the eleven), the fair census on
naval.map, 900 s, 3 respawns, seeds 0 to 47, a frozen binary.

| 48 seeds | Every part on, against LR 54's defaults |
| --- | --- |
| Difference a seat | -0.85 +/- 0.59 (1.44 errors, inside the noise) |
| The three jobs' means, trial / baseline | 7.33 / 9.26, 7.30 / 9.11, 9.32 / 8.12 |
| Brain time | 37.8 to 38.9 us a seat-tick (26.5 to 29.6 in LR 47) |
| The trial team's rung seat-seconds | fortify 3,780 / 3,630 / 3,694; expand 4,241 / 3,262 / 2,861; turrets 455 / 820 / 444 |

It still works, a little less on the score, inside the noise; by
history the posture's lean (LR 24 to 26: -0.81, -1.04) and
`team_rotate` (LR 24: -0.83) are the likely costs, and the tuner's
phase will set their numbers (backlog 48). The brain costs about 30%
more time; sixteen seats at 4x speed would take about 5% of a core.

## 56. A dodge against every shell in flight, 20 October

Backlog 45. LR 53's plan drove each candidate against the one shell it
dodged, and the release checked only the last shell dodged. Two guns
on one tank, or one gun's salvo, are common in the quad.

**The families**: `scenarios/families/a-rolling-tank-under-two-shells.toml`
and `a-standing-tank-under-two-shells.toml`, two shells from any sides,
each landing within 3 tiles of a Commander's tank in 1.5 to 3.5 s.

**The part**: `dodge_every` (weights.rs, thresholded at 0.5, on by the
rule of LR 54). `Dodge::threats`: every hostile indirect shell in
flight landing within `dodge_horizon`, beside the one dodged.
`drive_path`: `drive_to`'s positions after every tick (`drive_to` is
now its last; `drive_to_foresees_the_world` still reads 0.000).
`Dodge::clearance`: the least, over the landings, of the tank's
distance from each impact at its own landing tick, less the splash and
the margin. `planned` takes the first candidate clear of all of them;
`release` strikes an errand foreseen inside any of them, dodged or not.

| 1,000 seeds each | Plan and release on the one shell (LR 53) | On every shell |
| --- | --- | --- |
| Rolling, two shells within 3 tiles | 76.5% +/- 1.3% | **100.0%** |
| Standing, two shells within 3 tiles | 79.9% +/- 1.3% | **100.0%** |
| Rolling, three within 2.5 tiles | 67.7% +/- 1.5% | **100.0%** |
| Rolling, four within 2.5 tiles | 56.6% +/- 1.6% | **99.7% +/- 0.2%** |
| One shell, rolling and standing (LR 53) | 100.0% | 100.0% |

(Without LR 53's two parts the two-shell families read 67.0% rolling and
75.9% standing.)

**The test**: `a-dodge-clears-two-shells.toml`, seed 2 of the rolling
family; it holds, and with `dodge_every` 0 the tank is hit.

## 57. The duck foreseen, and a shot that waits, 20 October

Backlog 46. The duck (LR 21, on since LR 55) takes the nearest point to
the errand among sixteen round the tank that are out of the gun's
reach or line, and never asks whether the tank gets there before the
gun is ready.

**The family**: `scenarios/families/a-tank-under-a-ready-gun.toml`. A
Commander on Auto at rest, any heading, its gun reloading for 2.5 s; a
hostile RuleBot 9 tiles off in any direction (`[[tank]] around = true`),
its gun ready in 0.4 to 1.4 s (`reload = [lo, hi]`). Held: never hit in
3 s, by the direct shot or by the shell it lobs once the tank is past
direct range. The trace now shows the ground, speed and heading of each
tank, and every hit with its damage and the drones in the air; the
RuleBot takes only the weights it holds from `SET`.

**What the traces found.**
1. **The duck jitters.** Each think it picks again round the tank's
   new position; the order is re-sent when the point moves a tile, so
   the tank pivots toward each new route and, on seed 9, sat a full
   second at its start.
2. **A tank has no turret.** On seed 4 the duck and then the dodge
   worked until the tank's own gun came ready at 2.5 s; "the guns stay
   free", so it lobbed a shell back. Firing turns the hull to the shot
   (treadcore-sim `FireIndirect`: `t.heading = (at - pos).heading()`):
   89 degrees to 212 in one tick, and at 3.9 tiles a second the tank ran
   on that way, into the splash of the shell it was leaving.
3. Of the first 21 failures in 150 seeds, 13 were a direct shot at 1.25
   to 1.3 s: the gun ready at 0.9 s, the shell 0.3 s in flight. From
   rest, 0.9 s carries a tank about 1.6 tiles: out of reach in time only
   by the right way at once, or out of the gun's line.

**The parts** (both on, LR 54's rule):
- `duck_plan` (weights.rs, thresholded at 0.5): the point is held while
  it stays safe; otherwise each of the sixteen is driven by `drive_to`
  to the tick the gun is ready, and the nearest to the errand of those
  out of reach (10.8 tiles, the range and the hit radius) or out of line
  by then is taken; failing that, the one farthest out of reach then.
- `dodge_fire`: with a hostile shell landing within the horizon, each
  shot is foreseen by `drive_path` twice, the hull as it is and turned
  to the shot, toward where the tank is going; a shot that takes a clear
  drive into a splash is struck (`Dodge::hold_fire`, from
  `Commander::think_released`, dodging or not).

| Ready-gun family, 1,000 seeds | Held |
| --- | --- |
| `w_duck` 0 (no duck) | 63.7% +/- 1.5% |
| the duck of LR 21 (`duck_plan` 0, `dodge_fire` 0) | 76.6% +/- 1.3% |
| with `dodge_fire` | 76.7% +/- 1.3% |
| with `duck_plan` too (the defaults) | **83.4% +/- 1.2%** |

`duck_plan` takes 29% of the duck's failures; `dodge_fire` saves the
tank alone on 2 seeds of 400 here (a tank in this family dodges with its
gun ready only late), and seed 4 of the fixed-reload form. Every other
family holds as before (100%).

**The tests**: `a-tank-ducks-out-of-reach-in-time.toml` (seed 19,
`duck_plan`) and `a-dodging-tank-holds-its-fire.toml` (seed 261,
`dodge_fire`); each holds, and fails with its weight at 0. The first
form of the second, seed 4 at a fixed reload, held with `dodge_fire` 0
once `duck_plan` had changed the duck: a test kept only after it fails
broken.

**The guard** (LR 54's rule): the trial team on the new defaults against
the same with `dodge_every`, `dodge_fire` and `duck_plan` at 0 (LR 56
and 57 together), the fair census, naval.map, 900 s, 3 respawns, seeds
0 to 47, a frozen binary.

| 48 seeds | Trial (LR 56, 57 on) | The rest (off) |
| --- | --- | --- |
| Difference a seat | +0.21 +/- 0.68 (inside the noise) | |
| Ashore dodges: hit / by their own shell / killed | 16.0% / **1.6%** / 4.0% | 20.7% / 6.1% / 4.3% |
| Afloat dodges: hit / by their own shell / killed | 8.9% / **0.5%** / 8.0% | 12.4% / 4.0% / 11.4% |
| Brain time | 40.2 to 42.2 us a seat-tick (both sides) | |

The score does not move past the noise; the reflexes do what the
families say: a dodge caught by its own shell is now rare ashore and
afloat, and boats in a dodge die 30% less. Since LR 52 the own-shell
share ashore has gone 15.7%, 10.4%, 5.7%, 1.6%.

Proof: `make test`: brain 78 passed and 10 ignored; client 31; net 14;
proto 3; sim 50. No warnings.

## 58. The front read, and a front remembered, 20 October

Backlog 49. Since LR 24 the board has built its influence, front and
territory every second and nothing has read them. The Expand rung took
the depot not of the side nearest the base, wherever the two sides
met.

**The part** (on, LR 54's rule): `w_front` (weights.rs, 0.5, needs
`board`). With the board's front known, `Commander::expand` costs each
open depot `(1 - w)` its distance to the base plus `w` its distance to
the nearest front sector's centre (`TeamBoard::front`, our sectors
beside theirs), and takes the cheapest. A depot so chosen is kept until
it is taken or given up (`depot_target`): the front changes each
second, and a tank whose own arrival tipped the balance found the front
gone and turned back for the nearest (the scenario's first trace, 4% of
the way into the capture). At 0, or with the board off, the nearest
depot to the base as before.

**The scenario**: `an-expanding-tank-takes-the-depot-at-the-front.toml`.
A Commander with only the Expand and Guard rungs on and a team board
(`board = true`, `rungs`, new); a teammate 30 tiles east sees a still
hostile tank 8 tiles past it (a team shares its sight); two neutral
depots placed by `[[depot]] at`, one 12 tiles south (the nearest), one
18 tiles east toward the front. Expected `depot_first` (new, with
`depot_owned_by`): the eastern one. It holds; at `w_front` 0 it fails
("took depot 1 first, at 13.1 s").

**First reading: the front is seldom known.** The meter (new: Expand's
fresh picks with `w_front` on, by group, with and without a front, and
those moved off the nearest depot) over the first 60 matches of the
guard census: 151 fresh picks with a front known, 2.5 a trial match, 69
of them moved (1.2 a match). The board reads one member's observation once a second,
and a hostile tank counts only while in sight (LR 35's finding for the
landfall, again). The census was stopped there: a part that acts once
a match cannot be read by it.

**The memory**: `front_memory` (30 s, as `landfall_memory`). Each
hostile tank in sight at a rebuild is kept where it is
(`TeamBoard::seen`); one seen dead, or out of sight for `front_memory`,
is dropped; the rest still count where they were, in a second
influence (`TeamBoard::known`) that the front is read from. The
influence itself, the threat, the defence points, the posture and the
rotation read only what is in sight, as before. Proof:
`a_front_seen_is_remembered` (the front unchanged a rebuild after the
hostiles leave sight, gone after 31 s, gone at once at 0).

Expand picks few depots, about four a match, since each is kept until
taken.

**The guard**: the trial team on the defaults against the same with
`w_front` and `front_memory` 0; the fair census, naval.map, 900 s, 3
respawns, seeds 0 to 47, a frozen binary (`build/lr58`).

| 48 seeds | Trial (`w_front` 0.5, `front_memory` 30) | The rest (both 0) |
| --- | --- | --- |
| Difference a seat | -0.14 +/- 0.42 (inside the noise) | |
| Mean score a seat, by job of 16 seeds | 8.27, 8.57, 8.13 | 8.30, 8.47, 8.60 |
| Expand's fresh picks with a front known, a trial match | 3.2 (459 of 536; 14% with none) | |
| of those, off the nearest depot | 176, 1.2 a match | |
| Ashore dodges: hit / by their own shell / killed | 16.5% / 1.7% / 4.3% | 15.9% / 1.6% / 4.0% |
| Brain time | 67.7 to 69.3 us a seat-tick (both sides; the machine was building and testing beside it, LR 57 read 40 to 42 unloaded) | |

The brain still works with the part: the score does not move past the
noise, as a part that changes about one decision a match should not.
The memory raised the picks with a front known from 2.5 to 3.2 a match
and left the ones moved where they were (1.2 and 1.2): when the front
is known, it is mostly known from what is in sight. The front read is
in; whether it pays waits for the tuning phase (backlog 48), and its
larger use, the guard posts (backlog 51).

Proof: `make test`: brain 81 passed and 11 ignored; client 32; net 14;
proto 3; sim 50.

## 59. The families held to floors, and allies' goals on the screen, 20 October

**Backlog 47, the floors.** A family (`scenarios/families/`) now says
how many seeds it runs (`runs`, 200 if unset) and the share it must
hold (`floor`); `make families` (scenario.rs
`every_family_holds_its_floor`, ignored) runs every family from seed 1
and fails if one is under its floor; `SET="name=value"` breaks a part
on every family at once. A seed takes about 6 ms, so all five families
at 1,000 seeds take 31 s on one core.

The floors are set under today's rates, more than two errors below
the ready gun's and at 99% for the four dodge families, which hold
every seed:

| Family, 1,000 seeds | Today | Floor | `dodge_plan` and `duck_plan` 0 | `dodge_release` 0 |
| --- | --- | --- | --- | --- |
| a rolling tank under a shell | 100.0% | 99% | **95.0%** | |
| a rolling tank under two shells | 100.0% | 99% | **76.4%** | |
| a standing tank under a shell | 100.0% | 99% | 99.2% | **97.0%** |
| a standing tank under two shells | 100.0% | 99% | **84.2%** | |
| a tank under a ready gun | 83.4% +/- 1.2% | 80% | **74.9%** | |

Each family falls under its floor with the part it proves broken (in
bold); the standing tank under one shell is the release's family (LR
53), not the plan's, and falls with `dodge_release` 0.

**Backlog 50, allies' goals (11c).** Read first: a window that hosts
already lists every allied bot under FLEET on the coordination screen
with the bot's own status, its rung and what it is going for ("auto >
expand: to the depot at (82,10), 20 tiles"), since 15 October
(session.rs `step_host`, b257eec). What is missing is the same for a
window that joins over the network: the bots think on the host, and
their goals are not in the Observation, so that half needs the wire
(version 16, which goal 4 must not change) and waits on goal 6. The
hosting half is now proven: client `the_screen_shows_an_allys_rung_and_target`
runs an allied Commander on Auto for 3 s and finds its line, rung
named, on the screen.

## 60. The crews and the hop tested, and the map documented, 20 October

Backlog 26 (CI-001 A9, A10). `crew.rs` and `hop.rs` had no tests of
their own; 121 of the brain's functions had no doc comment.

**`each_crew_gets_its_own_item_and_a_late_one_is_given_up`** (crew.rs).
`FleetCommand::think` on a castle plan, with two crews answering Ready
on the commander's observation: a muster and one Build each, never the
same tile, both kept off the commander's own squad (`plan.skip`); the
next tick, both busy, nothing. Late by `JOB_FOR`, each crew is dropped
and its item counted failed; Ready again, the same two items go out;
late a second time (`FAILS`), the plan skips them and the next two
items go out instead. Broken (`n > FAILS` for `n >= FAILS`) it fails.

**`a_hop_bridges_a_narrow_gap_and_sails_a_wide_one`** (hop.rs). A tank
sent (`Hop::send`) across a channel on an all-grass map, 200 tiles of
forest behind it: 4 tiles of water are bridged from the near bank, the
whole crossing a job of 4 tiles; `BRIDGE_MAX` + 5 is not bridged.
Priced (`priced_crossing`, LR 6.2), 7 tiles bridge (7.9 against a
boat's 8.3) and 8 sail (10.5). The first form, with no forest, sailed
at 7: scarcity is the trees of the tank's own island, 12 / (forest +
1), and a bare island makes every bridge dear, which the test now says.
Broken (the price's verdict inverted) it fails.

**Doc comments** for the 21 undocumented functions of `crew.rs`,
`hop.rs` and `board.rs`, and the new tests' helpers; `take_jobs`'s own comment had slipped above
`adopt` and is back on it. `make brainmap`: 392 functions, 99 with no
doc comment (121 before), 92 tests.

## 61. The guard posts at the front, 21 October

Backlog 51, the rest of 49's hypothesis: the Guard rung's post and the
rotation's push point, leaned toward the board's front, meet attacks
before they reach the base. Before, the post was the base's (behind
the castle's gate, else beside the depot) and the push point halfway
from the base to the side's objective (the nearest depot not of the
side, rotation.rs), wherever the two sides met.

**The parts** (on, LR 54's rule; each needs `board`, and is off at 0):

- `w_front_push` (0.75): `Rotation::fleet_push` moves the push point
  that share of the way toward the front sector nearest it. The
  Commander hands the rotation the front's sector centres each think
  (`Rotation::front`, `front_w`), before the push point is fitted to
  ground the tank can reach. Test: `the_push_point_leans_to_the_front`.
- `w_front_post` (0.5): `Commander::guard_post` moves the base's post
  that share of the way toward the nearest front sector, at most
  `FRONT_POST_REACH` (`BASE_ALARM - BASE_R`, 6 tiles) so the base's
  ring stays inside the guard's leash; back to the post if the world
  has refused a drive there. Used by `defend_base` when the guard is
  not on rotation.
- `Commander::front_points`, the front's sector centres with the board
  on, now shared with Expand's front read (LR 58).

**The family**: `scenarios/families/a-raid-on-a-guarded-base.toml`. A
Commander with only the Guard rung and a team board, its base in the
map's centre (`"centre"`, an anchor that now takes no number). A
brainless hostile tank 40 tiles off, any side, drives at the base
(`toward`, new: a tank headed at a place). A teammate 8 tiles from the
raider sees it for half a second and comes home, and the guard's
drones are recalled then, so the front on the raid's side is only
remembered (`front_memory`). Held: the guard's first hit on the raider
falls more than 10 tiles from the base, the base's ring (`met_beyond`,
new; the outcome now keeps where each hit tank was).

The first form of the family, 30 tiles, the teammate staying and the
drones flying, held at every bar with the parts on and at 0 alike: the
guard's shells, spotted by the teammate and its recon drone, and a
strike drone met the raider 20 to 23 tiles out before the guard had
moved. A raid seen far out is met far out whatever the post. With the
sight taken away:

| 400 seeds, met beyond 10 tiles | held |
| --- | --- |
| both 0 (before) | 50.5% +/- 2.5% |
| `w_front_push` 0.25 | 50.5% +/- 2.5% |
| `w_front_push` 0.5, the post at 0 | 69.8% +/- 2.3% |
| `w_front_push` 0.75 (the default) | 85.5% +/- 1.8% |
| `w_front_push` 1 | 89.5% +/- 1.5% |
| `w_front_post` 0.25, 0.75 or 1, the push at 0.5 | 68.2% +/- 2.3% |
| `w_front_post` 1, the push at 0.25 | 50.5% +/- 2.5% |

The push point does it all; the post nothing here. A guard with no
raider in its leash is on rotation and goes where the rotation sends
it, and once the raider is within 16 tiles it is met wherever the
leash is centred. 0.75 was taken over 1: within two errors of it, and
a push point on the front itself takes the tank farthest from its
base. Floor 0.75; at `w_front_push` 0 the family reads 50.5%.

**The meter** (new: a guard's seconds with the push point or the post
worked out, and of those, moved toward the front), read before the
census was let run (LR 58's lesson): in the first matches the push
point leaned in 404 to 537 seconds a match.

**The guard**: the trial team on the defaults against the same with
both weights 0; the fair census, naval.map, 900 s, 3 respawns, seeds 0
to 47, a frozen binary (`build/lr61`).

| 48 seeds | Trial (`w_front_post` 0.5, `w_front_push` 0.75) | The rest (both 0) |
| --- | --- | --- |
| Difference a seat | -0.27 +/- 0.64 (inside the noise) | |
| By job of 16 seeds | +1.79 +/- 1.26, -1.70 +/- 1.05, -0.89 +/- 0.88 | |
| Mean score a seat, by job | 9.31, 7.34, 7.53 | 7.51, 9.05, 8.42 |
| Push point worked out, moved toward the front | 23,950 of 30,216 s (79%) | |
| Guard's post worked out (a raider at the base), moved | 1,039 of 1,130 s (92%) | |
| Ashore dodges: hit | 15.7% (2,086 of 13,316) | 15.8% (3,931 of 24,846) |
| Brain time | 58.7 to 60.7 us a seat-tick, both sides | |

The brain still works with the parts: the score does not move past the
noise. Unlike the front read, the push point acts most of the time a
guard rotates, so the census reads a part that acts and finds no gain
or loss a point wide. The push point is worked out about 210 s a trial
match (144 of them), the post about 8: a raid on a guarded base is
rare on naval.map. Both stay on with their
starting numbers for the tuning phase (backlog 48).

Proof: `make test`: brain 82 passed and 11 ignored; client 32; net 14;
proto 3; sim 50. `make families`: six families, each above its floor.
