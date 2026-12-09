# The brain, part 5 of 12: sections 78 to 89, 24 to 26 October

Part 5 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 78 to 89, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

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


## 78. Read sooner: a sequential census, replayed, 24 October

Backlog 59. LR 72 noted the dodge was settled by seed 20 of 176: a
census of fixed length spends as many seeds on a clear call as on a
close one. Chess engines' testing frameworks stop when the reading
passes a bound. The question: does a sequential test reach the fixed
census's verdicts with fewer seeds, its false alarm rate held where it
is? (LR 77 is kept for the profiles' round robin, still running: its
notes named the number before it started.)

**The tool**: `scripts/sequential.py DIR...` reads a census's logs as
`pool.sh` does, interleaves its jobs' seeds by round (the order in
which parallel jobs finish them), and looks K = 8 times, at each eighth
of the seeds, stopping at the first look past its bound. Two bounds,
each with c found by simulation (200 000 paths) so that at a true
difference of zero the chance of stopping at any look is P(|Z| > 2) =
0.0455, the fixed census's own false alarm rate:

| Test | Bound at look k of 8 | First look | Last |
| --- | --- | --- | --- |
| O'Brien-Fleming | 2.117 sqrt(8 / k) | 5.99 | 2.12 |
| Pocock | 2.557 | 2.56 | 2.56 |

**The rule, set before the replay**: the sequential census holds if it
reaches the fixed census's verdict (outside or inside two errors, and
the sign) on every census replayed, or differs only where the fixed
reading is within 0.1 errors of the bar, with a clear saving of seeds.

**The data**: LR 63 and LR 71's logs were on the Mac and are gone. In
their place, every finished census on the PC, LR 72 to 76: LR 72's
reading of the dodge on every map (176 seeds), the census of the SPSA
point (528), the board, front and island site families (200 or 400
each), and the switches of LR 73 and LR 76 (200 each). 44 censuses,
11 304 seeds. Left out: the SPSA steps (a census each of a few seeds),
the round robin under way, and LR 73's twelve switches turned on that
were on already (every seed 0.00: the same brain on both sides). Two
pairs repeat a census on the same seeds and binary and read the same,
seed for seed (sitepoor `off`; board `noboard` and `noground`); they
are counted as they ran.

**The reading** (`z` the fixed census's difference over its error; a
star past two):

| Census | Seeds | Fixed z | O'Brien-Fleming stops | Pocock stops |
| --- | --- | --- | --- | --- |
| LR 72, the dodge on every map | 176 | +15.45* | 44, out | 22, out |
| LR 76 `-dodge` | 200 | -16.80* | 25, out | 25, out |
| LR 73 `-dodge` | 200 | -15.37* | 25, out | 25, out |
| front2 `nofront` | 400 | +5.96* | 150, out | 100, out |
| board `nofront` | 400 | +5.55* | 150, out | 50, out |
| LR 76 `-posture` | 200 | -3.90* | 100, out | 75, out |
| LR 76 `-board` | 200 | -2.72* | 125, out | 100, out |
| front2 `nodepot` | 400 | +2.49* | 350, out | **400, in** |
| LR 73 `-posture` | 200 | -2.31* | 200, out | **200, in** |
| LR 76 `-priced_crossing` | 200 | -2.24* | 175, out | **200, in** |
| LR 73 `-priced_crossing` | 200 | -2.16* | 200, out | **200, in** |
| LR 76 `-team_rotate` | 200 | +2.08* | 75, out | 50, out |
| **LR 73 `-column`** | 200 | -1.02 | **100, out** | **100, out** |
| 21 more inside two errors | 5 328 | -1.90 to +1.87 | every seed, in | every seed, in |
| 10 more outside (front, front2, sitepoor, smooth, LR 73 `-island_site`) | 2 800 | | 1 500, out | 925, out |
| **Every census** | **11 304** | | **8 547 (76%)** | **7 800 (69%)** |

**O'Brien-Fleming** agrees with the fixed census on 43 of 44 and spends
76% of the seeds. Most of the saving is the large effects: the dodge is
settled by seed 25 of 200 at either bound. **Pocock** spends 69% but
loses four of the narrow calls past two errors (its last bound is 2.56,
not 2.12) as well as `-column`.

**`-column` (LR 73)**: at 100 seeds it read -0.39 +/- 0.13 a seat, z
-3.08, past the bound at that look (2.99); by 200 it was back to -0.10,
-1.02. A run of bad seeds early, then regression to the mean. Of the 22
censuses inside two errors, about 1.0 would stop wrongly at this
design's 4.55%; one did. The test did what it was built to do. The
fixed census has the same chance of a false "out"; it pays it at the
end, where the sequential one pays it early, and a single stop can't
be told from a real one.

**The verdict**: by the rule set before the replay, **not adopted**: one
census of 44 got a different verdict, and its fixed reading (-1.02) is
far from the bar. O'Brien-Fleming would save a quarter of the seeds;
the cost is that an early "out" is final, where the fixed census would
have had 100 more seeds to recover. A form that keeps the saving and
the rule: an early stop marks a reading for a re-read on fresh seeds
(as LR 76 did for team_rotate) before any default changes on it. That
is Paul's call; backlog 59 stays open with this reading.

## 79. The sequential census with a re-read, 25 October

