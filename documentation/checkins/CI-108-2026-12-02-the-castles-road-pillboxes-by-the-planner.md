# The Castle's Road Pillboxes by the Planner (D4b)

**Check-in report CI-108.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, and a Claude Code session on the Mac
driving orrery. 2 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 161;
`LAB-REPORT-DEPLOYABLES.md` section 13; journal 0136.

---

## Abstract

The rules brain's single pillbox placements, a capped castle's two road
pillboxes, now go where D4a's planner puts a single pillbox, through a
choice weight `place_scored`, on by default. The census reads −0.01 ±
0.02 and the nine families hold: confirmed. In 53 of its 55 seeds the
change never came into play.

## I. Intent

Paul's prompt, word for word:

> do 1, D4b for single placements

## II. Decision log

| Decision | Cause |
| --- | --- |
| The castle's road pillboxes, not its towers | the towers are one design with the wall; the inside pair is decreed (`castle_inside` 2 2); the road pair is set down one at a time, forward and alone, which is the site the oracle measured worst |
| A choice weight, on | either/or is a scalar; features ship on since 20 October |
| Scored once in `think_on` | the map reaches the Commander there; threading it to `turrets` would touch four functions |
| Outside the wall, off the plan's tiles | a road pillbox must not stand on the wall, the gate or the road |
| `pinned.weights` by `write_the_pinned_brain` | the unit tests' brain names every weight; the documented way |
| A census of `place_scored = 0` against the defaults, `adopt=no` | the old placement as the trial; never a candidate whatever it reads |
| Gauntlets G34 to G36 deferred | the road pillboxes come minutes into a match |

## III. Method

treadcore 5ce3d54. Census r0361-00 on jaguaribe: `fleet-queue.py DIR
new census trial="place_scored = 0" name=place_scored_0 adopt=no`, 55
seeds from 0, 900 s, every map, 3 respawns; each seed three games, the
trial on each team in turn. Families: defaults@5ce3d54, job f0488 on
macmini, the plan's own. `cargo test -p treadcore-brain`.

## IV. Results

Census −0.01 ± 0.02, within the noise (big-lizard +0.07 ± 0.07, europe
−0.29 ± 0.29, eleven maps 0.00). All nine families hold, the same counts
as defaults@f2874f9. 185 tests pass. Castles held in 56 of 165 games; 53
of 55 seeds identical whichever team carries the trial.

## V. Discussion

The rule written before the run is met, and it measured little: a rule
that asks only "no harm" is easy to pass with a change that seldom runs.
A census that reaches the road pillboxes (the castle maps, 1800 s) is
what would show whether the planner's sites help.

## VI. What is not built

That census; G34 to G36; D1, D2, D3, D5 to D9.
