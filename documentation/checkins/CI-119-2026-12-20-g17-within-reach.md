# G17's Deposit Within Reach

**Check-in report CI-119.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair. 20 November 2026;
on main 20 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 171; journal 0147;
orrery `docs/scalars-lab-report.md`.

---

## Abstract

The gauntlet file G17 placed its ore deposit 28 tiles from the tank's
base. A tank runs ore only within `ore_reach` of its base, so the file
failed every candidate with `ore_reach` under 28. Those were all 21
candidates since 16 November that carried the one scalar the census
reads as winning (+0.60 a seat at 20). The deposit is now 16 tiles away.
G17 with `ore_reach` 20 passes 200 of 200, where it passed 75.5%.

## I. Intent

Paul, after reading orrery's table of the scalars that win: "Love it.
Implement your suggestions. Good job. Please also cover the GPU islands.
In fact, is there an Island that needs a bunch of work. Lets help."

## II. Decision log

| Decision | Cause |
| --- | --- |
| Move the deposit, not the floor | The file is about the chain; a lower floor would test less of it |
| 16 tiles, not 20 | `<=` at exactly 20 is an edge; 16 leaves room and keeps the chain's order |
| Leave the training course's copy | It trains a net and does not guard a promotion |
| Send 20, not 10 to 14 | G13 and G14 collapse under about 15 (2% and 3% at 12.77) |

## III. Method

The census binary built at 81e0df3 on this Mac. `GAUNTLET=1
GAUNTLET_RUNS=200 GAUNTLET_BRAINS=scripted GAUNTLET_WEIGHTS=FILE
census-bin --ignored learn::harness::train`, with `ore_reach` at 20, at
40 and at 12.77, before and after the change. Then `census-bin` for the
brain's tests.

## IV. Results

| `ore_reach` | G17 before | G17 after |
| --- | --- | --- |
| 40 | 100.0% | 100.0% |
| 20 | 75.5% ± 3.0 | 100.0% |
| 12.77 | — | 70.0% ± 3.2 |

Every other file is identical, run for run. 178 tests passed, 0 failed.

## V. Discussion

A scenario that places things at fixed distances pins every distance
dial whose range crosses them. G17 was written on 2 November, when
`ore_reach` stood at 40.

## VI. What is not built

A check that no gauntlet file pins a tuned reach.

## VII. Paul's decisions

Move the deposit (the first of the three choices offered).
