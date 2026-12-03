# The Placement Planner and Its Oracle (D4a)

**Check-in report CI-107.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, and a Claude Code session on the Mac
driving orrery. 2 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 160;
`LAB-REPORT-DEPLOYABLES.md` section 13; journal 0135.

---

## Abstract

A planner that places pillboxes as a tower-defense player places
towers (`siting.rs`), and an oracle that plays a pillbox on every
candidate site to find the best (`PLACEMENT=1`), run on the fleet as
the orrery harness kind `placement`. Over nine reads, the measure itself
was corrected three times: the match ended with the bait; kills were
counted twice; an unfed pillbox's magazine capped every site. The
planner gained four terms: exposure, feed as the game's rule, guard, and
guard graded. Two changes were refuted: a weight fit (by its own
leave-one-out check) and planning a pair together. Not confirmed: a single pillbox lands within about 5% of the optimum (P1 0.044, P3 0.045), a pair does not (P2 0.247 and 0.269); stopped by plan.

## I. Intent

Paul's prompts, word for word, in order:

> yes census all-Line is fine. commit push, then start D4. also. It would be nice, to have the main fleet command to have a tow trailor or perhaps even battle tech experimental deployment on top of your tank . A Fleet Commander Tank , at that point you are a tank upgradable pillbox. The upgrade is expensive, but very rewarding.

> continue. iimpliment. assume my agreement . like the plan.

> yes push to orrery too, option 2

> yes, do a and b. continue.. and is all good.

## II. Decision log

| Decision | Cause |
| --- | --- |
| D4 split: D4a, the planner and its oracle, with no default changed; D4b, the brain places with it | a default change needs the census and the families; the planner had to be shown first |
| The oracle's files in `scenarios/placement/`, not the gauntlet | they test the planner, not a brain; every brain row would read the same |
| Kill-equivalents, then damage ÷ armour | a lone pillbox seldom finishes a tank; the first form counted a kill twice (2.05) |
| `play_out` | the bait's death ended the match with the pillbox standing (run 3 void) |
| A depot at home | 8 shells finish one tank; every site capped at 1.05 (run 4) |
| exposure | run 1: P2's pair bunched where a 10-tile gun outranges an 8-tile pillbox |
| feed as `PILLBOX_SUPPLY_REACH` | the game's own rule |
| guard, then graded | P1's table: sites within 8 of home read 2 to 2.7, beyond nearly 0; then the edge site at 8.0 was the worst within reach |
| fits rejected | each moved one weight for one case, and the case left out did not follow |
| Fleet instead of this machine | 42 s on boburner against more than an hour here; tables match to the digit across machines |
| Top-3 condition restated (within 2 se) | dozens of sites within hundredths; restated before the run it judged (Paul: "yes, do a and b") |
| Joint pair planning tried, set aside | P2's pair went to the gaps: 1.75 against greedy's 2.63 |
| Saturating cover | in every case the optimum had less cover than the pick (the Mac session's analysis) |

## III. Method

Each read is `PLACEMENT=1 PLACEMENT_RUNS=20 PLACEMENT_GRID=2`, seeds from 9,600,000, one fleet job per file (`fleet-queue.py DIR new placement runs=20 grid=2 files=pN host=...`), census-bin on the commit named.

| Commit | Change | Runs (machine) | P1 | P2 first, second | P3 |
| --- | --- | --- | --- | --- | --- |
| local, runs 1 to 4 | the measure corrected | athabasca | void | void | void |
| dd7bfc4 | fed; exposure | r0346 (boburner), r0347 (saskatchewan-2), r0348 (boburner) | 0.16 | 0.25, 0.33 | 0.05 |
| 7deb243 | guard | r0349 (jaguaribe), r0350 (columbia), r0351 (whitewolf) | 0.16 | 0.32, 0.22 | 0.05 |
| f7e7fc6 | guard graded | r0352 (boburner), r0353 (saskatchewan), r0354 (boburner) | 0.044 | 0.247, 0.269 | 0.050 |
| f16926d | the pair planned together | r0355, r0356, r0357 | 0.047 | 0.327, 0.351 | 0.050 |
| f2874f9 | greedy; cover saturates | r0358, r0359, r0360 | 0.044 | 0.247, 0.269 | 0.045 |

## IV. Results

On f2874f9: regret 0.044, 0.247, 0.269, 0.045; the planner's top three within two standard errors of the optimum on P1 only. The rule (≤ 0.25 in every case; top three on two files of three) is not met. Every fit of the weights failed its leave-one-file-out check.

## V. Discussion

The oracle is the stronger instrument: it finds the best site by
playing it. A hand-made worth reaches single pillboxes (P1, P3 near
0.05) but not yet a pair, which does best clustered deep by home. Six terms against four cases is the edge of what hand-made terms can claim; the oracle's tables are the better teacher. The fleet made it possible: a file in under a minute on boburner, against more than an hour on this machine.

## VI. What is not built

D4b (the rules brain placing with the planner; G34 to G36; census and
families), and everything after it in the plan.
