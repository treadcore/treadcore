# The Pilot Keeps Its Bubble Up

**Check-in report CI-120.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair. 20 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 172; journal 0148;
orrery `tools/pilot-terms.py`.

---

## Abstract

The Pilot (style 18) is a crucible net alone at the wheel. It scored
about 48 a seat under the rules, and the census read its team at -23 a
seat. It had six interceptors and never launched one: 84% of its deaths
were by strike drones. The one-net brain now launches them as the
RuleBot does. The Pilot's seats gain +5.31 +/- 0.65 on the same 52 seeds.

## I. Intent

Paul, after orrery offered to find where the Pilot loses its points:
"ok. code it."

## II. Decision log

| Decision | Cause |
| --- | --- |
| A reflex in the brain, not a net output | A crucible net has no drone sense or order; a new output would part the GPU's nets from the game's |
| The RuleBot's own numbers (2, 4, bubble 8) | They are proved in the game; the guard is the tank's, not a choice for the net |
| The orders after the net's | The net's drive comes first, as every test of it expects |

## III. Method

orrery's `tools/pilot-terms.py` on the census's REWARD_LOG, the Pilot's
census against the rules' on 52 seeds from 981,000,000, 900 s, every
map. Causes of death by `CENSUS_ACTS=1` on 24 seeds of a team all of
Pilots, 300 s. Then the census of this tree on the same 52 seeds, read
seed by seed on the Pilot's seats.

## IV. Results

| | Pilot's seats | team, a seat |
| --- | --- | --- |
| before | 25.5 | -21.71 +/- 1.04 |
| with the guard | 30.8 | -18.98 +/- 1.28 |

Paired: +5.31 +/- 0.65 a seat. treadcore-brain: 207 passed, 0 failed.

## V. Discussion

A brain is trained only on the orders it can give. The Pilot's evolution
had no way to find the bubble, so its runs read about +0.4 each.

## VI. What is not built

Building for the Pilot; a sense of drones for crucible's nets.

## VII. Paul's decisions

Merge and push (20 December, "continue").
