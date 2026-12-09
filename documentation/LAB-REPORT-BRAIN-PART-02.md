# The Brain, Part 2 of 12: Each Switch Inside the Noise, What Kills Half the Team, Guns Remembered for the Landfall, and a Tuner on a Planted Weight

*Paul Richeson · Lab Report — IEEE Format · 18 to 19 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Part 2 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 24 to 42, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

<!-- form:g1 -->

!html(treadcore-brain-2/form/g1.html)

<!-- /form:g1 -->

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

## Abstract: TL;DR, Question, Summary

<!-- form:front -->

!html(treadcore-brain-2/form/seal.html)

**TL;DR.** Measured with its noise as a number, no switch alone was outside two standard errors, and half the team's time was dead, 63% of the deaths in the dodge or the run for the beach. Turning the dodge off cost 2.45 a seat; remembering seen guns for the landfall gained 2.31 a seat and became the default; and SPSA, tested on that weight, climbed toward it only slowly.

**Question.** With the census's noise as a number, which of the brain's parts change the score, what kills half the team, and can a tuner find a weight's better value?

**Summary.** On 18 October the census learned to print its noise: a seed's three matches are one paired reading, and a difference inside two standard errors is noise. Eleven switches measured alone at twelve seeds, 396 matches, were all inside it, and two never acted at all, among them the team board, drawn and read by nothing. Leaning the Auto ladder by the board's posture read +1.21 on twelve seeds and −0.81 ± 0.65 on 48, so it stayed off; scoring the posture instead of laddering it changed nothing measurable (−0.23 ± 0.74). The ladder decides only 5.6% of a team's seat-seconds; 46.7% are dead. Of 819 deaths in 16 seeds, the dodge was held last at 43.2% and the run for the beach at 20.1%. With the dodge off the team lost 2.45 ± 0.67 a seat: it more than halves the hits ashore and cuts the kills afloat by a fifth. Three landfall parts that priced the guns a boat sees found nothing, since a gun is seen only once it is in range; but in 46% of landfall deaths the team had seen the killer 10 to 60 s before and lost it. Remembering those guns for 30 s, with the run's exposure and the stand-off, gained 2.31 ± 0.58 a seat and halved the landfall deaths, 165 to 82; Paul made all three the default. With every team on them, the deaths moved ashore rather than fell. Last, SPSA on the paired census, with landfall_memory planted at 5 s, walked noise at C 0.4 and at C 1.0 climbed to 11.8 s in eight steps of 12 seeds: the right way, slowly.