LR 78's sequential census saved a quarter of the seeds, but its one
false early stop (LR 73's `-column`) was final. The form LR 78 left
open: an early stop is no verdict; the census is read again,
sequentially, on fresh seeds, and is outside only if the re-read is
outside the same way. A census that reaches its last look is the fixed
census, read as before.

**The rule, set before the build**: it holds if (a) the census's seed
differences can be read as it plays, matching its own lists; (b) its
false alarm rate, by simulation, is at or below the fixed census's
4.55%; (c) over LR 78's 44 censuses, a re-read drawn from each
census's own seeds (with replacement, 200 times) reaches the fixed
verdict as often as not on every one, on fewer seeds than the fixed
census.

**The tool**: `LOOKS=8 make census`. `scripts/sequential.py watch`
follows the jobs' match lines, rebuilds each finished seed's
difference, and at each look writes the reading to
`DIR/sequential.txt`; at an early stop the jobs are stopped and a
second sequential census plays SEEDS fresh seeds from SEED0 + SEEDS
into `DIR/reread`; `sequential.py verdict` writes `DIR/verdict.txt`.
Without LOOKS, `make census` is as it was. `sequential.py twostage`
runs (b) and (c).

**(a) Read as it plays**: on four finished censuses (976 seeds), the
seeds rebuilt from the match lines match each job's "a seed:" list to
0.01, the rounding of the printed scores.

**(b) and the power, simulated** (200 seeds a stage, 4 000 censuses a
row; expected z is the fixed census's, the effect over its error):

| Expected z | Fixed, outside | Two stages, outside | Seeds, two stages |
| --- | --- | --- | --- |
| 0 | 4.8% | **2.8%** | 102% |
| 1 | 16.6% | 8.8% | 108% |
| 2 | 50.6% | 34.4% | 123% |
| 2.5 | 67.7% | 52.9% | 129% |
| 3 | 84.7% | 74.9% | 130% |
| 4 | 97.5% | 96.0% | 117% |
| 6 | 100% | 100% | 85% |
| 10 | 100% | 100% | 55% |

The false alarm rate falls to 2.8%, below the fixed census's. The cost
is power: a true effect at z 2.5 is read outside 53% of the time, not
68%. And the seeds: an effect large enough to stop early but not large
enough to stop at once pays for a whole second census.

**(c) The 44 censuses**: every fixed verdict is reached as often as not
(LR 73 `-column`, LR 78's false stop, now 81%), the closest LR 76
`-team_rotate` at 52% and `-priced_crossing` at 68%. Seeds: 11 969
against the fixed census's 11 304, **106%**. The dodge is read in 61
to 81 seeds of 176 to 200; a mid-sized effect (front `nodepot`, z
2.89) in 568 of 400.

**The re-read's size** (explored after the verdict, not a rule; 3 000
censuses a cell, outside and seeds):

| Re-read | z 0 | z 2 | z 3 | z 4 | z 6 |
| --- | --- | --- | --- | --- | --- |
| a quarter | 2.3%, 100% | 21.8%, 98% | 38.8%, 92% | 53.3%, 82% | 84.3%, 61% |
| a half | 2.7%, 101% | 26.7%, 106% | 53.6%, 107% | 79.8%, 98% | 98.9%, 71% |
| whole | 2.4%, 102% | 34.8%, 122% | 74.0%, 129% | 96.2%, 118% | 100%, 86% |
| fixed census | 4.8%, 100% | 50.4%, 100% | 84.8%, 100% | 97.3%, 100% | 100%, 100% |

No size beats the fixed census on both counts at the effects the
census mostly reads (z 2 to 4): fewer seeds buys less power.

**The live test** (the Mac, naval.map, 120 s, 32 seeds from 900,
`LOOKS=4 JOBS=8`; looks at 8, 16, 24 and 32 seeds). Every capability
off (`caps =`) read +0.54, +1.15, +0.92 and +0.54 errors: no stop, the
census to its end, its last reading the same as `pool.sh`'s (+0.11 +/-
0.21). A rookie (`skill = 0`): z -11.80 at 8 seeds, past the first
bound (4.14); the eight jobs stopped, none left; the re-read on seeds
932 to 963, z -5.54 at 8 seeds, past it again; the verdict outside, in
16 seeds of 32. Played again, it read the same to the digit. Defaults
against defaults without LOOKS: 0.00 over 8 seeds, `make census` as it
was.

**The verdict**: by the rule, **not adopted as the default**: (a) and
(b) hold, (c) does not (106% of the seeds). The fixed census stays the
census. `LOOKS` stays as an option for a screen where a large effect
is expected (z past 5: a part thought to carry the brain, a broken
change), where it reads in a third to a half of the seeds and keeps
the false alarm rate below the fixed one. Backlog 59 is done.

## 80. The guarded-base family after the front read, 25 October

Backlog 62. `make families` at LR 76's team_rotate change showed
a-raid-on-a-guarded-base at 281 of 400, 70.2%, under its 75% floor, and
the same at HEAD without the change. Bisected in a worktree: 81.8% at
fa8ba05, 3f19029 and 0828d4a; 70.2% at 5899e8e, the front read off
(LR 75). The family's own header names its mechanism: the rotation's
push point toward the front, 85.5% over 400 seeds against 50.5% with
`w_front_push` at 0 (LR 61). 5899e8e set `w_front`, `w_front_post` and
`w_front_push` to 0 and gave the front scenario its old `w_front` back,
so that scenario still tests the front read; this family was missed.

**The rule, set before the run** (`build/b62/NOTES.txt`): the family
sets `w_front_push = 0.75`, its old default, as 5899e8e did for the
front scenario. Confirmed if `make families` then holds every family at
or above its floor, this one included, on its own 400 seeds; if not,
the step stops, and no other weight is tried in it.

**The run** (the Mac, at 7c18851, the new defaults of LR 77):

| Family | Held | Floor |
| --- | --- | --- |
| a-raid-on-a-guarded-base, `w_front_push` 0 (the default) | 281 of 400, 70.2% | 75% |
| a-raid-on-a-guarded-base, `w_front_push` 0.75 | **326 of 400, 81.5% +/- 1.9%** | 75% |

Every other family held as before (a duel 63.0%, a ready gun 83.4%, the
rest at or near 100%). The brain's tests, 87 passed.

**The verdict**: by the rule, **confirmed**. The family keeps testing
the push point it was written for, 81.5% against the 81.8% it read
before 5899e8e under the old defaults. The defaults are unchanged: the
front read stays off for play, as LR 75's census found. The lesson is
CLAUDE.md's newest rule, already in: a default change runs `make
families`, so a weight set to 0 is caught where a scenario leans on it.
Backlog 62 is done.

## 81. Each default off again, on the new defaults, 25 October

Backlog 63. LR 77 made turtle and team_rotate off the defaults; LR 76
read each part against the old ones. A part that paid for an outgoing
brain may not pay for a turtle. The same twelve switches, team_rotate
now added (it is off), 200 fresh seeds (100000 to 100199), every map,
`SPLIT=2 JOBS=24` at `7c18851` (`build/switches/20261025-131009`),
13:10 to 15:05: 1 h 55 min. Below zero, the switch earns its place
(for team_rotate, below zero means adding it costs).

**The rule, set before the run** (`build/switches/NOTES-lr81.txt`): a
default whose removal (or team_rotate's addition) reads past two errors
above zero over every map, with no map past two errors the other way,
is read again on 400 fresh seeds before it changes. Anything else stays.

| Changed | Now (LR 81) | Old defaults (LR 76) |
| --- | --- | --- |
| dodge off | **-4.76 +/- 0.28** | -4.50 +/- 0.27 |
| posture off | **-0.51 +/- 0.22** | -0.88 +/- 0.23 |
| priced_crossing off | **-0.47 +/- 0.15** | -0.40 +/- 0.18 |
| board off | -0.37 +/- 0.21 | -0.67 +/- 0.25 |
| team_rotate **on** | -0.24 +/- 0.23 | (off: +0.42 +/- 0.20) |
| escort off | -0.06 +/- 0.06 | +0.03 +/- 0.08 |
| bridge_jobs off | -0.03 +/- 0.08 | -0.10 +/- 0.09 |
| column off | -0.02 +/- 0.11 | -0.13 +/- 0.10 |
| island_site off | -0.01 +/- 0.15 | +0.06 +/- 0.11 |
| forget off | +0.04 +/- 0.06 | -0.14 +/- 0.07 |
| duck off | +0.04 +/- 0.28 | +0.03 +/- 0.25 |
| cycle off | +0.10 +/- 0.13 | -0.09 +/- 0.15 |

**By map**: the dodge pays everywhere. The posture and the board each
pay most on atlantic (-1.90 +/- 0.47 and -1.80 +/- 0.47 off), and no map
is past two errors the other way. team_rotate on costs atlantic -4.13
+/- 0.70, as LR 76's re-read found, and pays only on fortressisles2
(+1.18 +/- 0.53). priced_crossing acts on four maps and pays on
fidos-airstrip (-3.83 +/- 1.14).

**The verdict**: by the rule, **no default changes**: no row is past
two errors toward a change. The posture and the board pay less on the
turtle than on the old brain (-0.51 against -0.88, -0.37 against
-0.67). Turtle's weights already hold the base, so the posture's lean
toward holding adds less. Neither difference is past two errors of the
pair. team_rotate off is confirmed a third time. Backlog 63 is done.

## 82. Why atlantic: where the switches move the time, 25 October

Backlog 64. In LR 81, atlantic is the map where the board (-1.80 +/-
0.47 off), the posture (-1.90 +/- 0.47 off) and team_rotate (-4.13 +/-
0.70 on) each count most. Why there? No new run: LR 81's census
(`build/switches/20261025-131009`) prints for every match each team's
score parts and the trial team's seat-seconds on each rung.
`scripts/rungs.py` reads them: map by map, the trial team's Expand,
Turrets, Hunt and Fortify seconds and its held ground, built and
bridges less the other two teams'. `-forget` (+0.04 +/- 0.06 off)
stands for the defaults. A reading only, set before reading: what the
trial team does differently on atlantic. No default changes on it.

**On atlantic** (54 matches a row):

| Row | Expand s | Turrets s | Hunt s | Fortify s | Held | Built | Bridges |
| --- | --- | --- | --- | --- | --- | --- | --- |
| -forget (the defaults) | 309 | 67 | 1 | 94 | -0.12 | -0.5 | +0.0 |
| -board | 211 | 194 | 29 | 97 | -1.33 | +20.2 | +4.6 |
| -posture | 210 | 194 | 29 | 97 | -1.35 | +20.0 | +4.6 |
| team_rotate on | 114 | 50 | 2 | 81 | -2.22 | -1.5 | -0.4 |

**Two mechanisms, not three.** The board's row is the posture's to the
second: the posture needs the board, so `-board` takes it too, and on
atlantic all of the board's worth is the posture's.

**Not that atlantic pays Expand more.** Over every row pooled, held
ground a 100 Expand seconds is +0.69 +/- 0.05 on atlantic, in the
middle (island +2.08, fidos-airstrip +1.86, europe +1.51; industry and
generated about 0, where Expand runs 1000 s a match and the ground is
already held).

**team_rotate takes atlantic's seats off the ladder.** The trial team's
seconds on the four rungs, the defaults against team_rotate on: atlantic
471 to 247, **-48%**, Expand alone 309 to 114. Elsewhere -3% to -22%
(big-lizard -22%, fidos-airstrip -19%, island -16%, the rest -13% or
less). Rotation pulls a seat out to push toward the objective, and on
atlantic, an ocean map, that seat is away from the ladder half the
match. The held ground falls with it (-2.22). team_rotate is off by
default since LR 76, so this is the why of a decision already made.

**The posture keeps atlantic's teams from building.** Without it the
trial team on atlantic builds 20 more things than the others and 4.6
more bridges (elsewhere +2.5 at most, naval), and spends Turrets
seconds (67 to 194) where it spent Expand (309 to 210). It loses 1.35
held for 99 Expand seconds: more than the slope's 0.69, so the loss is
not only the Expand time. On atlantic the bridges and turrets cost what
they took. Elsewhere the posture moves more Expand time (generated 1114
to 595 s) for less held (-0.65), because the ground there is held either
way.

**What the meter cannot say**: when in the match the seconds go, and
what a bridge on atlantic costs in builders' time. A meter line for
build time by kind would read the second.

**The verdict**: a reading; no default changes. Atlantic carries the
three switches through two mechanisms: rotation takes its seats off the
ladder, and the posture stops it spending on bridges and turrets. The
first is already off; the second already pays. Backlog 64 is done.

## 83. The squad's time by task: a meter line, 25 October

Backlog 65. LR 82 could not say what a bridge on atlantic costs in the
builders' time: the posture off builds 4.6 more bridges there, and the
meter counted what was built, not how long it took. A new count: each
second a seat is alive (where the kiting seconds are counted,
`Commander::think_released`), whether its squad is out and on what
task (`meter::SquadTask`): a Build by kind (road; bridge, a road whose
site is water or a bridge on the map; wall and concrete; pillbox; mine;
structure; boat), each covering the walk to the site and the work;
harvest; capture; repair; lift; the walk home; out with no task. By
group, the trial's apart, as the other counts. The match line:

    seconds the squad out (trial): 491 of 1331 alive (road 0, bridge
    16, wall 25, pillbox 56, mine 0, structure 0, boat 5, harvest 41,
    capture 173, repair 7, lift 11, home 157, idle 0)

**Checks.** The meter decides nothing. The same census at a6c71f3 and
with the count (atlantic, 4 seeds from 500, 300 s, defaults on both
sides) prints the same 12 match and 36 team lines, to the digit.
`a_squad_second_counts_by_its_task` tests the group, the bridge and the
line; the brain's tests, 88 passed.

**A first look**, not a reading (those 4 seeds, every seat): the squad
is out 37% of the seconds alive. Of that, the walk home 39%, captures
28%, pillboxes 11%, walls 9%, harvest 5%, bridges 1.5%. If it holds
over a census, the posture's cost on atlantic is not the bridges' own
work but the walking that each job adds. The reading is LR 82's rows
on atlantic with this line, its rule written first.

## 84. Rewards in the census score, 25 October

Backlog 66. Paul: "we want to improve Census with a reward system ...
Big points for capturing all neautral pillboxes . Good points for
taking enemy pillbox. Good points for doing damage to enemy pillbox.
Getting a direct hit with the main tank weapon is a very good amount
of points". And pillboxes "taken, defended". The census score (LR 8,
`ledger::score`) judged the win, kills less deaths, ground held over
time, works built and road laid. A pillbox counted only by being held.

**The terms** (`ledger::Tally::hear`, from the sim's events; a seat's
count, a team's score the mean of its seats'):

| Reward | Counted from | Worth |
| --- | --- | --- |
| a direct hit | `ShellImpact` of a `Direct` shell (its owner from `ShellLaunched`) on a hostile tank | 1.5 (about three kill, a kill 1) |
| pillbox damage | `PillboxDamaged` to a hostile-owned pillbox, in pillboxes' health | 1.5 a whole pillbox |
| a neutral pillbox taken | `PillboxCaptured`, `from` none | 3 |
| a hostile pillbox taken | `PillboxCaptured`, `from` a hostile | 6 |
| a defence | a kill of a hostile tank within `DEFEND_R` (16 tiles, twice a pillbox's reach) of a live pillbox of the killer's team | 1.5 |
| every neutral pillbox | the team itself took as many neutral pillboxes as began neutral (counted, since a pillbox lifted and set down is another id) | 15, once |

**The switch**: on by default; `CENSUS_REWARDS=0` scores as before.
The census prints `brain_census: rewards on` (or off) and each team
line ends with the rewards' part and its counts:

    team 1: score 18.21, ..., held 8.8, rewards 0.70 (direct hits 1,
    pillbox damage 0.0, pillboxes taken 3 neutral 0 hostile, defends
    0, all neutral no)

**Checks**: `the_rewards_count_their_events` (a hostile direct hit
counted, a teammate's and an indirect shell's not; damage to a neutral
pillbox not; each capture; a defence; every neutral pillbox for one
team, not the other; `without_rewards` the old score); the brain's
tests, 89 passed. On atlantic (4 seeds from 500, 300 s), with
`CENSUS_REWARDS=0` every team line matches LR 83's to the digit; on,
every term but defences and every neutral fired.

**The scale**: first set at a third of these (a direct hit 0.5, a
pillbox's damage 0.5, neutral 1, hostile 2, a defence 0.5, every
neutral 5), the rewards were 0.2 to 0.7 a seat on those seeds against
a score of about 17, of which held ground is 2 x 8.7: a nudge. Paul
chose "about a third" of the score, so each was tripled, the values in
the table. Tripled, on the same four seeds: 10% of the score at 300 s
(1.91 of 19.04), and **25% at the census's 900 s** (6.80 of 27.24).
The rewards are counts and grow with the match, while held ground is
averaged over it. The census reads a difference, so a term moves a
verdict by how much it differs between teams, not by its size alone.

**What the sim does, against Paul's description** (read, not
changed): pillboxes shoot tanks and drones, not each other; damage
does not slow their fire; at zero health a pillbox is dead (silent,
capturable), not "highly damaged and still functional"; repair takes
material, which comes from forest (harvest), depots or the start; a
pillbox of one's own side can be towed by two tanks or lifted, dead or
alive; towing through forest does not repair it. Those differences are
sim changes, each a step of its own.

## 85. Personalities, step 1: timid, aggressive, castle, 25 October

Backlog 67. Paul: "make sure these ambitions of personalities are
obvious. Such that timid or agressive would be very vissible", and
personalities "to want to get tight groupings of pillboxes". Three
profiles from existing weights (`profiles/`): **timid** (the posture
hard toward Defend and Fortify, Expand 0.1; close in at odds of 4,
mass 30 s, home at 75 armour or 8 shells), **aggressive** (past
raider: Expand 5; close in at 0.8, never mass, home at 10 armour or 1
shell, duck only near dead, the wounded hunted, one pillbox at home),
**castle** (castle 8 inside and 4 on the road, posts 6 apart, Fortify
5, mending 2).

**The rule, set before the run** (`build/personalities/NOTES.txt`): a
personality is plain to see if its signature reads past two errors its
own way, the trial team less the other two in the same match: timid,
deaths and kills both below; aggressive, both above; castle, built
above. The score reported, not judged.

**The run**: each against the defaults, 110 seeds from 110000, every
map, 900 s, 24 jobs, the rewards on, at 3e55c83; read by
`scripts/traits.py` (a seed's mean of its three matches, then the mean
and its error over the seeds).

| Trial less the others | Timid | Aggressive | Castle |
| --- | --- | --- | --- |
| score | +0.06 +/- 0.54 | **-2.10 +/- 0.56** | -0.34 +/- 0.35 |
| kills | +0.22 +/- 0.32 | -0.61 +/- 0.38 | -0.06 +/- 0.26 |
| deaths | -0.14 +/- 0.27 | **+1.15 +/- 0.31** | -0.06 +/- 0.28 |
| built | +1.13 +/- 0.97 | **-12.73 +/- 0.79** | **+4.01 +/- 0.60** |
| held | -0.03 +/- 0.14 | **-0.70 +/- 0.14** | +0.10 +/- 0.08 |
| rewards | -0.01 +/- 0.22 | -0.03 +/- 0.22 | **-0.45 +/- 0.19** |
| pillbox damage | -0.26 +/- 0.26 | **+0.85 +/- 0.26** | **-0.61 +/- 0.27** |
| neutral pillboxes taken | -0.07 +/- 0.09 | **+0.60 +/- 0.11** | **-0.18 +/- 0.08** |
| hostile pillboxes taken | +0.06 +/- 0.06 | **-0.28 +/- 0.08** | -0.01 +/- 0.06 |
| defends | **+0.39 +/- 0.15** | **-0.44 +/- 0.14** | -0.07 +/- 0.12 |
| its Expand s a match | 167 | 252 | 158 |
| its Fortify s a match | 133 | 36 | 146 |

**The verdict, by the rule**: **castle is plain to see** (built +4.01,
6.7 errors). **Aggressive is half**: it dies more (+1.15, 3.7 errors)
but does not kill more (-0.61, inside); it is plain to see in all else,
building 12.7 less, holding less, taking neutral pillboxes and
damaging hostile ones more, and it loses (-2.10 a seat, five maps past
two errors below). **Timid is not**: deaths and kills inside the
noise, only its defences up (+0.39). The defaults are already turtle
(LR 77): the posture at 0.95 toward Defend and Fortify, home at 50
armour. A timid style is a turtle with louder weights, and these
weights were near their ends already. By the rule, timid and
aggressive are made stronger in a second step, not kept as they are.
Castle stays as written.

**What a stronger step needs**: timid, a lever the defaults do not
already pull (a kiting ring farther out, no Hunt rung, the guard
inside the castle); aggressive, more kills, not only more deaths (its
closing in at odds of 0.8 trades a tank for less than one). Both are
behaviour, not values, so they want code: backlog 67's later steps,
with the cowboy and the pillbox collector.

## 86. The cowboy: spending weights, and the defaults spend, 25 October

Backlog 67, step 2. Paul: "coyboy tankers who always spend the
expensive ammo with long shots and using all the resources as fast
lauching like artillerty". Nothing in the brain weighed spending: the
gun shot at its target tank, a stormed depot's guns, and nothing else;
a longshot went every 30 s and only at a hostile structure; one strike
drone out at a time. Four weights (`Tactics`, at their old behaviour
by default when added): **shell_boxes** (a ready gun with no tank to
shoot at shells the nearest hostile pillbox in the indirect gun's
reach), **longshot_every** (30), **longshot_any** (with no hostile
structure, a longshot at the nearest hostile pillbox, else the target
tank), **strikes_max** (1). The meter's new `spent` clause counts the
shots and launches asked for, by kind and group, and
`scripts/traits.py` reads it. At the old values an atlantic census of
four seeds reads the same to the digit as LR 84's.

`profiles/cowboy.weights`: shell_boxes 1, longshot_every 5,
longshot_any 1, strikes_max 3, retreat_shells 1. **Rule, set before
the run** (`build/personalities/NOTES.txt` in the worktree
`treadcore-lr86`): plain to see if indirect shells and longshots both
read above the others past two errors.

**The census** (110 seeds from 120000, every map, against the
defaults): plain to see, and more. Indirect shells +172 a match,
longshots +141, strikes +129; **+11.54 +/- 0.89 a seat**, ten maps
past two errors above, none below. Without the rewards (score less
rewards, LR 84's old score) +5.20 +/- 0.49.

**Read again** (the rule for a style past two errors above the
defaults, LR 77; 400 fresh seeds from 130000): **+11.62 +/- 0.45**,
every map past two errors above (fortressisles2 the least, +5.23 +/-
1.43; generated +22.82). Kills +6.58, deaths -2.09, held +1.40,
pillbox damage +18.6 pillboxes' health, direct shells -23 (the gun
busy at longer range).

**Taken apart** (each alone, 110 seeds from 140000):

| Alone | Score | Kills | Deaths | Held | Rewards | Pillbox damage |
| --- | --- | --- | --- | --- | --- | --- |
| shell_boxes 1 | +7.19 +/- 0.81 | -0.26 | +0.13 | +0.95 | +5.27 | +18.51 |
| longshots (every 5, any) | +5.59 +/- 0.55 | +3.01 | -1.19 | +0.71 | +2.62 | +7.02 |
| strikes_max 3 | +1.46 +/- 0.56 | +2.05 | -0.97 | +0.20 | +0.21 | +0.28 |
| retreat_shells 1 | 0.00 exactly | 0 | 0 | 0 | 0 | 0 |

The longshots carry the fighting (+3 kills, -1.2 deaths; +2.97 without
the rewards). Shelling pillboxes is mostly the reward LR 84 set for
pillbox damage (+5.27 of +7.19); without it +1.92, from ground held.
Strikes kill more and die less. **retreat_shells does nothing**: the
retreat thresholds blend from the constants (4 shells, `LOW_ARMOR`) to
the weights by `w_smooth`, 0.05 by default, so 1 shell rounds back to
4, and `retreat_armor` moves the real threshold a twentieth of the
way. Turtle's "home at 50 armour" (LR 77) and timid's 75 (LR 85)
barely acted: part of why timid read as the defaults.

**The change**, by the rule: the spending weights at the cowboy's
values are the defaults (`retreat_shells` left at 4, since it does
nothing). `profiles/steady.weights` keeps the old spending (the
defaults of LR 77 to 85) and `classic.weights` gains it. `make
families` then found the four dodge families under their 99% floors
(91.3% to 96.5%): with `shell_boxes`, a tank waiting out a shell shot
at a neutral pillbox and turned its hull into the splash. **A pillbox
shot now waits while a hostile shell is coming down within the splash
and 3 tiles of the tank**: the four back to 100%, the duel family 63%
to 78.5%, every family over its floor. `the_default_match_plays_as_
teams` lost its pings: on its one seed the pinging seat, with the
cowboy's drones, happened never to call; with longshots every 30 s it
pings 12 times. The test builds its teams on steady's spending, as LR
77 pinned the mechanism tests. The brain's tests, 89 passed.

The fix came after the census, so the defaults as changed were read
once more against steady (the old defaults).

**The pair** (the rule in `build/NOTES3.txt` of the worktree
`treadcore-lr86b`, set before: the new defaults stand if past two
errors above zero with no map past two errors below; trial the
defaults as changed, base `steady.weights`, 400 fresh seeds from
150000): **+11.64 +/- 0.43 a seat**, every map past two errors above
(europe the least, +5.54 +/- 0.43; island +21.91). Kills +6.77, deaths
**-2.49** (-2.09 before the fix), held +1.35, pillbox damage +17.7.
Without the rewards, **+5.52 +/- 0.25**: four times turtle's +1.40 on
the old score alone.

**The verdict**: by the rule, **the cowboy's spending is the
defaults**: shell_boxes 1, longshot_every 5, longshot_any 1,
strikes_max 3. The brain spends what it carries. Two notes for what
follows. The rewards (LR 84) pay shelling pillboxes most, and a census
on the old score would have adopted it too, at half the size. The
retreat weights barely act through `w_smooth` 0.05; a timid or
aggressive personality that goes home sooner or later needs them to
act, which is the next step's first change.

## 87. The methods so far, and the census as a learner, 25 October

Backlog 69. Paul: "lab report about these new methods and looking
forward into running census and using this like machine learning."
A review, no run: what the last ten sections added to the way the
brain is measured, what they found about where gains come from, and a
plan for running the census as a learning loop.

### The instrument, as it stands

| Method | Section | What it does |
| --- | --- | --- |
| The fair paired census | 24, 71 | A seed's difference: the trial team less the baseline's, a seat, each team in the trial seat once; the mean and its error over seeds. Outside two errors is the bar. |
| The rule before the run | 24 on | What would confirm a change is written to the run's NOTES before it starts. |
| Read again on fresh seeds | 76, 77, 86 | A style past two errors is read again on 400 seeds none read before before a default changes. |
| The sequential census | 78, 79 | `LOOKS=8`: stops at an O'Brien-Fleming bound, an early stop read again. An option for large effects; it costs seeds on close calls. |
| Families as a guard | 47; 80, 86 | `make families` at every default change: scenarios over many seeds with floors. It caught a front weight a family needed (LR 80) and a tank shooting itself into a splash on 4% of seeds (LR 86), neither visible to the census. |
| Each part off | 73, 76, 81 | The switch census: every capability removed in turn. |
| Taken apart | 86 | A winning profile's weights each alone: which part carries it. |
| The meter | 5 on; 83, 86 | Per match and group: rungs, postures, dodges, kites, the squad's time by task, shots and launches. |
| `rungs.py`, `traits.py` | 82, 85 | A census read by map and by behaviour: the trial team's counts less the others', paired by seed. A personality's signature. |
| Rewards in the score | 84 | Direct hits, pillbox damage and captures, defences. `CENSUS_REWARDS=0` the old score. |
| Worktrees on the machine | 86 | Uncommitted code measured on the census machine without touching its tree. |

### Where the gains came from

| Change | Kind | Reading, a seat |
| --- | --- | --- |
| The posture's seven weights by SPSA (LR 74) | continuous tuning | -0.00 +/- 0.14: a ridge, not a peak |
| The dodge's numbers by SPSA (LR 43, 69) | continuous tuning | +0.88, not read again |
| Turtle (LR 77) | a style, hand-set | +1.40 +/- 0.18 |
| team_rotate off (LR 76) | a switch | +0.55 +/- 0.15 |
| The cowboy (LR 86) | new behaviour, hand-set values | +11.62 +/- 0.45 |

Tuning the weights of behaviour the brain already had found flat
ground. The large gains came from behaviour the brain did not have:
spending the drones and shells it carried. A learner over today's
weights will polish. It will not find the next cowboy unless the
behaviour exists to be weighted. Two other findings bear on any
learner. A weight can be dead: the retreat weights act through
`w_smooth` 0.05, a twentieth of the way (LR 86), and a search over
them reads noise. And a score can be gamed: shelling pillboxes earned
+5.27 of its +7.19 from the pillbox-damage reward set an hour earlier
(LR 84, 86).

### The census as machine learning

The census is a noisy, paired, black-box objective. One evaluation of
a weight vector is a census of N seeds: about 7 minutes for 48 to 110
seeds and 20 to 30 minutes for 400 on the machine's 24 threads. The
pieces map onto a learning loop like this:

| Learning | The census |
| --- | --- |
| The objective | The paired score difference, rewards on; the old score beside it as a check on reward hacking |
| A training batch | A step's fresh seeds, never reused |
| The test set | 400 seeds no step saw, read once, with the rule written before |
| Constraints | Every family over its floor; no map past two errors below |
| Regularisation | Few weights a search; a change must read on every map, not one |
| Preregistration | The NOTES rule |

**The plan**, in the order it pays:

1. **Make the dead weights act.** The retreat thresholds direct (or
   blended by their own weight, not `w_smooth`), so timid and
   aggressive can differ and a search over survival reads something.
   Check every weight's slope before tuning it: a one-census screen of
   each weight at its range's ends, the switch census for weights.
2. **A league, not a single opponent.** Every learner so far climbed
   against today's defaults, which move. Keep fixed opponents
   (`classic`, `steady`, each adopted default) and score a candidate
   against the league: the round robin (LR 77) as the evaluation, Elo
   from the ledger (`ledger::ratings`, LR 8) as its summary. A
   candidate that beats today's defaults by losing to an old one is a
   cycle (backlog 61) and is caught.
3. **Quality-diversity over the personalities.** `traits.py`'s
   signature (kills, deaths, built, pillboxes taken, spending, rung
   seconds) is a behaviour descriptor. MAP-Elites keeps the best brain
   in each cell of a grid over two or three of them: the best timid,
   the best cowboy, the best castle. That is Paul's list of
   personalities, found and tuned by the census instead of set by
   hand, each guaranteed to be plain to see because its cell says so.
4. **Batch search on the threads.** SPSA spends a census a step on two
   points. With 24 threads a step can read 24 candidates on fewer
   seeds each (CMA-ES or a batched Bayesian optimiser), then read the
   best few again on more seeds: the two-stage census of LR 79, used
   for selection, where it saves seeds.
5. **Context, then policy.** Atlantic carries the posture and rotation
   (LR 82); the cowboy pays +22 on island and +5.5 on europe. Weights
   by map features (water share, depots, size) are the first step
   from a weight vector toward a policy. A learned policy (the ladder
   picked from the board's state by a trained scorer) is the far end.
   The census and the families stay its judge.

**Guards that do not change**: fresh seeds every step; a held-out
reading with its rule before any default moves; `make families` at
each default change; the old score reported beside the rewarded one;
every map read, not only the pool. A learner that wins the pool by
losing a map, games a reward, or breaks a family has not won.

**Next** (backlog 69, step by step): the retreat thresholds made to
act and the weight-slope screen; then the league evaluation; then
MAP-Elites over the personalities, a night on the machine.

## 88. The longest run: a night's plan, and what we expect, 25 October

Backlog 69, its first night. Paul: "can you plan about 10 hours a
census", then "write about our expectations. the longest run." Three
blocks queued on the census machine at 7c97aa9 (`build/night/run.sh`,
started 18:40), each with its rule written before it, and our
expectations written here before any of it plays, to be scored against
what the night reads. Every census: every map, 900 s, 3 respawns, 24
jobs, a frozen binary, the rewards on.

**Block 1, the league row** (8 censuses, 110 seeds from 160000, about
65 min): each profile as the trial against the new defaults: classic,
steady, timid, aggressive, castle, raider, expander, navy. A reading,
no default changes; timid, aggressive and castle read against LR 85's
signatures again.

**Block 2, the slope screen** (32 censuses, 110 seeds from 170000, the
same seeds for every row, about 4 h 20 min): sixteen weights each at
half and double the default (longshot_every, strikes_max,
pillbox_worth, strike_worth, engage_odds, press_odds, mass_for,
w_wounded, w_finish, w_focus, w_in_range, w_exposure, w_stick,
w_pos_expand, castle_inside, w_mine; the retreat weights left out, LR
86). Rule: an end past two errors above the defaults with no map past
two errors below is a candidate for a 400-seed re-read in a later
step; a weight inside the noise at both ends is flat here and leaves
later searches.

**Block 3, SPSA on what the screen finds** (about 3 h 15 min):
`build/night/pick.py` takes the five weights with the largest gap
between their ends (|double - half| over the root of the squared
errors), set before the screen so no one picks by eye. SPSA from the
defaults over them, 24 steps of 48 fresh seeds from 200000, then its
point against the defaults on 400 held-out seeds from 300000. Rule:
promoted only if past two errors above zero with no map past two
errors below, and only after `make families`, in the morning.

**What we expect** (to be scored in the morning):

| Run | Expected |
| --- | --- |
| steady | about -11 (LR 86's pair from the other side; -10 to -13) |
| classic | about -13: the spending and turtle's lean both lost |
| timid, castle | -1 to +1; castle's signature passes again, timid's fails again (its retreat weights barely act) |
| aggressive | -1 to -3, dying more |
| raider, expander, navy | -0.5 to -2.5 each, as against turtle in LR 77 |
| any profile above the defaults | none |
| the screen | 10 to 12 of 16 flat at both ends; about 1.5 of 32 rows outside by chance |
| longshot_every | half flat or a little better; double worse by 1 to 3 |
| strikes_max | double flat or a little better; 2 a little worse |
| castle_inside double | a little worse |
| candidates for a re-read | at most two |
| pick.py's five | longshot_every and strikes_max among them |
| SPSA | longshot_every down, strikes_max up, the rest little |
| the held-out point | +0.3 to +1.5, more likely inside the noise; promotion about one chance in three (LR 74 read -0.00 on fresh seeds) |

If the night says otherwise, the night is right.

**Block 1, read at 19:33** (written after it played; the expectations
above stand as written). Each profile less the new defaults, a seat,
110 seeds from 160000:

| Profile | Reading | Expected | |
| --- | --- | --- | --- |
| steady | -9.24 +/- 0.64 | -10 to -13 | missed: a smaller loss |
| classic | -8.73 +/- 0.55 | about -13, below steady | missed: above steady |
| timid | +0.70 +/- 0.52 | -1 to +1, signature fails | held, held |
| aggressive | -1.86 +/- 0.53 | -1 to -3 | held; deaths +0.18 (inside), kills -0.91 |
| castle | +0.32 +/- 0.34 | -1 to +1, signature passes | held (built +1.85), held |
| raider | -1.41 +/- 0.51 | -0.5 to -2.5 | held |
| expander | -1.24 +/- 0.47 | -0.5 to -2.5 | held |
| navy | -0.23 +/- 0.40 | -0.5 to -2.5 | missed narrowly, inside the noise |

Six of nine held. Classic, the old even-handed style with the old
spending, lost less than steady, turtle's lean with the old spending:
without the cowboy's drones the turtle lean may cost, the reverse of
LR 77. A census of turtle's lean on today's brain would say. Blocks 2
and 3 are playing.

**Blocks 2 and 3, read on the morning of 26 October** (written after
they played; the expectations above stand as written). The night ended
at 00:42, six hours in, not ten: a census of 110 seeds took about 6.5
minutes, not 8.

The screen, each end less the defaults, 110 seeds from 170000 (the
same seeds for every row); the gap is pick.py's:

| Weight | Half | Double | Gap |
| --- | --- | --- | --- |
| strikes_max | -1.19 +/- 0.53 | +0.76 +/- 0.39 | 2.96 |
| longshot_every | +0.59 +/- 0.49 | -1.45 +/- 0.51 | 2.88 |
| w_focus | +0.78 +/- 0.43 | -0.98 +/- 0.47 | 2.76 |
| mass_for | +0.33 +/- 0.31 | -0.67 +/- 0.30 | 2.32 |
| castle_inside | -1.17 +/- 0.36 | -0.05 +/- 0.34 | 2.26 |
| w_pos_expand | +0.18 +/- 0.24 | -0.58 +/- 0.28 | 2.06 |
| w_wounded | -0.36 +/- 0.48 | +0.96 +/- 0.49 | 1.92 |
| w_finish | -1.07 +/- 0.47 | -0.34 +/- 0.39 | 1.20 |
| w_stick | +0.34 +/- 0.48 | -0.50 +/- 0.53 | 1.17 |
| w_in_range | -0.25 +/- 0.46 | +0.36 +/- 0.50 | 0.90 |
| engage_odds | +0.56 +/- 0.44 | -0.01 +/- 0.51 | 0.85 |
| strike_worth | +0.16 +/- 0.45 | +0.67 +/- 0.48 | 0.78 |
| press_odds | -0.59 +/- 0.38 | -0.18 +/- 0.40 | 0.74 |
| pillbox_worth | +0.27 +/- 0.22 | +0.28 +/- 0.19 | 0.03 |
| w_mine | +0.00 +/- 0.00 | +0.00 +/- 0.06 | 0.00 |
| w_exposure | +0.00 +/- 0.00 | +0.00 +/- 0.00 | 0.00 |

No candidate: no end reads past two errors above the defaults. Seven
rows read past two errors, every one below (strikes_max half,
longshot_every double, w_focus double, mass_for double, castle_inside
half, w_finish half, w_pos_expand double): the defaults sit at or
near the top of each axis alone. Nine weights are flat at both ends.
w_exposure and w_mine read exactly zero at both ends, every seed: in
a census of every map they do not act at all. Why is not yet looked
at (a gate, or a bug); they leave later searches either way.

SPSA (`build/spsa/20261025-230519`, 24 steps of 48 seeds from 200000)
over pick.py's five walked far past the screen's range:

| Weight | Default | SPSA's point |
| --- | --- | --- |
| strikes_max | 3 | 46.68 (rounded, the cap gone in effect) |
| longshot_every | 5 | 11.04 |
| w_focus | 0.5 | 0.444 |
| mass_for | 12 | 52.36 |
| castle_inside | 4 | 18.66 |

Its held-out read, 400 seeds from 300000: **+0.597 +/- 0.298, z
2.002**, no map past two errors below (fortressislesx -0.94 +/- 0.97
the lowest). Past the rule's bar by two thousandths of an error.

The rule asked next for `make families`, in the morning with Paul. On
the Mac, the point set on every family (`SET=`): all nine hold. Only
the duel moves, 73.5% +/- 2.2% against 78.5% at the defaults, inside
the noise and far over its 55% floor (`build/night-am/`).

A pass by 0.002 errors, from a point no part of the night read alone,
is LR 74's case again. One more census, its rule written first in
`build/reread/NOTES.txt` on the machine: the point against the
defaults on 400 fresh seeds from 400000, promoted only past two errors
above with no map past two below; we expected +0.3 +/- 0.3.

| Map | Held-out (300000) | Read again (400000) |
| --- | --- | --- |
| every map | +0.60 +/- 0.30 | **+0.09 +/- 0.27** |
| industry | +0.91 +/- 0.85 | -0.05 +/- 0.88 |
| island | +1.06 +/- 0.82 | -0.94 +/- 0.84 |
| naval | +2.37 +/- 1.28 | -0.09 +/- 1.03 |
| big-lizard | -0.47 +/- 1.48 | -0.66 +/- 1.29 |
| constanine | +0.63 +/- 0.76 | +1.47 +/- 0.54 |
| fidos-airstrip | +1.65 +/- 1.06 | +1.27 +/- 1.09 |
| fortressisles2 | +0.14 +/- 1.03 | -0.29 +/- 0.93 |
| fortressislesx | -0.94 +/- 0.97 | -1.71 +/- 0.91 |
| atlantic | +0.97 +/- 0.84 | +0.86 +/- 0.66 |
| europe | +0.13 +/- 0.56 | +1.00 +/- 0.48 |
| generated | +0.13 +/- 0.96 | +0.10 +/- 0.79 |

Inside the noise (z 0.33): **not promoted; no default changes.** The
two reads pooled, 800 seeds: +0.34 +/- 0.20, z 1.71. Fortressislesx
reads below both times, -1.33 +/- 0.66 pooled, just under two errors;
constanine and europe above both times. A point that trades maps, if
anything, and a small one.

**The expectations scored**, blocks 2 and 3:

| Expected | Read | |
| --- | --- | --- |
| 10 to 12 of 16 flat | 9 | missed by one |
| about 1.5 rows outside by chance | 7, all below | missed: the slopes are real, and fall away |
| longshot_every half flat or better, double worse by 1 to 3 | +0.59 inside; -1.45 | held |
| strikes_max double flat or better, half worse | +0.76 inside; -1.19 | held |
| castle_inside double a little worse | -0.05; half lost instead | missed |
| at most two candidates | none | held |
| pick.py's five hold longshot_every and strikes_max | both, first and second | held |
| SPSA: longshot_every down, strikes_max up, the rest little | 11.0 up; 46.7 up; mass_for and castle_inside x4 | one of three |
| the held-out point +0.3 to +1.5, more likely inside | +0.60, past by 0.002 | held, at the edge |
| promotion about one chance in three | not promoted, on the second read | held |

Six of ten held; with block 1, 12 of 19. The misses share a cause:
we thought the defaults sat on a flat ridge (LR 74), and on these
sixteen they sit on a peak, each axis falling away both ways. SPSA,
started on that peak, walked out along a direction where the score
barely moves, and one census on 400 seeds read a little high. The held-out read was meant to catch that, and on its own it
did not: a single read at the bar, the bar is a coin with a two per
cent edge. The guard that caught it was the second read.

Proposed, for Paul: an SPSA point is promoted only after two
held-out reads (or one of 800 seeds), and SPSA is bounded to the
screen's range, half to double, so it does not wander where no census
has looked. Next for backlog 69: why w_exposure and w_mine never act;
the retreat thresholds made to act; then the screen over the rest of
the weights.

## 89. The second day: why two weights never acted, every weight screened, 26 October

Backlog 69. Paul, on the morning read: "1. yes. yes." (the two arms
below, and LR 88's proposal: an SPSA point promoted only after two
held-out reads, SPSA bounded to half and double), then "I want you
nest ideas to improve in best industry practices. Start again. We got
another day. ... we have been adding more variables. Please start
more analysis and converge into good values. Start on remote."

### Why w_exposure and w_mine read exactly zero

Read on the Mac with a probe in `Cycle::improvement`, removed after.

**w_exposure is tied.** `Tactician::stand` (`tactics.rs`) prices each
of seven points on the arc as `guns * w_exposure + (|k| / 3) *
w_flank`, the cheapest taken. The flank term is at most `w_flank`,
0.3. Any `w_exposure` over 0.3 makes one gun dearer than any bearing,
so the order is always fewest guns, then bearing: 0.5, 1 and 2 pick
the same point every time and play the same match to the bit. The
weight acts only under 0.3, where a tank takes one more gun to keep
its bearing. The same tie makes **w_flank** inert anywhere under
`w_exposure`: its half and double (0.15, 0.6) are predicted to read
exactly zero.

**w_mine almost never decides.** An improvement takes the largest of
a mend (`w_mend` times the most hurt pillbox's hurt, offered once a
pillbox is a tenth hurt), a mine (`w_mine * 0.5`, 0.25) and works
(`w_works * 0.5`). The probe priced each improvement step at half,
the default and double, over 24 census games (every map, seeds from
500000):

| Improvement steps, 165 | Count |
| --- | --- |
| the same pick at all three | 159 |
| a mine at double, a mend otherwise | 6 |
| a different pick at half | 0 |
| works offered at all | 0 |

A mine is built when nothing needs mending, at any weight. A mend
loses to a mine only when the most hurt pillbox is under w_mine / 2
hurt, between a tenth and a quarter at the default: rare. Works were
never on offer (no free pad by the base, or not the material).
Neither is a bug; both are weights whose range of action lies outside
half to double.

### The day (`build/day/` on the census machine, started 09:21)

Rule and expectations written first in `build/day/NOTES.txt`. Every
census: every map, 900 s, 3 respawns, 24 jobs, rewards on.

**A. Arms** where the three can act, 110 seeds from 170000 (the
screen's): w_exposure 0.15, w_mine 2 (a mine before any mend), w_flank
1.5.

**B. The screen of every remaining scalar weight**, in two stages
(successive halving, as in algorithm configuration: irace, Hyperband):
68 weights at half and double (a weight bounded by 1 at halfway to 1
instead; w_duck, at 1, half only), 135 censuses of 55 seeds from
170000. Any weight with an end past 1.5 errors or a gap past 1.5 is
read again on all 110. Left out: the switches (thresholded 0/1), the
skill dial, `long_game` (it changes the score itself), `assist`,
`upgrade_vs_mend` (no upgrades yet), the front weights (off since LR
75), `dodge_hold` (0), and the retreat thresholds (blended by w_smooth
0.05; making them act is a change to the brain).

**C. Bounded SPSA** (`scripts/spsa.sh`, `BOUND=2`, new): the eight
largest gaps over both screens, none inert, each kept within half and
double of its default; 24 steps of 48 seeds from 800000.

**D. Two held-out reads** of SPSA's point: 400 seeds from 900000 and
400 from 1000000.

**Rules.** An arm or screen end is a candidate only on a 110-seed read
past two errors above the defaults with no map past two errors below;
a candidate goes to Paul, and no default changes from a screen alone.
SPSA's point is promoted only if both held-out reads pass that bar and
`make families` then holds on the Mac.

**Expected.** w_flank's two ends exactly zero. The three arms act and
read inside the noise, w_exposure 0.15 more likely below. Stage 1:
about 7 of 135 ends past two errors by chance alone, more below than
above (the defaults a peak, LR 88); 5 to 15 weights inert. At most
three candidates after stage 2. SPSA's point within the bounds by
construction; the held-out reads +0.0 to +0.5 each; promotion about
one chance in five. Cost: about 13 hours.

### The weight ledger

A dashboard of the weights over time, as Paul asked: the count of
weights at each commit of `weights.rs` (68 on 18 October, 109 on 25
October), the sixteen default changes, every weight's range tried (as
a default, in a census, or in the screen) as a share of today's
default, the screen's two ends a weight, and every census on the
census machine (70) with its two errors. Its data are files built from
git and from `build/census` on the machine; the day's rows are added
as they read. https://claude.ai/artifact/KdMP63zpmJVWgm4ChwgBpf

### Next ideas from practice

What LR 87 did not already list, from algorithm configuration, A/B
testing at scale, and engine testing (Stockfish's fishtest):

1. **Correct for many comparisons.** A screen of 135 ends at two
   errors expects seven passes from chance; LR 88's SPSA point passed
   its held-out read at z 2.002 and then read +0.09. Read a screen with
   a false discovery rate (Benjamini-Hochberg at 10%) and shrink each
   end toward zero by its error (empirical Bayes) before ranking. The
   winner's curse is the reason a searched point needs its second read.
2. **SPRT for promotion.** Fishtest promotes a patch by a sequential
   probability ratio test between two hypotheses (no gain against a
   gain worth having), which stops early both ways. The census's
   O'Brien-Fleming looks (LR 78) stop only for large effects. An SPRT
   with bounds 0 and +0.3 a seat would end most held-out reads well
   before 400 seeds.
3. **Variance reduction.** The pairs already share seeds (common random
   numbers). Two more: stratify by map (each map's difference weighted
   by a fixed share, so a run's draw of maps adds no noise), and CUPED
   (regress the paired difference on what is known before the match:
   the map, the start's distance to the nearest depot, the team's
   neutral pillboxes in reach). Either can cut the seeds a reading
   needs; how much is itself a census to run.
4. **One results ledger.** Every census's commit, binary hash,
   `run.env`, trial and pooled result in one table on the machine, as
   experiment trackers keep (MLflow, Weights & Biases), read by the
   weight ledger. Today the record is spread over `build/` folders and
   NOTES files.
5. **A canary census.** Each brain commit read against the last tagged
   defaults on a fixed 110 seeds, nightly: drift seen the day it comes,
   as performance tests gate a build.
6. **Screening designs.** A definitive screening design reads k weights
   in about 2k + 1 censuses, every census moving every weight, and
   separates main effects from curvature (Jones and Nachtsheim 2011).
   Against one weight at a time it shares each census's noise across
   all weights, so each estimate needs fewer seeds.
7. **More machines, one census each.** Paul can add CPUs. A census
   stays on one machine (CENSUS.md section 5); a queue of censuses can
   be dealt to several, each read against its own defaults, as fishtest
   deals games to its workers. The screen's 135 rows would split
   across two machines in half the time.
8. **A learned brain.** LR 90.