!html(treadcore-brain-2/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** The book's later sections settled much of what this part left open. The dodge's numbers went to SPSA at once: the pooled 96 seeds read +0.88 ± 0.51, short of two errors, and the defaults stayed (Section 43, part 3); dodge_horizon became 2 on 26 October, found by the run and accepted by Paul (Section 97, part 7). Measured on every map, the dodge is worth +5.94 ± 0.38 a seat, least on the island-chain maps, where "the dodge afloat buys little" (Section 71, part 4); dodge_afloat was never built. Backlog 29 was answered with unlimited respawns: "attrition is not confirmed," and the escort now acts and does not pay (Section 44, part 3). On 20 October a new rule made a part land on instead of waiting for a census (Section 54), and the eleven parts left off, the posture, the board, the escort and the island site among them, went on (Section 55, both part 3). The board was given a memory for its front only, front_memory, 30 s "as landfall_memory" (Section 58, part 3). On 24 October, on the fixed board, the board and the posture each read past two errors in their favor, the island site was fixed, and team_rotate went off by default (Section 76, part 4). The landfall's three were measured again and stand: landfall_wait 5 read −0.09 ± 0.46 (Section 63, part 4). SPSA stayed one tool among others: on 26 October a fit replaced its search in the run (Section 92, part 6), and on 28 October it came back as one kind of fleet job (Section 114, part 9).

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** Robot tanks play a game of islands and boats, and each tank has a brain that chooses what to do. We wanted to know which parts of that brain really help. So the same games were played many times, once with a part and once without, and we counted which side did better. Most parts made no clear difference. Then we asked what makes the tanks lose. Half the time a tank was out of the game, waiting, and most were knocked out while dodging a shell or sailing a boat to a beach. Dodging turned out to save tanks. The boats were sunk by guns the team had seen a little earlier and then forgot. So we taught the tanks to remember those guns, and their team did much better. Last, we tried a helper that turns a knob by itself: it turned the right way, but slowly. (Figs. P1 and P2.)

!html(treadcore-brain-2/form/pass1.html)

**For everyone.** treadcore's census plays whole matches on naval.map, 900 seconds with three respawns, and plays each seed three times so that every team takes the trial seat once. The trial team's score less the others', a seat, is one paired reading a seed; its standard error over the seeds is the noise, and only a difference past two errors counts. Every switch alone was inside it. Counting what each tank was doing showed half the time dead and two killers: the dodge and the run for the beach. Turning the dodge off cost 2.45 a seat, so it stays. Pricing the guns a boat sees did nothing; remembering guns the team saw and lost gained 2.31 a seat, and Paul made it the default. SPSA, a tuner that nudges a weight by one paired census at a time, was tested on that weight and climbed slowly. (Figs. P3 and P4.)

!html(treadcore-brain-2/form/pass2.html)

**For the engineer.** Seed i gives one paired reading, dᵢ, the trial team's mean score a seat less the baseline teams'. Over n seeds the estimate is D = (Σ dᵢ) ÷ n, with standard error se = σ / √n, σ the spread of the dᵢ; a part counts only when D is over 2 se from zero. To see an effect m takes n = (2 × σ ÷ m)² seeds: for the duck σ = 3.6, so half a point needs about 200. The posture's lean scores a rung r as (1 − w) × order(r) + w × lean(r), so a leaned rung passes fewer than 5w ÷ (1 − w) rungs above it. SPSA, at step k, plays θ × e^(c δ) against θ × e^(−c δ), θ the weight, δ a random sign, c = C ÷ k^0.101, then moves the log of θ by a × D ÷ (2 c δ), with a = A ÷ (k + 1)^0.602. (Figs. P5 and P6.)

!html(treadcore-brain-2/form/pass3.html)

<!-- /form:passes -->

## 24. Each switch alone, twelve seeds; the posture read, 18 October

<!-- form:map1 -->

!html(treadcore-brain-2/form/map1.html)

<!-- /form:map1 -->

Backlog 18 and the roadmap's "next": every capability that is off,
measured alone over the fair census at twelve seeds. Until now a part
was judged "inside the noise" by eye, from two or three seeds, with no
number for the noise.

<!-- form:s1 -->

!html(treadcore-brain-2/form/s1.html)

<!-- /form:s1 -->

**The noise as a number.** The census now prints the difference a
seat seed by seed, and its standard error over the seeds
(`ledger::mean_se`, `the_standard_error_of_a_sample`). A seed's three
matches share its starts, so a seed is one paired reading; within two
standard errors of zero is "inside the noise". A null run reads 0 with
an error of 0 on every seed, as it must. `make switches`
(`scripts/switches.sh`) runs the census once for each switch and prints
the table below; a switch that needs the board is tried with the board
on for every team.

<!-- form:g2 -->

!html(treadcore-brain-2/form/g2.html)

<!-- /form:g2 -->

**The measurement** (naval.map, respawns 3, 900 s, 12 seeds, every team
in the trial seat: 36 matches a switch, 396 in all; run three at a
time, so the microseconds read high):

<!-- form:g3 -->

!html(treadcore-brain-2/form/g3.html)

<!-- /form:g3 -->

| Switch | With | Trial | Baseline | Difference a seat | Error | Acted (trial team, seat-seconds) |
| --- | --- | --- | --- | --- | --- | --- |
| `smooth` | | 7.98 | 9.96 | -1.98 | 1.25 | always (it smooths every move) |
| `team_rotate` | board | 8.25 | 9.09 | -0.83 | 0.87 | relieving 879 |
| `forget` | | 8.54 | 8.90 | -0.36 | 0.23 | (retries are not counted) |
| `column` | | 8.98 | 9.05 | -0.06 | 0.41 | on bridges |
| `board` | | 8.75 | 8.75 | 0.00 | 0.00 | never: the same matches as the baseline |
| `island_site` | | 8.75 | 8.75 | 0.00 | 0.00 | never |
| `escort` | | 8.76 | 8.75 | +0.01 | 0.01 | far fetches, one seed |
| `priced_crossing` | | 9.20 | 9.09 | +0.11 | 0.56 | cheaper by boat 0; road posts 92 against 30 |
| `cycle` | | 9.08 | 8.77 | +0.31 | 0.43 | base cycle 243 |
| `duck` | | 8.93 | 8.54 | +0.39 | 1.04 | ducking 911 |
| `bridge_jobs` | board | 9.11 | 8.67 | +0.44 | 0.91 | for the team 4,438 |

None is outside two standard errors. `smooth` comes nearest (1.6 errors
below), where LR 15 put it with six matches (-1.92). *[Correction, 8 December 2026: LR N is the book's Section N. LR 5, 9, 15 and 16, step 12e and finding L1, which this part cites, are in part 1 (sections 1 to 23, 17 to 18 October); every other section it cites is in this part.]* `duck` and
`bridge_jobs`, slightly behind at two seeds, are slightly ahead at
twelve: the sign of a difference under one error is the dice's.

<!-- form:g4 -->

!html(treadcore-brain-2/form/g4.html)

<!-- /form:g4 -->

What twelve seeds can and cannot tell. A seed's difference spreads by
0.8 to 4.3 a seat (`smooth` 4.3, `duck` 3.6, `team_rotate` 3.0, `forget`
0.8). To put a real half point a seat outside two errors takes (2 x
spread / 0.5)^2 seeds: 10 for `forget`, 140 for `team_rotate`, 200 for
`duck`; a whole point, a quarter of that. The 396 matches took 22
minutes three at a time, about 1,000 an hour, so 200 seeds (600
matches) is a 35-minute run: every switch at a half point is one
night's census. The tuner's two seeds (`make tune`) can only move
weights whose effect is several points.

<!-- form:g5 -->

!html(treadcore-brain-2/form/g5.html)

<!-- /form:g5 -->

<!-- form:b1 -->

!html(treadcore-brain-2/form/b1.html)

<!-- /form:b1 -->

**Three switches never acted,** and the census could not have found
that by score alone, only by the identical matches:
- `island_site` chooses among the side's depots only when a tank has
  no base yet. In a fleet every tank's base is its leader's depot,
  found first, so the island rule is never asked. It needs to stand
  where a naval start actually chooses: which neutral depot the leader
  takes first.
- `escort` acts on a far fetch, and a 900 s naval match has about one
  (LR 16 said so). *[Correction, 8 December 2026: The table above says the escort did act, on far fetches in one seed, and its difference, +0.01 with an error of 0.01, is not the identical matches that board's and island_site's 0.00 with 0.00 are: two switches never acted, and the escort acted in one seed of twelve.]*
- `board` alone changes no decision. It draws influence, the front, the
  defense points and a posture, and only `team_rotate` and
  `bridge_jobs` read any of it; its own act, adopting a job a crew
  missed, happened in none of 36 matches. The team's picture was drawn
  and nobody looked at it.

<!-- form:g6 -->

!html(treadcore-brain-2/form/g6.html)

<!-- /form:g6 -->

The last is the brain's structure, not a tuning: goal 4's team board
was to be the one picture the team decides on (LR 5, LR 9). The step
that follows makes the posture read.

<!-- form:g7 -->

!html(treadcore-brain-2/form/g7.html)

<!-- /form:g7 -->

<!-- form:b2 -->

!html(treadcore-brain-2/form/b2.html)

<!-- /form:b2 -->

**The posture read** (`posture`, off; needs `board`). The board's
posture is what the team should mostly be doing; the Auto ladder is
what a tank does, six rungs taken first-match, each a yes or no (L1).
The ladder now reads the posture by a blend, as every either/or is a
scalar (`Rung::pick`):

<!-- form:s2 -->

!html(treadcore-brain-2/form/s2.html)

<!-- /form:s2 -->

```
score(rung) = (1 - w) order(rung) + w lean(rung, posture)
order: 1 for DefendBase down to 0 for Guard, in steps of 0.2
lean:  1 for a rung the posture leans toward, else 0
```

The rung taken is the best of those switched on that hold. `w` is
`w_posture`; at 0 the pick is the first that holds, as the ladder
always was, and a leaned rung climbs past fewer than 5 w / (1 - w)
rungs above it, so from 0.5 the posture decides among the rungs that
hold. DefendBase, holding, is never passed. The leanings
(`Rung::leaned`): Defend to Guard; Fortify to Fortify and Turrets;
Connect to Turrets and Expand; Expand to Expand and Hunt; Economy, short
of material, to Expand (depots).

<!-- form:g8 -->

!html(treadcore-brain-2/form/g8.html)

<!-- /form:g8 -->

**What the first match found.** On the first census match the trial
team scored 3.64 against 11.02. The meter (new: the postures read and
the picks they changed) said why: the posture was Defend in 94% of the
picks, and the lean sent the tanks home to Guard. The posture had never
been read, so it had never been checked. Two faults:
- Defend's test was the sector threat at the base over 0.5. Each
  hostile tank adds 1 / (1 + d / 8) to every sector of the map, so
  eight tanks 80 tiles off add 0.73 between them. The base was always
  under threat.
- Defend was also taken when the members' readiness spread past 0.6:
  any team with one tank low on shells.

<!-- form:g9 -->

!html(treadcore-brain-2/form/g9.html)

<!-- /form:g9 -->

The fix: Defend is hostile worth within the base's alarm (`BASE_ALARM`,
16 tiles), a full tank 1, over 0.5; the spread is left to rotation
(`team_rotate`), which is where it belongs.
`the_team_defends_a_threat_at_the_base_not_far_off` puts eight hostile
tanks 80 tiles off and then one at the gate. On the old rule it fails;
on the new it passes. After the fix, over 48 seeds, the posture read
Fortify 47%, Connect 19%, Expand 18%, Economy 16% and Defend 0.4%.

<!-- form:g10 -->

!html(treadcore-brain-2/form/g10.html)

<!-- /form:g10 -->

<!-- form:b3 -->

!html(treadcore-brain-2/form/b3.html)

<!-- /form:b3 -->

**The measurement** (as above, with `board` on for every team):

<!-- form:g11 -->

!html(treadcore-brain-2/form/g11.html)

<!-- /form:g11 -->

| `w_posture` | Seeds | Picks changed | Difference a seat | Error |
| --- | --- | --- | --- | --- |
| 0.25 | 1 | 0 | +0.08 | (one seed) |
| 0.35 | 12 | 5,122 | +0.39 | 0.36 |
| 0.5 (= 1) | 12 | 50,677 | +1.21 | 1.31 |
| 0.5 | 48 | 164,606 | -0.81 | 0.65 |

At 0.25 a lean climbs one rung, and the posture's leanings sit two
below the rung that holds, so nothing changed. At 0.5 and at 1 the
matches are identical, as the formula says they must be. The first
twelve seeds read +1.21, which is promising. Thirty-six more seeds, run
three ranges at a time (`CENSUS_SEED0`), read -1.30, -2.16 and -1.01;
over all 48 the difference is -0.81 with an error of 0.65, 21 seeds
ahead and 27 behind. The twelve were the dice. `posture` stays off,
and `w_posture`'s default is 0.5, the value measured.

<!-- form:g12 -->

!html(treadcore-brain-2/form/g12.html)

<!-- /form:g12 -->

What the step shows about the method. A part that is never read is
never tested; the first match it is read in finds what was wrong. A
reading of +1.2 on twelve seeds with an error of 1.3 is no reading. A
part is promising only outside two errors, and confirmed only on seeds
it was not chosen on.

<!-- form:g13 -->

!html(treadcore-brain-2/form/g13.html)

<!-- /form:g13 -->

Proof:
- `the_posture_leans_the_ladder`: at weight 0 or with no posture, the
  pick is the first rung that holds for all 4,096 combinations of rungs
  on and holding; DefendBase is never passed; 0.25 climbs one rung and
  0.5 every rung; a switched-off rung is never picked.
- `the_team_defends_a_threat_at_the_base_not_far_off`, failing on the
  old rule.
- `the_standard_error_of_a_sample`.
- `make test`: brain 67 passed and 8 ignored; client 31; net 14; proto 3;
  sim 50. No warnings.

<!-- form:g14 -->

!html(treadcore-brain-2/form/g14.html)

<!-- /form:g14 -->

## 25. The posture as scores, 18 October

<!-- form:map2 -->

!html(treadcore-brain-2/form/map2.html)

<!-- /form:map2 -->

Backlog 21, from LR 24 and CI-001 finding A3: the board's posture was
itself a first-match ladder on thresholds, where LR 9 designed five
scores ("when it scores high"). By Paul's rule, every either/or is a
scalar.

<!-- form:g15 -->

!html(treadcore-brain-2/form/g15.html)

<!-- /form:g15 -->

**The change** (`board.rs`, `fortify.rs`, `weights.rs`). Each posture
has a score from 0 to 1, from what the board and the rebuilding member
know (`Home`: the plan starved, `Plan::castle_left`,
`Plan::slots_left`; each member now posts its squad's material):

<!-- form:s3 -->

!html(treadcore-brain-2/form/s3.html)

<!-- /form:s3 -->

| Posture | Score | LR 9's "when it scores high" |
| --- | --- | --- |
| Defend | hostile worth within the base's alarm, half a tank full | threat in our territory |
| Economy | 1 if the plan is starved, else the share of the team's material spent | low material, a starved plan |
| Fortify | the share of the castle not yet built | an unfinished fort |
| Connect | the share of pillbox slots and road posts still empty | road gaps between forts or to pillboxes |
| Expand | the team's odds against the hostiles it sees: 0 at even, 1 at `press_odds`; none seen is no front, even | front odds at least `press_odds` |

Each score has its weight (`w_pos_defend`, `w_pos_economy`,
`w_pos_fortify`, `w_pos_connect`, `w_pos_expand`, all 1). The ladder of
12e is kept, and the posture is the blend:

<!-- form:g16 -->

!html(treadcore-brain-2/form/g16.html)

<!-- /form:g16 -->

```
value(p) = (1 - k) [p is the ladder's pick] + k w_p score_p
```

The highest value wins; ties go in the ladder's order (Defend, Economy,
Expand, Connect, Fortify); if nothing scores, Fortify, as the ladder
had it. `k` is `posture_scored`, 1 by default: at 0 the posture is the
ladder's, exactly. The board keeps both picks and the scores, for the
screen and the tests. The weights now number 83.

<!-- form:g17 -->

!html(treadcore-brain-2/form/g17.html)

<!-- /form:g17 -->

<!-- form:b4 -->

!html(treadcore-brain-2/form/b4.html)

<!-- /form:b4 -->

Proof: `each_posture_scores_its_own_case` builds the five cases. *[Correction, 8 December 2026: Six cases follow, not five: Economy is reached two ways, by the squads spent and by a starved plan, so the five postures take six cases, as the test itself has them.]* A
castle just planned at even odds is Fortify; the castle up with half
its slots empty is Connect; the squads spent is Economy; a starved plan
is Economy; eight of ours against two of theirs in sight is Expand; a
hostile at the gate is Defend over a planned castle. At
`posture_scored` 0 the pick is the ladder's in every case. The ladder
alone would have said Fortify in three of the cases, since it has no
term for empty slots, spent material or odds.

<!-- form:g18 -->

!html(treadcore-brain-2/form/g18.html)

<!-- /form:g18 -->

**The measurement** (the fair census as in LR 24, `posture` at
`w_posture` 0.5, `board` on for every team, 48 seeds in three ranges of
16, the same seeds as LR 24's):

<!-- form:s4 -->

!html(treadcore-brain-2/form/s4.html)

<!-- /form:s4 -->

| Posture | d a seat | Error | Postures read (econ / fort / conn / exp / def) | Picks changed |
| --- | --- | --- | --- | --- |
| the ladder's (LR 24) | -0.81 | 0.65 | 16% / 47% / 19% / 18% / 0.4% | 164,606 |
| scored (`posture_scored` 1) | -1.04 | 0.58 | 37% / 43% / 6% / 15% / 0.5% | 131,278 |
| scored less the ladder's, seed by seed | -0.23 | 0.74 | | |
| the two averaged, seed by seed | -0.93 | 0.49 | | |

The ranges read +0.40, -1.46 and -2.07. The last 16 seeds alone were
outside two errors, and the 48 are not. That is one more case of a
range reading its own luck.

<!-- form:g19 -->

!html(treadcore-brain-2/form/g19.html)

<!-- /form:g19 -->

**What it shows.** How the posture is worked out makes no measurable
difference: scored and ladder's are -0.23 ± 0.74 apart. What both have
in common is that they override the ladder's own order, and together
they read about a point a seat behind (-0.93 ± 0.49, 1.9 errors). The
lean is the suspect, not the posture. The likely mechanism is in the
leanings. Economy is now read 37% of the time, from material spent on
building, and it leans to Expand, so tanks leave Fortify and Turrets
for depots. That is a hypothesis; the census does not yet count which
rungs gained. Backlog 27 adds that count, and the leanings themselves
are weights for the tuner once it can see a point (backlog 23).

<!-- form:g20 -->

!html(treadcore-brain-2/form/g20.html)

<!-- /form:g20 -->

`posture` stays off. The scored posture is the board's default, since
it is LR 9's design and measures no worse; the ladder is
`posture_scored = 0`.

<!-- form:g21 -->

!html(treadcore-brain-2/form/g21.html)

<!-- /form:g21 -->

- `make test`: brain 68 passed and 8 ignored; client 31; net 14; proto 3;
  sim 50. No warnings.

## 26. Which rungs the lean moves, and where the time goes, 18 October

<!-- form:map3 -->

!html(treadcore-brain-2/form/map3.html)

<!-- /form:map3 -->

Backlog 27, from LR 25: leaning the Auto ladder by the team's posture
reads about a point a seat behind in both forms of the posture. The
hypothesis: Economy, read 37% of the time from material spent, leans
tanks off Fortify and Turrets.

<!-- form:g22 -->

!html(treadcore-brain-2/form/g22.html)

<!-- /form:g22 -->

**The instruments** (no change to play):
- `Brain::rung`: the Auto rung a think took, or None if the think did
  not reach the ladder (a reflex, a fleet slot, a job, another goal).
  The Commander keeps `rung_now`, cleared at each think.
- The census counts the trial team's seat-seconds on each rung.
- The meter counts each pick the posture changed, by the rung that held
  first and the rung taken (`Meter::moved`, 6 x 6).
- `CENSUS_ACTS=1`: the trial team's every seat-second by status code
  (`Act::code`), dead seats apart, ladder thinks marked.

<!-- form:s5 -->

!html(treadcore-brain-2/form/s5.html)

<!-- /form:s5 -->

**Which rungs** (48 seeds, the same as LR 24 and 25; trial team
seat-seconds; "no lean" is the null run, `board` on for all):

<!-- form:g23 -->

!html(treadcore-brain-2/form/g23.html)

<!-- /form:g23 -->

| Rung | No lean | Lean | Lean, Economy off (`w_pos_economy` 0) |
| --- | --- | --- | --- |
| DefendBase | 609 | 381 | 422 |
| Fortify | 14,262 | 9,967 | 10,609 |
| Turrets | 8,427 | 1,026 | 3,961 |
| Hunt | 14 | 245 | 151 |
| Expand | 9,197 | 11,034 | 8,928 |
| Guard | 0 | 31 | 34 |
| Picks changed | 0 | 131,278 | 44,975 |
| d a seat | 0 | -1.04 +/- 0.58 | -0.92 +/- 0.54 |

With the lean, 84% of the changed picks were Fortify to Expand and 12%
Turrets to Expand. The castle stands later, so the Turrets rung, which
fills it with pillboxes, nearly vanishes (-88%). Economy caused two
thirds of the changed picks: building spends material, spent material
reads as Economy, and Economy leans away from building, a feedback.
With Economy off, Turrets recovers about half. **The score does not
move**: Economy off against Economy on, seed by seed, is +0.13 +/-
0.47. The hypothesis is not confirmed. The lean does move tanks off the
castle, but the census cannot see that cost, if it is one.

<!-- form:g24 -->

!html(treadcore-brain-2/form/g24.html)

<!-- /form:g24 -->

<!-- form:b5 -->

!html(treadcore-brain-2/form/b5.html)

<!-- /form:b5 -->

**Where the time goes** (`CENSUS_ACTS`, 16 seeds, null run, the trial
team's 205,537 seat-seconds, the 40 commonest codes):

<!-- form:s6 -->

!html(treadcore-brain-2/form/s6.html)

<!-- /form:s6 -->

| Share | What |
| --- | --- |
| 46.7% | dead (waiting to respawn, or out of respawns) |
| 18.9% | the island hop: sailing 5.5%, bridging 4.4%, by sea 2.1%, idle 1.5%, to the boat 1.5%, holding the launch 1.2%, and the rest |
| 7.3% | rotation (push and defense points) |
| 5.6% | the Auto ladder: fortify 2.1%, turrets 1.2%, take a depot 0.9%, no way to the post 0.7%, gather 0.6% |
| 4.5% | dodging |
| 4.2% | the fleet: wing 2.7%, wing at sea 1.5% |
| 3.9% | rallies and kiting toward a ping |
| 2.4% | taking depots and pillboxes outside the ladder |
| 1.7% | crew jobs |
| 0.7% to 1.9% each | gather 1.9%, revive 1.0%, resupply 0.9%, escort 0.7% |

Three things follow:
1. **The ladder is a small lever.** It decides 5.6% of a team's
   seat-seconds, about 11% of its living time. A change to the
   ladder's pick can only move that share. The posture's lean changed
   most ladder picks and moved the score by a point at most.
2. **Half the time is dead.** A seat dies 3.4 times a match on average
   with 3 respawns; a respawn waits 20 s, so most of the dead time is
   seats out of respawns. The census, as set, measures attrition. A
   part that pays late (the castle's turrets, the escort, bridge jobs,
   the cycle) is cut off before it can.
3. **The island hop is the largest living share** (about 36% of living
   time), on naval.map. Speeding a crossing is worth more than any
   rung.

<!-- form:g25 -->

!html(treadcore-brain-2/form/g25.html)

<!-- /form:g25 -->

What this changes. Backlog 28: survival, since what kills half the
team is the largest lever there is. The quad census's "what a seat was
doing when it went down" can now be read by code. Backlog 29: a census
with unlimited respawns, or longer matches (goal 5), so the late parts
are measured at all. The leanings (a 5 x 6 table of 0s and 1s) stay as
they are until the census can see a point.

<!-- form:g26 -->

!html(treadcore-brain-2/form/g26.html)

<!-- /form:g26 -->

Proof: no behavior changed. The lean run of LR 25 run again gives the
same per-seed differences to the hundredth, and the null run reads 0 on
every seed. `make test`: brain 68 passed and 8 ignored; client 31; net 14; proto 3; sim 50. No
warnings.

<!-- form:g27 -->

!html(treadcore-brain-2/form/g27.html)

<!-- /form:g27 -->

## 27. What kills half the team, 19 October

<!-- form:map4 -->

!html(treadcore-brain-2/form/map4.html)

<!-- /form:map4 -->

Backlog 28, from LR 26: 46.7% of the trial team's seat-seconds are
dead. The hypothesis: what a seat was doing when it went down, read by
code, names the two or three situations that kill most.

<!-- form:g28 -->

!html(treadcore-brain-2/form/g28.html)

<!-- /form:g28 -->

**The instruments** (no change to play):
- `CENSUS_ACTS` now also keeps each trial seat's last five codes, one a
  second, and at each `TankDestroyed` counts the code held last, every
  code held in the 5 s before (once a death), and what took the tank
  (`killed_by`: the weapon whose hit names it on that tick, whether it
  sank, and whether the shooter was the lone RuleBot or no one).
- The meter counts the Commander's shell dodges, ashore and afloat
  (`Dodge::metered`), and those hit, those hit by the dodged shell
  itself (on its landing tick), and those killed, between the dodge's
  start and its shell's landing (`Dodge::watch`, `meter::dodge`,
  `meter::dodge_hit`). A dead seat still reads its dodge
  (`Brain::dead`, called each tick in place of a think).
- `Act::Landfall`: afloat with no hop under way, the doctrine's run for
  the beach (`RuleBot::landfall_order`). It read `hop.idle` before.
- The dodge's four constants are weights (`dodge_horizon` 4 s,
  `dodge_margin` 0.8, `dodge_clear` 2.5 tiles) and one new one,
  `dodge_hold` (0): the share of the shell's flight a tank stays at its
  dodge point once there. At 0 it goes back to its errand on arrival,
  as before; at 1 it stays out until the shell lands. The default
  numbers pick the same point as the constants
  (`a_dodge_holds_out_of_the_splash_by_its_weight`). *[Correction, 8 December 2026: The dodge had three constants, not four: dodge_horizon, dodge_margin and dodge_clear became weights, and dodge_hold is the one new. weights.rs at this section's commit holds 87 weights, Section 25's 83 plus these four.]*

<!-- form:s7 -->

!html(treadcore-brain-2/form/s7.html)

<!-- /form:s7 -->

**The reading** (16 seeds, null run, naval.map, 900 s, respawns 3; the
trial team's 819 deaths, 17.1 a match):

<!-- form:g29 -->

!html(treadcore-brain-2/form/g29.html)

<!-- /form:g29 -->

| Code held last | Deaths | Share of deaths | Share of time | Held in the 5 s before |
| --- | --- | --- | --- | --- |
| dodge | 354 | 43.2% | 4.5% | 67.3% |
| landfall | 165 | 20.1% | 3.2% | 30.2% |
| hop.sailing | 65 | 7.9% | 4.7% | 15.4% |
| resupply | 32 | 3.9% | 0.9% | 6.3% |
| hop.holding_launch | 28 | 3.4% | 1.1% | 8.1% |
| hop.bridging | 24 | 2.9% | 4.3% | 4.3% |
| hop.by_sea | 22 | 2.7% | 2.0% | 4.9% |
| everything else living | 129 | 15.8% | 32.9% | |

What took them (the twelve commonest causes, 791 of the 819): direct
fire 253, indirect 275, strikes 246, pillboxes 17; 399 of the 791 sank
in a boat. The commonest pairs: direct fire on a boat at landfall 132
(16.1%), indirect fire on a boat in a dodge 91, indirect fire ashore in
a dodge 87, a strike in a dodge 78.

<!-- form:g30 -->

!html(treadcore-brain-2/form/g30.html)

<!-- /form:g30 -->

<!-- form:b6 -->

!html(treadcore-brain-2/form/b6.html)

<!-- /form:b6 -->

The dodge's own meter (the same run):

<!-- form:s8 -->

!html(treadcore-brain-2/form/s8.html)

<!-- /form:s8 -->

| | Dodges | Hit before the shell landed | By the dodged shell | Killed |
| --- | --- | --- | --- | --- |
| Ashore | 7,911 | 2,691 (34.0%) | 1,314 (16.6%) | 582 (7.4%) |
| Afloat | 3,408 | 621 (18.2%) | 258 (7.6%) | 567 (16.6%) |

Three things follow:
1. **Two situations make 63% of the deaths**: the dodge and the run
   for the beach, in 7.7% of the time. A seat dies once every 26 s it
   is dodging and once every 40 s on landfall, against once every 135
   s of living time overall. The hypothesis is confirmed in its form:
   two situations, not ten.
2. **A dodge is a symptom before it is a cause.** A tank dodges because
   a shell is on it; under fire is where tanks die. That a dodge
   precedes most deaths does not say the dodge kills. Ashore, a sixth
   of dodges are still hit by the shell they dodged, and a third by
   something. Afloat, a hit is a kill 91% of the time: a boat sinks.
   The test is causal: the dodge off (`-dodge`) and `dodge_hold` 1,
   each at 48 seeds against the null run (next step).
3. **Landfall is the second killer, and it is not a dodge.** 132 deaths
   are a boat sunk by direct fire while running for a beach, though
   `landfall_order` prices each beach by the threats near it. A boat
   in range of a tank's gun is under fire it cannot answer.

<!-- form:g31 -->

!html(treadcore-brain-2/form/g31.html)

<!-- /form:g31 -->

What this changes. Backlog 28's look is done; its part is the dodge,
measured causally first, then the landfall (backlog 30). The ladder,
rotation and the fleet are a small share of deaths.

<!-- form:g32 -->

!html(treadcore-brain-2/form/g32.html)

<!-- /form:g32 -->

Proof: no behavior changed. The null run reads 0 on every seed (trial
8.38, baseline 8.38). `make test`: brain 69 passed and 8 ignored;
client 31; net 14; proto 3; sim 50. No warnings.

<!-- form:g33 -->

!html(treadcore-brain-2/form/g33.html)

<!-- /form:g33 -->

## 28. Holding out of the splash, 19 October

<!-- form:map5 -->

!html(treadcore-brain-2/form/map5.html)

<!-- /form:map5 -->

Backlog 28, the first causal reading after LR 27. A sixth of ashore
dodges are caught by the shell they dodged. One reading: the tank
reaches its dodge point early, drops the dodge (`Dodge::holding` holds
only while it drives) and goes back to its errand under the shell. If
so, `dodge_hold` 1, which keeps the tank at its point until the shell
lands, should cut the hits by the dodged shell and save tanks.

<!-- form:s9 -->

!html(treadcore-brain-2/form/s9.html)

<!-- /form:s9 -->

**The run**: the defaults dumped (`CENSUS_DUMP`) with `dodge_hold = 1`,
as the trial team's weights; 48 seeds in three ranges of 16
(`CENSUS_SEED0` 0, 16, 32), naval.map, 900 s, respawns 3, the fair
census, the ledger off. Against the null run (the defaults for all).

<!-- form:g34 -->

!html(treadcore-brain-2/form/g34.html)

<!-- /form:g34 -->

| | d a seat | Ashore: hit, by the shell, killed | Afloat: hit, by the shell, killed |
| --- | --- | --- | --- |
| Null (LR 27, 16 seeds) | 0 | 34.0%, 16.6%, 7.4% of 7,911 | 18.2%, 7.6%, 16.6% of 3,408 |
| `dodge_hold` 1 (48 seeds) | **-1.18 +/- 0.55** | 34.2%, 16.7%, 7.3% of 23,099 | 15.5%, 6.0%, 13.9% of 10,002 |

The meter counts every Commander's dodges, the two baseline teams' as
well as the trial team's, so its rates move a third as far as the trial
team's own.

<!-- form:s10 -->

!html(treadcore-brain-2/form/s10.html)

<!-- /form:s10 -->

**Not confirmed, and worse.** Holding at the dodge point does not cut
the hits by the dodged shell ashore (16.7% against 16.6%). The tank
that is caught is caught before it gets there, not after. The trial
team loses 1.18 a seat, just outside two errors (1.10): a tank that
stands out the whole flight leaves its errand for nothing. Afloat the
rates fall a little, but that difference is diluted by the baseline
teams and the score says the trade is a loss. `dodge_hold` stays 0.

<!-- form:g35 -->

!html(treadcore-brain-2/form/g35.html)

<!-- /form:g35 -->

<!-- form:b7 -->

!html(treadcore-brain-2/form/b7.html)

<!-- /form:b7 -->

What it says about the dodge: the hits come in the drive, so the
levers are when it starts (`dodge_horizon`) and where it goes
(`dodge_clear`), and whether to dodge at all, which the switch off
(`-dodge`, running) answers next.

<!-- form:g36 -->

!html(treadcore-brain-2/form/g36.html)

<!-- /form:g36 -->

Proof: no code changed. The weights file differs from the defaults in
the one line.

## 29. The dodge off, 19 October

<!-- form:map6 -->

!html(treadcore-brain-2/form/map6.html)

<!-- /form:map6 -->

Backlog 28, the second causal reading. LR 27 found the dodge last held
at 43% of deaths; LR 28 that holding it longer costs. Does the dodge
save tanks at all, or does it walk them into fire?

<!-- form:s11 -->

!html(treadcore-brain-2/form/s11.html)

<!-- /form:s11 -->

**The run**: `CENSUS_CAPS=-dodge` for the trial team, the default for
the others; 48 seeds as in LR 28.

<!-- form:g37 -->

!html(treadcore-brain-2/form/g37.html)

<!-- /form:g37 -->

**The dodge pays: -2.45 +/- 0.67 a seat** with it off, outside the
noise at 3.7 errors (by range: -4.11 +/- 1.10, -1.39 +/- 1.14, -1.84
+/- 1.19). It is the largest single part measured since the capped
castle, and it was on all along. The 43% of deaths it precedes are
where the fire is, as LR 27 suspected; without it there would be more.

<!-- form:s12 -->

!html(treadcore-brain-2/form/s12.html)

<!-- /form:s12 -->

<!-- form:b8 -->

!html(treadcore-brain-2/form/b8.html)

<!-- /form:b8 -->

**Ashore and afloat apart.** With the dodge off, `order_with` still runs
and still meters (`commander.rs`, the order is dropped by `dodges`
after it), so the meter counts the shells the trial team would have
dodged and did not, mixed with the baseline teams' dodges. Taking each
team to draw a third of the shells, the undodged rate is three times
the run's rate less twice the null's:

<!-- form:g38 -->

!html(treadcore-brain-2/form/g38.html)

<!-- /form:g38 -->

| | Null (dodged) | `-dodge` run (mixed) | Undodged, estimated |
| --- | --- | --- | --- |
| Ashore, hit by the shell | 16.6% | 21.1% of 20,783 | about 30% |
| Ashore, killed | 7.4% | 8.6% | about 11% |
| Afloat, hit by the shell | 7.6% | 7.8% of 9,109 | about 8% |
| Afloat, killed | 16.6% | 15.9% | about 14.5% |

The estimate leans on equal shares and should be read as a direction.
(LR 30 measured it by team: the shares were not equal, and afloat the
dodge cuts the kills by a fifth. The afloat reading below is
withdrawn.) Ashore, the dodge nearly halves the dodged shell's hits.
**Afloat it does nothing**: a boat is slow to turn, its dodge point is often water
it cannot reach in time, and it is hit at the same rate dodging or not.
What it gives up afloat is its crossing.

<!-- form:g39 -->

!html(treadcore-brain-2/form/g39.html)

<!-- /form:g39 -->

What this changes. The dodge stays on. The next dodge part is the
either/or this table names: dodge afloat or keep sailing. A weight,
`dodge_afloat` (1, today's), the share of a boat's dodges taken
(backlog 31). The meter should count a would-be dodge apart from a
taken one, per team, so the next reading needs no estimate.

<!-- form:g40 -->

!html(treadcore-brain-2/form/g40.html)

<!-- /form:g40 -->

Proof: no code changed.

## 30. The meter by team, and LR 29 corrected, 19 October

<!-- form:map7 -->

!html(treadcore-brain-2/form/map7.html)

<!-- /form:map7 -->

Backlog 31's first part. LR 29 estimated the undodged rates from a
meter that mixed the teams, on the assumption that each team draws a
third of the shells. The meter now counts by the seat's group and
whether the dodge was taken.

<!-- form:g41 -->

!html(treadcore-brain-2/form/g41.html)

<!-- /form:g41 -->

**The instrument** (no change to play):
- `meter::trial(mask)`: the census marks the trial team's seats; the
  meter keeps them apart from the rest. `meter::seat(p)`, called by
  `run_bots` for each seat, names the seat the counts after it belong
  to.
- `Dodge::dropped`: set by the Commander from `dodges` before each
  `order_with`. A dodge the brain drops (the dodge off) counts as
  would-be.
- `Meter::dodges` is `[group][taken or dropped][ashore or afloat]` of
  `Dodges { begun, hit, shell, killed }`; `Meter::add_dodges` sums it
  for the census total. Proof:
  `a_dodge_counts_by_its_seat_and_whether_taken`.

<!-- form:s13 -->

!html(treadcore-brain-2/form/s13.html)

<!-- /form:s13 -->

**The reading**: `-dodge`, seeds 0 to 15 (LR 29's first range). The 16
per-seed differences are LR 29's to the hundredth, so play did not
change. In the same matches, the trial team's would-be dodges against
the other two teams' taken ones:

<!-- form:s14 -->

!html(treadcore-brain-2/form/s14.html)

<!-- /form:s14 -->

| | Taken (the rest) | Dropped (the trial team) |
| --- | --- | --- |
| Ashore, begun | 4,982 | 1,899 |
| Ashore, hit by the shell | 15.5% | 34.0% |
| Ashore, killed | 6.6% | 15.0% |
| Afloat, begun | 2,148 | 1,029 |
| Afloat, hit by the shell | 6.9% | 10.1% |
| Afloat, killed | 14.7% | 18.2% |

Ashore, the dodge more than halves the dodged shell's hits and the
kills, as LR 29 estimated. **Afloat it is not nothing**: it cuts the
shell's hits by a third and the kills by a fifth. LR 29's estimate was
wrong because its assumption was: the trial team without the dodge
drew fewer dodgeable shells (1,899 ashore against about 2,500 for each
other team), being dead more often. Taking the shares as equal hid the
effect afloat.

<!-- form:g42 -->

!html(treadcore-brain-2/form/g42.html)

<!-- /form:g42 -->

<!-- form:b9 -->

!html(treadcore-brain-2/form/b9.html)

<!-- /form:b9 -->

What this changes. LR 29's "afloat it changes nothing" is withdrawn.
Backlog 31's hypothesis is weakened: a boat's dodge saves a fifth of
the boats it is taken for. `dodge_afloat` can still be worth less than
1 if the crossing time it costs is worth more, but the case is now a
trade for the tuner, not a free gain. Backlog 31 stays, its expected
gain smaller, below 30 (the landfall).

<!-- form:g43 -->

!html(treadcore-brain-2/form/g43.html)

<!-- /form:g43 -->

Proof: play unchanged (the per-seed differences). `make test`: brain
70 passed and 8 ignored; client 31; net 14; proto 3; sim 50. No
warnings.

## 31. The run for the beach, 19 October

<!-- form:map8 -->

!html(treadcore-brain-2/form/map8.html)

<!-- /form:map8 -->

Backlog 30, from LR 27: 165 of 819 deaths on `landfall`, 132 of them a
boat sunk by direct fire. The hypothesis: `landfall_order` prices a
beach by the threats near it and the run's heading, not the run's
passage through a gun's reach, so boats sail past guns.

<!-- form:g44 -->

!html(treadcore-brain-2/form/g44.html)

<!-- /form:g44 -->

**The part**: `landfall_shy` (weights.rs, 0 by Paul's choice, so play
is unchanged; `RuleBot::landfall_shy`, set by the Commander). The run
to each beach is cut into tile steps; each step within a hostile
tank's direct range plus 4, or a pillbox's range plus 2, is exposed.
The beach's score adds `4 x landfall_shy x` the exposed tiles: at 1, a
tile in a gun's reach costs as much as four tiles more sailing. Proof:
`a_shy_boat_runs_for_the_beach_clear_of_the_guns` (a near beach whose
run passes a gun, and a farther one clear: at 0 the near, at 1 the
far).

<!-- form:s15 -->

!html(treadcore-brain-2/form/s15.html)

<!-- /form:s15 -->

**The reading**: `landfall_shy = 1` for the trial team, 48 seeds,
`CENSUS_ACTS` on.

<!-- form:s16 -->

!html(treadcore-brain-2/form/s16.html)

<!-- /form:s16 -->

| | d a seat | Deaths (seeds 0 to 15) | On landfall | Direct fire, sunk, on landfall |
| --- | --- | --- | --- | --- |
| Null (LR 27) | 0 | 819 | 165 | 132 |
| `landfall_shy` 1 | +0.65 +/- 0.69 | 821 | 169 | 133 |

**Not confirmed.** The score is inside the noise and the deaths it was
aimed at did not move. (LR 32 measured the explanation below and
withdrew it: the boat had seen its killer in the 10 s before in 78% of
landfall deaths.) Over all 48 seeds the landfall deaths were 548
of 2,522 (21.7%), as in the null's 20.1%. Choosing a beach clear of
the guns the boat sees does not save it. The cause has to be the guns
it does not see: sight and direct range are both 10 tiles (the duck's
note in weights.rs), so a gun the boat could choose around is seen
only once the boat is already in its reach. A price on what is seen
cannot help against what is not.

<!-- form:g45 -->

!html(treadcore-brain-2/form/g45.html)

<!-- /form:g45 -->

<!-- form:b10 -->

!html(treadcore-brain-2/form/b10.html)

<!-- /form:b10 -->

What this changes. `landfall_shy` stays 0. Backlog 30 closes, not
confirmed. Backlog 32: the run for the beach priced by the guns the
team has seen (the duck's remembered guns, `duck_memory`, or the
board's sightings), so a boat knows the beach a teammate saw covered.

<!-- form:g46 -->

!html(treadcore-brain-2/form/g46.html)

<!-- /form:g46 -->

Proof: play unchanged at 0 by construction (the exposure returns 0
before any work, and a score plus 0.0 is the same float; no null run
was repeated). `make test`: brain 71
passed and 8 ignored; client 31; net 14; proto 3; sim 50. No warnings.

<!-- form:g47 -->

!html(treadcore-brain-2/form/g47.html)

<!-- /form:g47 -->

## 32. Who saw the gun that sank the boat, 19 October

<!-- form:map9 -->

!html(treadcore-brain-2/form/map9.html)

<!-- /form:map9 -->

Backlog 32's read, from LR 31: if the boats on landfall die to guns
they never saw, the guns a teammate saw would help.

<!-- form:g48 -->

!html(treadcore-brain-2/form/g48.html)

<!-- /form:g48 -->

**The instrument** (no change to play): under `CENSUS_ACTS`, once a
second, each living trial seat's observation records the hostile tanks
it sees. At each trial death whose code held last was `landfall` and
whose killer is named, the killer is classed as seen in the 10 s
before by the boat, by a teammate, by both, or by neither.

<!-- form:s17 -->

!html(treadcore-brain-2/form/s17.html)

<!-- /form:s17 -->

**The reading** (16 seeds, null run, in ranges of 6, 5 and 5; 0.00 on
every seed):

<!-- form:s18 -->

!html(treadcore-brain-2/form/s18.html)

<!-- /form:s18 -->

| Seen in the 10 s before by | Landfall deaths | Share |
| --- | --- | --- |
| both the boat and a teammate | 128 | 78.0% |
| neither | 35 | 21.3% |
| a teammate only | 1 | 0.6% |
| the boat only | 0 | 0 |
| All with a killer | 164 | |

(LR 35: sight is shared by the whole team, so the split between the
boat and a teammate below differs only by when each was sampled, and
says nothing.)

<!-- form:g49 -->

!html(treadcore-brain-2/form/g49.html)

<!-- /form:g49 -->

(LR 34: the killer stood a median 8 tiles from the boat at its death,
inside its 10-tile range, so "seen" here means seen once the gun could
already fire. The conclusion that boats are not blind is withdrawn.)

<!-- form:g50 -->

!html(treadcore-brain-2/form/g50.html)

<!-- /form:g50 -->

**LR 31's explanation is withdrawn.** The boat had seen the gun that
sank it in nearly four landfall deaths of five, and a teammate had seen
it too: they cross together. A teammate's sighting adds a gun the boat
had not seen once in 164. Backlog 32's part, pricing the guns the team
has seen, has nothing to work with. The "neither" fifth is an upper
bound, since sight is sampled once a second.

<!-- form:g51 -->

!html(treadcore-brain-2/form/g51.html)

<!-- /form:g51 -->

<!-- form:b11 -->

!html(treadcore-brain-2/form/b11.html)

<!-- /form:b11 -->

What, then? The boat sees the gun, prices the beaches (with or without
`landfall_shy`), and dies anyway. It sinks at one hit and cannot fire
back. A beach is chosen once; a change waits 2 s and needs 6 better
(`landfall_order`'s `change`). Once a gun is in sight, the boat's
choice is not which beach but whether to land at all, against standing
off out of the gun's range until the beach is clear or the gun moves.
That is an either/or, so a weight: backlog 33.

<!-- form:g52 -->

!html(treadcore-brain-2/form/g52.html)

<!-- /form:g52 -->

Proof: play unchanged (0.00 on every seed). `make test`: brain 71
passed and 8 ignored; client 31; net 14; proto 3; sim 50.

## 33. Standing off a covered beach, 19 October

<!-- form:map10 -->

!html(treadcore-brain-2/form/map10.html)

<!-- /form:map10 -->

Backlog 33, from LR 32: boats on landfall die to guns they have seen.
The hypothesis: the gun covers the beach, and a boat that waits out of
its reach until it leaves lives.

<!-- form:g53 -->

!html(treadcore-brain-2/form/g53.html)

<!-- /form:g53 -->

**The part**: `landfall_wait` (weights.rs; 0 by Paul's choice, so play
is unchanged; `RuleBot::landfall_wait`, set by the Commander). In
`landfall_order`, once the beach is chosen: if a seen hostile tank is
within its direct range plus 4 of that beach, the boat moves to 16
tiles from the gun, on the line from the gun through the boat, or holds
where it is if already that far. It does so until `landfall_wait`
seconds of the crossing are spent, counted from the first stand-off and
not restarted (a gun flickering in and out of sight cannot hold a boat
off forever), then lands. The wait resets ashore, at a respawn, and
under a hop. `RuleBot::standing_off` and a new code, `stand_off`
(status.rs), let the census count it. Proof:
`a_boat_stands_off_a_covered_beach_for_its_wait` (at 0 the boat lands;
at 10 it backs off to 16 tiles and lands once the 10 s are spent).

<!-- form:s19 -->

!html(treadcore-brain-2/form/s19.html)

<!-- /form:s19 -->

**The reading**: `landfall_wait = 10` for the trial team, 48 seeds,
`CENSUS_ACTS` on.

<!-- form:s20 -->

!html(treadcore-brain-2/form/s20.html)

<!-- /form:s20 -->

| | d a seat | Deaths (seeds 0 to 15) | On landfall | Stand-off time |
| --- | --- | --- | --- | --- |
| Null (LR 27) | 0 | 819 | 165 | |
| `landfall_wait` 10 | -0.51 +/- 0.63 | 798 | 184 | under 0.07% |

**Not confirmed.** The score is inside the noise, and the landfall
deaths did not fall (573 of 2,460 over 48 seeds, 23.3%). The stand-off
hardly ever fired: under 0.07% of the trial team's seat-seconds (below
the 40 commonest codes in every range), and it was the code held last
at about 13 deaths. A gun the boat sees is rarely within reach of the
beach it chose. **The guns that sink boats on landfall are not at the
landing.** They are near the boat somewhere along its run.

<!-- form:g54 -->

!html(treadcore-brain-2/form/g54.html)

<!-- /form:g54 -->

<!-- form:b12 -->

!html(treadcore-brain-2/form/b12.html)

<!-- /form:b12 -->

Three parts on the landfall (LR 31 to 33) have now found nothing to
price. Each assumed where the gun is. The next step reads it: at each
landfall death, the killer's distance to the chosen beach and to the
boat, and whether the killer is ashore (backlog 34).

<!-- form:g55 -->

!html(treadcore-brain-2/form/g55.html)

<!-- /form:g55 -->

`landfall_wait` stays 0.

Proof: play unchanged at 0 by construction (`landfall_wait` 0 skips the
block). `make test`: brain 72 passed and 8 ignored; client 31; net 14;
proto 3; sim 50. No warnings.

## 34. Where the gun that sinks the boat stands, 19 October

<!-- form:map11 -->

!html(treadcore-brain-2/form/map11.html)

<!-- /form:map11 -->

Backlog 34, from LR 31 to 33: three landfall parts each assumed where
the gun is, and none moved the deaths.

<!-- form:g56 -->

!html(treadcore-brain-2/form/g56.html)

<!-- /form:g56 -->

**The instrument** (no change to play): `Brain::beach`, the beach a
boat is running for (`RuleBot::landfall`; the Commander's inner
RuleBot's). Under `CENSUS_ACTS`, at each trial death on `landfall` with
a killer, the census records the killer's distance to the boat and to
that beach, the boat's distance to its beach, and whether the killer
was afloat.

<!-- form:s21 -->

!html(treadcore-brain-2/form/s21.html)

<!-- /form:s21 -->

**The reading** (16 seeds, null run, in ranges of 6, 5 and 5; 0.00 on
every seed; 164 landfall deaths with a killer, every one with a beach
chosen):

<!-- form:s22 -->

!html(treadcore-brain-2/form/s22.html)

<!-- /form:s22 -->

| | Range 0 to 5 | Range 6 to 10 | Range 11 to 15 | All |
| --- | --- | --- | --- | --- |
| Killer to boat, median (quartiles) | 8.1 (7.4, 8.7) | 8.0 (7.5, 9.6) | 8.0 (7.0, 9.4) | about 8 |
| Killer to beach, median (quartiles) | 28.6 (4.1, 33.6) | 28.6 (5.0, 36.8) | 31.8 (6.8, 34.9) | about 29 |
| Boat to beach, median (quartiles) | 24.1 (7.3, 28.4) | 18.3 (6.9, 32.8) | 17.6 (8.1, 30.7) | about 20 |
| Killer within its range + 4 of the beach | 34.0% | 43.3% | 34.1% | 62 of 164, 37.8% |
| Killer nearer the boat than the beach | 60.4% | 53.7% | 68.2% | 98 of 164, 59.8% |
| Killer afloat | 9.4% | 11.9% | 4.5% | 15 of 164, 9.1% |

Three things follow:
1. **The gun is seen when it can already fire.** The killer stood a
   median 8 tiles from the boat, inside its 10-tile direct range, and
   sight is also 10 tiles. LR 32's "the boat had seen its killer in
   the 10 s before" is true, but the sighting came at or inside the
   gun's range, too late to act on. LR 32's reading stands; its
   conclusion that the boats are not blind is withdrawn in this sense:
   they are blind until it is too late.
2. **Two kinds of death.** About two in five killers stood at the beach
   (within 14 tiles of it, the first quartile 4 to 7 tiles), a beach
   chosen a median 20 tiles off and so out of sight. That is why the
   stand-off (LR 33) found nothing to see. About three in five stood
   along the run, nearer the boat than its beach: guns on the coast
   the boat sailed past. Under one in ten were afloat.
3. **The limit is knowledge, not choice.** A boat's own sight cannot
   price either kind in time, and teammates crossing together see the
   same. What the team does not use is what it knows of the coast: the
   team board's hostile influence (`board.rs`, built under `board`,
   read by nothing since LR 24). A beach and a run priced by that
   field could see a held coast before the boat is in range.

<!-- form:g57 -->

!html(treadcore-brain-2/form/g57.html)

<!-- /form:g57 -->

<!-- form:b13 -->

!html(treadcore-brain-2/form/b13.html)

<!-- /form:b13 -->

What this changes. Backlog 34 closes: the gun stands either at the
beach or along the coast of the run, out of sight until in range.
Backlog 35: price the landfall by the team board's hostile influence,
at the beach and along the run (needs `board`). The parts of LR 31 and
33 (`landfall_shy`, `landfall_wait`) stay at 0; either can be fed the
board's knowledge instead of the boat's sight.

<!-- form:g58 -->

!html(treadcore-brain-2/form/g58.html)

<!-- /form:g58 -->

Proof: play unchanged (0.00 on every seed). `make test`: brain 72
passed and 8 ignored; client 31; net 14; proto 3; sim 50. No warnings.

## 35. Known earlier, and lost, 19 October

<!-- form:map12 -->

!html(treadcore-brain-2/form/map12.html)

<!-- /form:map12 -->

Backlog 35's read, from LR 34: a boat sees its killer only once it is
in range, so could the team board's hostile influence price the coast
before then?

<!-- form:g59 -->

!html(treadcore-brain-2/form/g59.html)

<!-- /form:g59 -->

**What the code says first.** Two facts, read before measuring:
- Sight is shared by the whole team (`World::visible_to`: any allied
  tank or drone within its vision). A seat's observation is the team's.
  LR 32's split between "the boat" and "a teammate" could only differ
  by when each was sampled; that split is vacuous and is marked so.
- The board keeps no memory (`TeamBoard::rebuild` clears its influence
  and threat each second and fills them from what the team sees now).
  It cannot know a gun the team does not see at that moment, which is
  the case LR 34 found. Backlog 35, as written, cannot work.

<!-- form:s23 -->

!html(treadcore-brain-2/form/s23.html)

<!-- /form:s23 -->

<!-- form:b14 -->

!html(treadcore-brain-2/form/b14.html)

<!-- /form:b14 -->

The question that remains: had the team seen the killer earlier, and
lost it?

<!-- form:g60 -->

!html(treadcore-brain-2/form/g60.html)

<!-- /form:g60 -->

**The instrument** (no change to play): under `CENSUS_ACTS`, each
hostile tank in the trial team's sight is logged with its position
once a second. At each landfall death with a killer, the killer is
classed: seen 10 to 60 s before, then within its direct range plus 4
of where the boat died; seen 10 to 60 s before, elsewhere; or not seen
then.

<!-- form:g61 -->

!html(treadcore-brain-2/form/g61.html)

<!-- /form:g61 -->

**The reading** (16 seeds, null run; 0.00 on every seed):

<!-- form:s24 -->

!html(treadcore-brain-2/form/s24.html)

<!-- /form:s24 -->

| The killer | Deaths | Share |
| --- | --- | --- |
| seen 10 to 60 s before, within reach of where the boat died | 76 | 46.3% |
| seen 10 to 60 s before, elsewhere | 26 | 15.9% |
| not seen 10 to 60 s before | 62 | 37.8% |
| All | 164 | |

**Nearly half the landfall deaths were known earlier.** The team had
seen the gun standing near the place the boat would die, 10 s to a
minute before, then lost sight of it (it moved behind the sight line,
or the team's eyes moved on), and the boat sailed into it. Nothing in
the brain keeps a hostile tank's last position for long. The duck
keeps a seen gun for `duck_memory` (5 s) and only for ducking; the
board for 1 s.

<!-- form:g62 -->

!html(treadcore-brain-2/form/g62.html)

<!-- /form:g62 -->

<!-- form:b15 -->

!html(treadcore-brain-2/form/b15.html)

<!-- /form:b15 -->

What this changes. Backlog 35 closes: the board forgets. Backlog 36:
the landfall's guns (its `danger`, `toward`, and the `landfall_shy`
and `landfall_wait` checks) include each hostile tank where it was
last seen, for `landfall_memory` seconds (a weight, Paul's default to
ask; 0 is today's). It reaches up to the 46% of landfall deaths whose
killer was seen near there earlier.

<!-- form:g63 -->

!html(treadcore-brain-2/form/g63.html)

<!-- /form:g63 -->

Proof: play unchanged (0.00 on every seed). `make test`: brain 72
passed and 8 ignored; client 31; net 14; proto 3; sim 50. No warnings.

## 36. Guns remembered for the landfall, 19 October

<!-- form:map13 -->

!html(treadcore-brain-2/form/map13.html)

<!-- /form:map13 -->

Backlog 36, from LR 35: in 46% of landfall deaths the team had seen the
killer near there 10 to 60 s before, and lost it.

<!-- form:g64 -->

!html(treadcore-brain-2/form/g64.html)

<!-- /form:g64 -->

**The part**: `landfall_memory` (weights.rs; 0 by Paul's choice, so
play is unchanged; `RuleBot::landfall_memory`, set by the Commander).
`RuleBot::remember_guns`, each tick in `think_map`, keeps each hostile
tank the team sees where it is, and a tank out of sight where it was
last seen, until the memory's seconds are up, the tank is seen again,
or its spot is in a teammate's sight (within 0.9 of `TANK_VISION`)
with no tank there. `RuleBot::known_guns`, the seen and the
remembered, is what `landfall_order` prices: the beach's `danger`, the
run's heading (`toward`), its exposure (`landfall_shy`) and the
stand-off's cover (`landfall_wait`). At 0 the list is the seen tanks in
the same order as before. Proof:
`a_gun_seen_and_lost_still_prices_the_run` (a gun beside the near
beach's run, seen and then lost: at memory 0 the boat takes the near
beach, at 30 the far one, and the near one again after 31 s).

<!-- form:s25 -->

!html(treadcore-brain-2/form/s25.html)

<!-- /form:s25 -->

**The reading**: the three landfall weights on together for the trial
team (`landfall_memory` 30, `landfall_shy` 1, `landfall_wait` 10), 48
seeds, `CENSUS_ACTS` on.

<!-- form:s26 -->

!html(treadcore-brain-2/form/s26.html)

<!-- /form:s26 -->

| | Null (LR 27, seeds 0 to 15) | All three (seeds 0 to 15) | All three (48 seeds) |
| --- | --- | --- | --- |
| d a seat | 0 | +1.84 +/- 1.13 | **+2.31 +/- 0.58** |
| Deaths | 819 | 747 | 2,298 |
| On landfall (code held last) | 165 | 82 | 281 |
| Killer seen near there 10 to 60 s before | 76 | 16 | 59 |
| Dead share of seat-seconds | 46.5% | 42.2% | |
| Stand-off share of seat-seconds | under 0.07% (LR 33) | 0.17% | 0.16% |

By range: +1.84 +/- 1.13, +3.07 +/- 0.91, +2.00 +/- 0.97.

<!-- form:g65 -->

!html(treadcore-brain-2/form/g65.html)

<!-- /form:g65 -->

**Confirmed.** The trial team scores 2.31 a seat more, four standard
errors out, and every range is positive. Landfall deaths halve (165 to
82 on the same seeds), and the deaths the memory was aimed at, a gun
seen near there earlier, fall from 76 to 16. The stand-off now acts,
because remembered guns give it a cover to see. Of the earlier
landfall parts, `landfall_shy` (LR 31) and `landfall_wait` (LR 33)
read nothing useful on their own; with memory they have something to
price.

<!-- form:g66 -->

!html(treadcore-brain-2/form/g66.html)

<!-- /form:g66 -->

<!-- form:b16 -->

!html(treadcore-brain-2/form/b16.html)

<!-- /form:b16 -->

What is not yet known: which of the three carries the gain. Memory
alone also feeds the beach's `danger` and the run's heading, which
were already on. Backlog 37 takes each away in turn. The defaults are
Paul's: all three stay 0 until he moves them.

<!-- form:g67 -->

!html(treadcore-brain-2/form/g67.html)

<!-- /form:g67 -->

Proof: play unchanged at 0 (`known_guns` is the seen tanks in order;
`remember_guns` keeps nothing). `make test`: brain 73 passed and 8
ignored; client 31; net 14; proto 3; sim 50. No warnings.

## 37. Which landfall weight carries the gain, 19 October

<!-- form:map14 -->

!html(treadcore-brain-2/form/map14.html)

<!-- /form:map14 -->

Backlog 37, from LR 36: `landfall_memory` 30, `landfall_shy` 1 and
`landfall_wait` 10 together read +2.31 +/- 0.58. Each is taken back to
0 in turn, 48 seeds each, against the null run (the defaults for all),
`CENSUS_ACTS` on.

<!-- form:s27 -->

!html(treadcore-brain-2/form/s27.html)

<!-- /form:s27 -->

**Memory off** (`landfall_shy` 1, `landfall_wait` 10,
`landfall_memory` 0):

<!-- form:g68 -->

!html(treadcore-brain-2/form/g68.html)

<!-- /form:g68 -->

| | d a seat (48 seeds) | Landfall deaths, seeds 0 to 15 | Killer seen near there earlier |
| --- | --- | --- | --- |
| Null (LR 27, 35) | 0 | 165 | 76 |
| All three (LR 36) | +2.31 +/- 0.58 | 82 | 16 |
| Memory off | **-1.08 +/- 0.53** | 164 | 72 |

By range: -0.82 +/- 0.86, -0.71 +/- 1.06, -1.70 +/- 0.82.

<!-- form:g69 -->

!html(treadcore-brain-2/form/g69.html)

<!-- /form:g69 -->

**The memory carries the gain.** Without it, the two weights over the
guns a boat sees cost about a point, just outside two errors, and the
landfall deaths are the null's. That matches LR 31 and 33, each alone,
with the same sign. The difference between this run and LR 36, about
3.4 a seat, is what remembering the guns is worth to the other two.

<!-- form:g70 -->

!html(treadcore-brain-2/form/g70.html)

<!-- /form:g70 -->

<!-- form:b17 -->

!html(treadcore-brain-2/form/b17.html)

<!-- /form:b17 -->

**Shy off and wait off** (each with the memory on):

<!-- form:g71 -->

!html(treadcore-brain-2/form/g71.html)

<!-- /form:g71 -->

| Trial | d a seat (48 seeds) | Landfall deaths, seeds 0 to 15 | All 48 seeds | Killer seen near there earlier (0 to 15) |
| --- | --- | --- | --- | --- |
| Null | 0 | 165 | | 76 |
| All three (LR 36) | **+2.31 +/- 0.58** | 82 | 281 | 16 |
| Memory off | -1.08 +/- 0.53 | 164 | 542 | 72 |
| Shy off (memory, wait) | +1.50 +/- 0.67 | 103 | 341 | 16 |
| Wait off (memory, shy) | +0.69 +/- 0.64 | 113 | 369 | 25 |

By range, shy off: +1.55 +/- 1.04, +1.62 +/- 1.35, +1.33 +/- 1.16;
wait off: +0.26 +/- 1.11, +1.23 +/- 1.07, +0.59 +/- 1.20.

<!-- form:g72 -->

!html(treadcore-brain-2/form/g72.html)

<!-- /form:g72 -->

**All three carry part of it, and the memory is the base.** Without the
memory the other two cost a point. With it, the stand-off is worth
about 1.6 a seat (all three against wait off) and the run's exposure
about 0.8 (all three against shy off). Each of those differences is
read across two runs against the null, not paired with each other, so
they are rougher than the table's errors. Shy off alone is outside two
errors (+1.50 +/- 0.67, 2.2 errors); wait off is not (1.1). The
landfall deaths order the runs the same way as the score: all three
fewest, then shy off, wait off, and memory off with the null.

<!-- form:s28 -->

!html(treadcore-brain-2/form/s28.html)

<!-- /form:s28 -->

The best measured setting is all three at once. Its numbers (30 s,
1, 10 s) were picked by hand and are not tuned. Moving any default is
Paul's choice.

<!-- form:g73 -->

!html(treadcore-brain-2/form/g73.html)

<!-- /form:g73 -->

## 38. The landfall's three on by default, and the reverse reading, 19 October

<!-- form:map15 -->

!html(treadcore-brain-2/form/map15.html)

<!-- /form:map15 -->

Paul, after LR 37: "Yes, all three on." `landfall_memory` 30,
`landfall_shy` 1 and `landfall_wait` 10 are the defaults (weights.rs).
A Commander takes them from its Settings; a plain RuleBot (the lone
aggro bot, and any RuleBot seat) keeps 0, as it keeps the dodge's
constants. Every test passes with the new defaults.

<!-- form:s29 -->

!html(treadcore-brain-2/form/s29.html)

<!-- /form:s29 -->

**The reverse reading.** As proof of the switch, the census was run
the other way round: the old defaults (all three 0) as the trial team,
against two teams on the new, 48 seeds.

<!-- form:g74 -->

!html(treadcore-brain-2/form/g74.html)

<!-- /form:g74 -->

| | Trial | Baselines | d a seat (48 seeds) |
| --- | --- | --- | --- |
| LR 36 (forward) | all three on | the old defaults | **+2.31 +/- 0.58** |
| Reverse | the old defaults | all three on | **-0.08 +/- 0.45** |

By range, reverse: -0.35 +/- 0.82, -0.77 +/- 0.62, +0.86 +/- 0.86.

<!-- form:g75 -->

!html(treadcore-brain-2/form/g75.html)

<!-- /form:g75 -->

**The two do not mirror.** A team with the memory beats teams without
it by 2.3 a seat; a team without it among teams with it loses nothing
that 48 seeds can see. The gain is real against opponents that play
the old way and not shown against opponents that play the new. One
reading, untested: the stand-off and the run's price change where
boats land and which coasts are contested for every team. A memory
team's edge then depends on its opponents landing where the guns are,
and a no-memory team among memory teams finds the coasts less
contested. What the switch does to play when every team has it is
measured by neither census: the census reads a team against others,
not a team against itself.

<!-- form:s30 -->

!html(treadcore-brain-2/form/s30.html)

<!-- /form:s30 -->

<!-- form:b18 -->

!html(treadcore-brain-2/form/b18.html)

<!-- /form:b18 -->

The defaults stay as Paul chose. Backlog 38: what all three do when
every team has them. That needs a fixed reference the census does not
have: a team of the old defaults kept for comparison, or a score that
is not relative (survival time, landfall deaths a seat, matches
finished).

<!-- form:g76 -->

!html(treadcore-brain-2/form/g76.html)

<!-- /form:g76 -->

Proof: `make test`: brain 73 passed and 8 ignored; client 31; net 14;
proto 3; sim 50. No warnings. 360 functions, 121 undocumented.

## 39. The landfall's three when every team has them, 19 October

<!-- form:map16 -->

!html(treadcore-brain-2/form/map16.html)

<!-- /form:map16 -->

Backlog 38, from LR 38: the relative census reads +2.31 forward and
-0.08 in reverse. What do the three do to the game when every team has
them?

<!-- form:s31 -->

!html(treadcore-brain-2/form/s31.html)

<!-- /form:s31 -->

**The method.** The census sets only the trial team's weights, but a
null run is every team on the defaults. LR 27's null run (seeds 0 to
15) was every team on the old defaults, and play at the old defaults
has not changed since (each new weight at 0 adds nothing). A null run
now, on the same seeds, is every team on the new. Both with
`CENSUS_ACTS`. These are absolute readings, not paired by seed, so they
carry no standard error.

<!-- form:g77 -->

!html(treadcore-brain-2/form/g77.html)

<!-- /form:g77 -->

| Seeds 0 to 15, every team | Old defaults (LR 27) | New defaults |
| --- | --- | --- |
| Trial team's deaths | 819 | 848 |
| On landfall (code held last) | 165 | 89 |
| In a dodge (code held last) | 354 | 434 |
| Seat-seconds (the matches' length) | 206,685 | 216,000 (+4.5%) |
| Deaths per 1,000 seat-seconds | 3.96 | 3.93 |
| Dead share | 46.5% | 41.9% |
| Living seat-seconds | 110,615 | 125,471 (+13%) |
| Mean score a seat | 8.38 | 7.95 |

**The deaths move; they do not fall.** With every team on the new
defaults, the boats lost on the run for the beach nearly halve (165 to
89), but the deaths in a dodge rise by about as many (354 to 434), and
the death rate is the same. The tanks that used to sink on the way in
now land, and die ashore under indirect fire. The matches run 4.5%
longer and the team spends 13% more time alive, which is what goal 5
asks for. The mean score a seat falls (8.38 to 7.95). It is a weighted
sum that counts kills and holdings, and it is relative to how the
other teams play, so without per-seed pairing this change cannot be
told from noise.

<!-- form:s32 -->

!html(treadcore-brain-2/form/s32.html)

<!-- /form:s32 -->

<!-- form:b19 -->

!html(treadcore-brain-2/form/b19.html)

<!-- /form:b19 -->

This explains LR 38's asymmetry. A team with the memory, among teams
without it, saves its boats while its opponents' boats still sink: it
gains. A team without it, among teams with it, still loses boats, but
its opponents' saved tanks die ashore instead, so the relative score
evens out.

<!-- form:g78 -->

!html(treadcore-brain-2/form/g78.html)

<!-- /form:g78 -->

What this changes. The defaults stay as Paul chose: the game is longer
and as deadly, with the deaths moved off the water. The next lever is
where the deaths moved to: the dodge ashore, now 51% of the deaths
held last. *[Correction, 8 December 2026: The 51% is 434 of 848, every death whose code held last was the dodge, afloat as well as ashore: the dodge's code counts boats too (in Section 27, 91 of its 354 deaths were boats sunk by indirect fire in a dodge).]* LR 29 showed the dodge pays; its numbers (`dodge_horizon`,
`dodge_clear`) have never been tuned (backlog 28's close), and the
tuner (backlog 23) is the way to tune them.

<!-- form:g79 -->

!html(treadcore-brain-2/form/g79.html)

<!-- /form:g79 -->

Proof: no code changed. `make test` as in LR 38.

## 40. SPSA on the paired census, 19 October

<!-- form:map17 -->

!html(treadcore-brain-2/form/map17.html)

<!-- /form:map17 -->

Backlog 23, from CI-001 VI: the (1 + lambda) tuner selects noise. The
recommended replacement is SPSA (Spall 1992), because the fair census
already measures a paired difference.

<!-- form:g80 -->

!html(treadcore-brain-2/form/g80.html)

<!-- /form:g80 -->

<!-- form:b20 -->

!html(treadcore-brain-2/form/b20.html)

<!-- /form:b20 -->

**The parts**:
- `CENSUS_BASE_WEIGHTS` (fleet.rs `brain_census`): a weights file for
  the two baseline teams, as `CENSUS_WEIGHTS` is for the trial. The
  header line prints both sides' changed weights. With it, one census
  plays theta + c delta against theta - c delta, and every team on
  some old defaults against the new is one run (LR 39 needed two).
- `scripts/spsa.sh` (`make spsa`): SPSA in log space over the weights
  named in `TUNE`, each positive. Each step k draws a sign delta_i for
  every tuned weight and plays one fair census on `SEEDS` fresh seeds
  (`SEED0 + (k - 1) SEEDS`), the trial team on theta_i exp(+c_k
  delta_i), the baselines on theta_i exp(-c_k delta_i). The census's
  difference a seat d is f(+) - f(-); each log theta_i moves by a_k d
  / (2 c_k delta_i), capped at `MAXSTEP` (0.5). The gains follow
  Spall: a_k = A / (k + 1)^0.602, c_k = C / k^0.101 (A 0.6, C 0.4).
  `SET` plants values on the start; `steps.tsv` keeps every step with
  its difference and standard error. A result is promoted only after
  beating the defaults on 48 seeds the search did not use.

<!-- form:s33 -->

!html(treadcore-brain-2/form/s33.html)

<!-- /form:s33 -->

**The planted test** (CI-001 VI.D): a weight with a known large effect,
detuned, which a working tuner must move back. `w_wounded`, named in
CI-001, has never been measured, so a failure there would say nothing.
`landfall_memory` has: removing it cost about 3.4 a seat (LR 37). It
is set to 5 s (default 30) and tuned alone: 8 steps of 12 seeds.
The first four steps, as committed with LR 40 (the whole run in LR
41):

<!-- form:s34 -->

!html(treadcore-brain-2/form/s34.html)

<!-- /form:s34 -->

| k | d a seat | Its error | landfall_memory after |
| --- | --- | --- | --- |
| 1 | -0.13 | 1.80 | 4.69 |
| 2 | -0.87 | 1.24 | 3.27 |
| 3 | +0.55 | 1.33 | 3.99 |
| 4 | +1.21 | 1.43 | 2.68 |

Every step's difference is inside its error: at 12 seeds a step reads
to about 1.4 a seat, and between memory of 2 s and 5 s the true
difference is likely far smaller. The walk so far is noise. LR 41
gives the whole run.

<!-- form:g81 -->

!html(treadcore-brain-2/form/g81.html)

<!-- /form:g81 -->

Proof: `make test`: brain 73 passed and 8 ignored. A plumbing run (1
step, 3 seeds of 120 s) wrote both sides' files, and the header shows
the trial on 4.48 s and the baselines on 2.01 s.

<!-- form:g82 -->

!html(treadcore-brain-2/form/g82.html)

<!-- /form:g82 -->

## 41. The planted test, first run: a flat slope, 19 October

<!-- form:map18 -->

!html(treadcore-brain-2/form/map18.html)

<!-- /form:map18 -->

LR 40's planted test, whole: `landfall_memory` from 5 s, tuned alone,
8 steps of 12 fresh seeds (1,000 to 1,095), A 0.6, C 0.4.

<!-- form:s35 -->

!html(treadcore-brain-2/form/s35.html)

<!-- /form:s35 -->

| k | d a seat | Its error | landfall_memory after |
| --- | --- | --- | --- |
| 1 | -0.13 | 1.80 | 4.69 |
| 2 | -0.87 | 1.24 | 3.27 |
| 3 | +0.55 | 1.33 | 3.99 |
| 4 | +1.21 | 1.43 | 2.68 |
| 5 | -0.59 | 0.88 | 3.21 |
| 6 | -0.84 | 1.09 | 4.05 |
| 7 | +0.36 | 1.57 | 4.45 |
| 8 | -0.77 | 1.14 | 3.69 |

**Not passed.** The weight ended at 3.69 s, below where it started,
after a walk in which no step's difference was outside its error. The
mean of the eight differences, each signed by its draw, is no
different from zero.

<!-- form:g83 -->

!html(treadcore-brain-2/form/g83.html)

<!-- /form:g83 -->

<!-- form:b21 -->

!html(treadcore-brain-2/form/b21.html)

<!-- /form:b21 -->

**Why, most likely: the plant sat on a flat.** With C 0.4 the two
sides played memories of about 3.4 and 7.5 s around 5 s. The deaths
the memory prevents were sightings 10 to 60 s old (LR 35). Below
about 10 s, memory barely acts, so the slope there is near zero and
each step reads only noise. SPSA was not shown to fail; the test did
not give it a slope. A planted test has to sit where the effect is.

<!-- form:s36 -->

!html(treadcore-brain-2/form/s36.html)

<!-- /form:s36 -->

What this changes. The test runs again with C 1.0: the two sides then
play about 13.6 s and 1.8 s, so every step straddles the range where
memory acts. If SPSA climbs from there, the tool works when the slope
is visible. If it does not, 12 seeds a step is too few for this
effect, and the next try is 24.

<!-- form:g84 -->

!html(treadcore-brain-2/form/g84.html)

<!-- /form:g84 -->

Proof: no code changed.

## 42. The planted test, second run: it climbs, slowly, 19 October

<!-- form:map19 -->

!html(treadcore-brain-2/form/map19.html)

<!-- /form:map19 -->

LR 41's planted test again with C 1.0, so each step's two sides
straddle the range where memory acts. `landfall_memory` from 5 s,
tuned alone, 8 steps of 12 fresh seeds (the same seeds, 1,000 to
1,095), A 0.6.

<!-- form:s37 -->

!html(treadcore-brain-2/form/s37.html)

<!-- /form:s37 -->

| k | Plus side (s) | Minus side (s) | d a seat | Its error | The longer side better by | Memory after |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1.8 | 13.6 | +1.98 | 1.52 | -1.98 | 3.38 |
| 2 | 8.6 | 1.3 | +2.75 | 1.99 | +2.75 | 5.34 |
| 3 | 13.1 | 2.2 | +1.33 | 1.56 | +1.33 | 6.48 |
| 4 | 2.7 | 15.5 | -0.33 | 1.64 | +0.33 | 6.76 |
| 5 | 2.9 | 15.8 | -1.62 | 0.93 | +1.62 | 8.21 |
| 6 | 18.9 | 3.6 | +1.18 | 1.63 | +1.18 | 9.37 |
| 7 | 4.1 | 21.3 | -3.13 | 0.79 | +3.13 | 12.99 |
| 8 | 29.2 | 5.8 | -0.99 | 1.19 | -0.99 | 11.79 |

**Partly passed.** The weight climbed from 5 to 11.8 s, toward the
known better value. Six steps of eight read the longer memory better,
by +0.92 +/- 0.62 a seat on average (1.5 errors), and step 7 alone was
outside its error. *[Correction, 8 December 2026: By one error, steps 1 (1.98 against 1.52) and 5 (1.62 against 0.93) are outside theirs too; step 7 is alone only past two errors (3.13 against twice 0.79, 1.58).]* With the slope in view, SPSA moves the right way.
It is slow: after 96 seeds it is less than halfway to 30 s in log
terms (ln 11.8 - ln 5 = 0.86 of 1.79). With Spall's decaying gains it
would take about as many steps again.

<!-- form:s38 -->

!html(treadcore-brain-2/form/s38.html)

<!-- /form:s38 -->

<!-- form:b22 -->

!html(treadcore-brain-2/form/b22.html)

<!-- /form:b22 -->

What it says for the dodge. The planted effect was about 3.4 a seat
between 0 and 30 s (LR 37), the largest part measured, and SPSA at 12
seeds a step only crawls toward it. The dodge's numbers act on
something smaller. Tuning them is a long run: 24 seeds a step (errors
about 0.8) *[Correction, 8 December 2026: An error falls as one over the square root of the seeds: Section 40's 1.4 a seat at 12 seeds is 1.4 divided by the square root of 2, about 1.0, at 24 seeds, not 0.8; 0.8 would take (1.4 / 0.8)² × 12, about 37 seeds.]*, A 1.0, and 16 or more steps, about 2.5 hours. The result
then has to beat the defaults on 48 seeds the search did not use.

<!-- form:g85 -->

!html(treadcore-brain-2/form/g85.html)

<!-- /form:g85 -->

Proof: no code changed.

<!-- form:data -->

## Test Data and Simulations

Every number here is the fair census's: whole matches on naval.map, 900 s each with respawns 3, each seed played three times so that every team takes the trial seat once. A part is read as the trial team's mean score a seat less the baseline teams', seed by seed, with its standard error over 12 or 48 seeds, the 48 in three ranges of 16 run side by side. With CENSUS_ACTS on, the census also kept each trial seat's status code every second, the code held last at each death and what took the tank; the meter counted the dodges, ashore and afloat, those hit and those killed. A null run, every team on the defaults, reads 0 on every seed. SPSA's planted test ran eight steps of 12 fresh seeds each.

| Part, against the null run | Seeds | Difference a seat | Error | Reading |
|---|---|---|---|---|
| the posture's lean, w_posture 0.5 | 48 | −0.81 | 0.65 | inside the noise; stays off |
| dodge_hold 1 | 48 | −1.18 | 0.55 | just outside, worse |
| the dodge off | 48 | −2.45 | 0.67 | 3.7 errors: the dodge pays |
| landfall_shy 1 | 48 | +0.65 | 0.69 | inside the noise |
| landfall_wait 10 | 48 | −0.51 | 0.63 | inside the noise |
| the landfall's three together | 48 | +2.31 | 0.58 | four errors: confirmed |
| shy and wait, memory off | 48 | −1.08 | 0.53 | just outside, worse |
| reverse: old defaults among the new | 48 | −0.08 | 0.45 | inside the noise |

!html(treadcore-brain-2/form/data.html)

The first chart is a replay of the measured numbers in Section 27's table: the trial team's 819 deaths in sixteen seeds, by the code held last. The second is a simulation: Section 24's rule for the seeds a reading needs, n = (2 × σ ÷ m)², where σ is the spread of a seed's difference and m the effect to be put past two errors, run forward for three spreads the report measured, 3.6 for the duck, 3.0 for team_rotate and 0.8 for forget, at effects from half a point to two points. At half a point it gives about the report's 200, 140 and 10 seeds, and a whole point takes a quarter of that. One more check was run and is drawn in Section 42: SPSA's own update, run forward with each step's difference and the report's gains, gives every value of Sections 41 and 42 to within a hundredth.

<!-- /form:data -->

