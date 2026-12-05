# Where the Tank Looks: Attention, a Locked Generation, and a World for Every Tank

*Paul Richeson · Lab Report — IEEE Format · 4 December 2026 · fourth edition*

Paul Richeson, treadcore.org; Claude Code (Claude Opus 5.5) as the pair, on the Mac. Copyright (c) 2026 Paul Richeson. MIT licensed, as orrery and treadcore.

Companions: orrery `tools/report/attention.py` makes this report's numbers and figures. It reads every milestone's first layer and recomputes a trace's hidden units. It also reads five weeks of training from the queue's own tables (each home's `growth.tsv` and `elect.tsv`, and the queue's `events.jsonl`), does the arithmetic of each design, and draws the plan's chart. `tools/report/attend.py` is ATTEND itself, written as the reference implementation, with its tests; `tools/report/attention_diagrams.py` draws the diagrams beside the paragraphs. The data is in `docs/attention/data.json` and `docs/attention/attend.json`.

!html(attention/d-001.html)

*Diagram 1. Where this report's numbers come from: the queue's tables and the trial's trace, through three scripts, into the data, the figures, these diagrams, the page and the film.*

treadcore is at f45bf75, read only; pull requests #3, #4 and #5 were merged this morning. The source Paul gave is Welch Labs, *How DeepSeek Rewrote the Transformer [MLA]* [3]. The reports before this one are *Ready before the Fight* and *Taking the House*.

## Abstract

Paul asked whether a generation and its senses can be locked so that work goes into improving them, how the net's feedback mechanisms adapt and how attention would change them, and whether every tank should have a world of its own. Then he asked for more: the training described, more graphs, plain words and overviews, how the work would be built, and a plan with a Gantt chart. Then more again: a diagram beside nearly every paragraph, the senses at the sensor level, the future architecture from the outside in, the matrix grown so that attention keeps the past design, tanks that ask for vision, and an implementation after the transcript.

!html(attention/d-002.html)

*Diagram 2. Paul's three questions, their answers, and what the later editions add.*

**Locking.** The world ladder has stood at M0083 since 30 November. By 11:31 on 4 December the elections had refused 282 candidates in a row. The NEAR home's candidates beat M0083 head to head by 27 to 33 standard errors. Every one of them falls under two of M0083's gauntlet floors, C7 and T3. So a generation is already locked in practice. So are the senses: the 71 inputs use 6,102 of the 6,144 weights that fit beside a second net in 48 KB of shared memory.

!html(attention/d-003.html)

*Diagram 3. Why the ladder is locked: it climbed to M0083 and stopped; the NEAR candidates win the duel and fall under C7's and T3's floors.*

**The training.** Section V describes it, from five weeks of the queue's tables:
- 1,357,324 generations in six homes since 28 October.
- About 130 billion runs in the maze home alone, each run in its own world.
- 2,358 elections: 35 milestones by the rule, 33 more forced in after three dry hours.

!html(attention/d-004.html)

*Diagram 4. Five weeks of training as a cascade, from the homes to the elections; nothing elected since M0083.*

The population's pay has stayed level for four weeks while the ladder kept rising. That is the mark of a population whose opponents improve as fast as it does.

!html(attention/d-005.html)

*Diagram 5. The Red Queen, sketched: the population and its opponents rise together, so the pay stays level while the frozen ladder climbs.*

**The net.** It is a 71-48-48-6 perceptron that corrects scripted rules through a gate. It has two bits of memory, and 97.5% of its first layer sits at +1 or −1: it is a bank of switches. Its weights grew as mutation's random walk predicts, so their sizes cannot say which senses it uses. Taking a sense away and measuring the loss can.

!html(attention/d-006.html)

*Diagram 6. The net, with M0083's own first-layer units at one recorded step: nearly every unit is a switch at +1 or -1.*

**Attention.** Applied to a tank, attention makes each thing it senses a token with a bearing, and each of four heads asks one question from the tank's own state. DeepSeek's latent attention, with its absorbed matrices, fits crucible's real bottleneck, the shared-memory budget: 5,370 weights. Section XV says how it would be built, file by file. Section XVI plans it over seven weeks: the lock by 10 December, the measurements by 22 December, ATTEND-plus's trial on one island from 23 December to 6 January, and Paul's decision on 7 January.

!html(attention/d-007.html)

*Diagram 7. Attention for a tank: tokens round the hull, four heads asking, today's tail; the genes of each form against the 6,144 a net may have.*

**The implementation.** `tools/report/attend.py` is ATTEND, written. It caches a compressed latent per remembered moment, holding both what the tank read and what it decided. It absorbs the up-projections, and it turns each latent by its bearing or its age, which keeps absorption exact for a tank as it could not be for DeepSeek. ATTEND-plus keeps M0083's first layer whole and adds the heads' columns at zero, the way every sense since October was added. It reproduces all twelve recorded generations of trial 0028 bit for bit, over 14,299 steps. A seventh output can send up a recon drone, the game's own, whose sightings become tokens.

!html(attention/d-008.html)

*Diagram 8. attend.py and its tests: all passed; ATTEND-plus is M0083 bit for bit on the recorded trial.*

**Worlds.** Every tank already plays in its own world, 524,288 of them a generation. The shared pillbox Paul saw is in the films, which draw one run's pillboxes under every ghost.

!html(attention/d-009.html)

*Diagram 9. Training gives every run a board of its own; the films draw every ghost on one board (the health bars are illustrative).*

*Index Terms*: neuroevolution, attention, multi-head latent attention, permutation invariance, sensor ablation, parallel simulation, genetic algorithms.

!html(attention/films.html)

## At a glance

!html(attention/fig-goal.html)

*Fig. 1. The whole picture. The game needs a driver for its tanks. A brain of rules and a small net drives each one. Crucible breeds that net on three GPUs. The judges pick a milestone, and the milestone goes back to the game and becomes the bar for the next one. This report's three questions sit on that loop.*

| Question | Short answer | What it takes |
|---|---|---|
| Can we lock a generation? | Yes. M0083 has held through 282 elections since 30 November. Name it the anchor, and calber 4348 (+33.4 se head to head) the challenger | Paul's word (D1); registering both, one day (L1) |
| Can we lock the senses? | Yes, and they are full: 71 senses, 6,102 of the 6,144 weights that fit | Paul's word (D2, D3); SENSES-71 in the spec, and the source pinned |
| How do we improve from there? | Measure what each sense is worth by taking it away (E1–E3); win back C7 and T3; try attention on one island | Sections XIII, XV and XVI |
| What would attention change? | The net would choose each step which senses matter; one reader would serve all twelve rays; there would be room for new senses | ATTEND: 5,370 weights, about two weeks to build and two to try |
| Can attention keep what M0083 knows? | Yes, by growing the matrix as every sense was grown: ATTEND-plus keeps M0083's first layer whole and adds the heads' columns at zero. It is M0083 bit for bit on 14,299 recorded steps | `attend.py`, written and tested; the opponent read from global memory (A3) |
| Can a tank ask for vision? | Yes: a seventh output sends up the game's recon drone (20 tiles of sight against 10), and what it sees comes in as tokens | after the gate (W4, W5) |
| Parallel universes? | Already the case: 524,288 worlds a generation. Only the films share a pillbox; they will draw each world's. Shared dice would make selection fairer | F1 (films); M5 and M6 (common random numbers) |
| When? | Begun 4 December: the lock, the census and ATTEND built and proven on the card, waiting on merges; the trial started (Paul, 4 December), its first segment after boburner's queued ones, read about 21 December; the decision 22 December | Fig. 20, Table XIII |

*Table I. The report in eight lines.*

**The goal.** A tank that plays treadcore the way a good player does. It finds its way round walls and trees, takes a pillbox from outside the pillbox's reach, builds a base, and wins a duel. It learns this on the fleet's GPUs instead of having it written by hand, and every new version is measured against the one before. This report's part of that goal is the senses: fixing what the tank perceives so its worth can be measured, then giving the tank a way to choose, from moment to moment, what to look at.

!html(attention/d-010.html)

*Diagram 10. The goal in four skills, each learned, each measured against the brain before it.*

**How to read it.** Each section opens with a short passage *in plain words*. The detail and the evidence follow. Table II, in Section II, explains the words the rest of the report uses. Beside nearly every paragraph is a diagram. Its left edge is the same in all of them: the system drawn outward in, from the game to the net, with the levels the paragraph is about outlined in blue. The rest draws the paragraph's mechanism.

!html(attention/d-011.html)

*Diagram 11. How to read the diagrams: the left edge is the system outward in; blue marks the levels a paragraph is about.*

## I. What was asked

Paul, 4 December, after "merge 3 4 5 in order" and "i dont want to undo. i want to progress forward". The merges were done at 08:30: three merge commits, 4da7125, 1d82591 and f45bf75, with the two defaults promotions already on main kept.
- "write a lab report. about the newest assessment. look at orrery. tell me. at this point. can we lock in a generation. and sensors. and work on improveing them."
- "Create a lab report. writeup. with explicit details how the feedback mechanisms in our neural net can adapt. how they are chosen to improve in the crucible. in fact. attention is all you need. describe a comparison of the methodologies used currently, with treadcore, neural net, and potential architectural advancements and impliementations."
- On the Welch Labs video: "Adapt it from word use to our specifc of input sensors. we want to varry the values permutations often and test."
- "Each tank gets its own world, in the criciple and gautlets and mazes, in those workds, we want to have them all parallel universes, where the turret and pillboxes are all parallel instanced, they do not share common health, but each each their own universe world health in its instance. We are speeding up learning by allowing many instances, rather than have them all compete in the same instance of shared world."

!html(attention/d-012.html)

*Diagram 12. 4 December: the merges, the read, and the three editions, in order.*

After the first edition: "next continue. more details. more graphs. describe the raining. the last report was not enough. add high level overviews. add more ELI5 description and overall goal. Describe how we can add implimentation. Start a plan about its implmentation gantt chart."

!html(attention/d-013.html)

*Diagram 13. The second request, ask by ask, and where each is answered.*

This edition adds:
- the overview above and Section II's plain words;
- Section V, the training, with five weeks of its data;
- Section XV, the build;
- Section XVI, the plan and its Gantt chart;
- eleven figures (Figs. 1–5, 7, 10, 13 and 15–17), made by the same script from the queue's own files.

Then, the same day: "i want a number of diagrams for just about every paragraph ... describe for example the real world sensor level of the input sensor, before the transformers and attention. describe the future architecture. incorporate them into the implementation unified, single brain trainingable crucible, part of the system of fleet. describe outside in ... describe the whole process of how we are adding more inputs and weights, and using the patterns of matrix math additions, we can asssume the past design by expanding the matrix ... The idea, is if a tank wants vision. it should request or know to send up vision bots. and previous context of recent inputs or output decision are correlated to current action, that would be the attention ... please write a implimentation according to the transcript offered earlier ... we can have more than one diagram per paragraph."

!html(attention/d-014.html)

*Diagram 14. The third request, ask by ask, and where each is answered.*

The third edition adds:
- a diagram beside nearly every paragraph, each with the system drawn outward in;
- Section VII, the senses at the sensor level;
- Section IX, growing the matrix, and ATTEND-plus, which keeps M0083 whole;
- Section XII, the future architecture outside in: one brain, the memory of inputs and decisions as attention's context, and recon drones as eyes a tank can ask for;
- the implementation, `tools/report/attend.py`, with its tests (Section XV, Table XII).

It changes no code in treadcore and starts nothing on the fleet. Section XVII lists what is Paul's to decide.

!html(attention/d-015.html)

*Diagram 15. This report reads treadcore and the queue, and writes only orrery's docs and tools.*

## II. The goal, in plain words

**In plain words.** treadcore is a tank game. Its computer players need drivers. Writing a good driver by hand is hard, so we breed one. Thousands of small driving brains play thousands of games each, and the best become the parents of the next batch. That breeding runs on three graphics cards, day and night, in a program called crucible. A brain sees the world through 71 numbers, its *senses*, such as how far the wall is on each of twelve lines round the tank. This report asks three things. Can we freeze one good brain and its senses as a fixed point to improve from? Can the brain learn where to look, the trick behind modern language models? And does every tank get a world of its own while it learns?

| Word | What it means here | Picture it as |
|---|---|---|
| a sense | one number the brain reads each step: the wall's nearness on one ray, the pillbox's bearing, the shells left | one of 71 gauges on a dashboard |
| the rules | the hand-written driver: steer along the route to the goal, fire when aimed | a driving instructor |
| the net, the gate | a small neural net beside the rules; it may correct them, and its gate says whether it does | a learner who can grab the wheel when sure |
| a weight, a gene | one number inside the net; it has 6,102 | one knob; the brain is its knob settings |
| a step, a run | 0.1 s of game, the brain reads and answers; a run is one game of up to 2 minutes | a frame; a match |
| a world | the arena of one run: its walls, pillboxes and their health, crates, ore | a board with its own pieces |
| a generation | 2,048 brains play 256 runs each; the best quarter have children | one season of a league |
| mutation | a child is its parent's knobs, each nudged a little at random (σ 0.03) | a copy with small typos, a few of them lucky |
| selection | only the top quarter by mean pay have children | survival of the fittest |
| an island | one GPU running its own population: calber, whitewolf, boburner | three villages breeding the same dog, swapping their best now and then |
| a segment | 100 generations, 3 to 4 hours, one job in the queue | a chapter |
| the hall of fame | the champion of every fifth generation, kept as an opponent | old rivals you must still beat |
| a milestone, the ladder | a champion that won an election; M0001 to M0083, in order | the grades of a belt in a martial art |
| the gauntlet | 24 fixed tests: mazes, pillboxes, bases, trees | an exam with the same questions every time |
| a floor | the share of a test the reigning milestone passes, which a successor must not fall below | "no grade may drop" |
| the yardstick | a fixed scripted tank that every champion duels | a tape measure that never stretches |
| se, z | how many times bigger a difference is than its noise; +2 se is about 95% sure | how loud the signal is over the static |
| attention | each step, the net decides how much each thing it senses matters now | a spotlight it points |
| a token, a head | one thing sensed, with its bearing; one question the net asks of all of them | a sticky note ("wall, 3 tiles, 30° left"); a pair of eyes with a job of its own |

*Table II. The words, and an everyday picture of each.*

!html(attention/d-016.html)

*Diagram 16. The whole system outward in, with a number for each level: the game, the fleet, an island, a segment, a generation, a run, a step, the net.*

## III. The newest assessment

**In plain words.** The newest brain to earn a milestone is M0083, on 30 November. Since then 282 challengers have been refused. The newest ones beat M0083 clearly in a straight fight, but each has forgotten two things M0083 can do: shelling a pillbox from outside the pillbox's own reach (C7), and taking ground and holding it (T3). The rules refuse any brain that loses a skill, so M0083 stays.

| What | Reading at 09:09 on 4 December (elections to 11:31) | Source |
|---|---|---|
| the world ladder | M0083 (boburner, generation 177,700), made 30 November 00:49. None since. 63 milestones came in the 23.3 days before it, 2.7 a day | `elect.tsv`, the milestone cards |
| elections | 282 in a row kept M0083: 273 in the maze home (30 November to 3 December 15:36), 9 in the NEAR home | both homes' `elect.tsv` |
| the maze home's candidates | daily mean gauntlet z −4.1 to −6.1, yardstick z about 0; head to head about 93% draws | `elect.tsv` |
| the NEAR home's candidates | yardstick z +4.35 to +6.30; head to head +27.3 to +33.4 se (win 0.54–0.56, loss 0.08–0.13); gauntlet z −11.4 to −17.7, mean share 0.77–0.81 against M0083's 0.843 | `elect.tsv` |
| the floors they miss | every one falls under C7, a pillbox from outside its ring (0.27–0.45 < 0.88), and T3, build a base (0.73–0.83 < 0.94); now and then K3, M1, M2, B1 or F3 | `elect.tsv` |
| the islands | calber, whitewolf and boburner, in the NEAR home since 16:02 on 3 December; 8 segments finished; at least 23 failed from 01:49 to 02:55 on the driver mismatch, restarted at 03:09; whitewolf's 3230 took 3 h 51 min of the 4 h limit | `plan/state.json`, the queue's events |
| a generation's time | NEAR segments, wall clock: 98 to 144 s a generation. LR 167's bench (a card shared with a segment): 160–194 s before pull request #5, 90–108 s after. The islands take it on their next segment | the queue's events; LR 167 |
| the CPU line (the game's brain, 160 senses) | 38 promotions on main; 86e4bab and 4993005 on 3 December (census +2.34 ± 1.06 and +2.64 ± 1.00); rated flat against the 6 November main, +5.5 to +5.8 from 28 November to 2 December | treadcore's log, `plan/rating.json` |
| the trials (the maze home's 12 generations) | P3's house taken in 80 runs of 96 with READY (none before); P4's in 15; P5's 68 pillboxes against 32; P1 reaches the refugees but never gets home | *Ready before the Fight* [4] |

*Table III. orrery's state, read without changing anything. The game still ships M0030 as its Gladiator (13 November).*

!html(attention/d-017.html)

*Diagram 17. Each of the 282 challengers since 30 November met the same question, and every one had lost a skill.*

!html(attention/fig-ladder.html)

*Fig. 2. The world ladder. Every milestone by the day it was made, one step each, coloured by the island that made it. It climbed in bursts, 2.7 milestones a day, until M0083. The shaded stretch is the 282 elections since, none won. Hover over a point for its generation.*

!html(attention/fig-elect.html)

*Fig. 3. Left: all 2,358 elections of the forest, maze and NEAR homes, by the candidate's head-to-head margin over the newest milestone. The 37 rows that made a milestone are blue; most of them stepped forward on the gauntlet, not head to head. The NEAR home's eight are ringed, and stand far above the rest. Right: why the 282 since M0083 were refused. A candidate may fall under several floors. C7 and T3 refused most, and every NEAR candidate fell under both.*

The GPU line has not stopped improving. The NEAR home's nets beat M0083 in duels, the thing training pays most for, by about thirty standard errors. What holds the ladder still is the floors. Every NEAR candidate has lost two skills M0083 has: taking a pillbox from outside its ring, and building a base. The floors refuse any loss. Why NEAR's senses cost those two skills is not known. The islands' task files already weight C7 and T3 up to 11 times on calber.

!html(attention/d-018.html)

*Diagram 18. M0083 against the NEAR candidates on the two files that refuse them, and on all 24; the floors are black.*

In the maze home, 38% of the candidates beat the newest milestone by more than 2 se, and only 1.3% were elected. M0083 itself was 0.4 se behind M0082 head to head. It was elected on the gauntlet, +1.48 z against a bar eased to 1.00. The floors and the gauntlet decide more than the duel does.

!html(attention/d-019.html)

*Diagram 19. From 2,303 maze-home elections to 31 milestones; M0083 itself was elected on the gauntlet, behind head to head.*

## IV. Can we lock a generation, and the senses?

**In plain words.** Yes. M0083 is already the brain everything is compared with, and the 71 senses are already as many as fit. "Locking" means writing that down. Give M0083 a fingerprint and a name, list its senses in the spec, and stop the source code from changing under the islands' feet. Then every improvement is a measured step from a fixed point.

!html(attention/d-020.html)

*Diagram 20. Locking as four tags on one file: a fingerprint, a name, its senses and its source.*

**A generation.** The elections have held M0083 against 282 candidates, so it is the reference whether we name it or not. Locking it means three things:
1. **A file with a hash, in a register.** Today a GPU champion is 23,064 bytes of bare floats. treadcore's `TCNET2` format exists, and both crucible's `read_champion` and treadcore-brain's `onenet.rs` read it, but the islands still write bare floats. `tools/nets.py` registers only the CPU's TCNET1 nets, so no M00xx appears in it.
2. **M0083 named the *anchor*.** Its gauntlet shares are already the floors. Its yardstick, its P1–P5 trials and its sense census (Section XIII) become the baseline every change is read against.
3. **A *challenger* beside it.** That is the best NEAR candidate, calber's segment 4348: generation 371,700, yardstick +5.66 z, head to head +33.4 se. It is the reference for the duel, the skill M0083 is beaten at.

!html(attention/d-021.html)

*Diagram 21. M0083's file today and locked: a TCNET2 header, a hash and a role.*

Locking does not stop training. The islands keep searching, and a successor must still clear the anchor's floors.

!html(attention/d-022.html)

*Diagram 22. The anchor is fixed; the islands keep searching; only a candidate that clears its floors succeeds.*

**The senses.** The 71 inputs cannot grow under today's design. A `static_assert` (`crucible.cu`:173) requires two nets of 48 hidden units to fit in 48 KB of shared memory. That is 6,144 floats each, and 6,102 are used. Locking them means three things:
1. The layout of Table V, by index and meaning.
2. The flags whose meanings feed it: CLEARANCE, `NEAR_RANGE` 4, READY and `ROUTE_NEAR_ONLY`.
3. `crucible.cu` pinned by a version change, brain-3. Today each segment ships the live source (orrery `tools/plans/treadcore.py`:6265, 6342). That is how READY and the route's speedup reach the islands this morning without a version change. It is also how CLEARANCE changed what the route senses report on 3 December without changing the layout.

!html(attention/d-023.html)

*Diagram 23. Two nets in 48 KB: 336 bytes spare; one more sense does not fit.*

**What stands in the way.**
1. No NEAR net has held C7 and T3.
2. The live source ships with every segment.
3. GPU nets are not registered, and the islands do not write TCNET2 (unit U4's conversion is not done).
4. "A generation" means two things. The GPU net has 71 senses and the game's CPU net has 160. They share no election until U2 to U6.
5. The islands lost a night to the driver and one segment to the 4-hour limit.

!html(attention/d-024.html)

*Diagram 24. Five blockers between today and the lock, and what removes each.*

**Two senses worth deciding before the lock.**
- Inputs 27 to 29 give the enemy's armour and the sine and cosine of its bearing at any range, through walls and trees (`crucible.cu`:945–953). The rays see the enemy only within 10 tiles, and not deep in a forest. The net has a compass to its enemy that the game's player does not.
- Crates, depots, ore and pellets are not sensed at all. They reach the net only through the route's goal.

!html(attention/d-025.html)

*Diagram 25. The rays see the enemy to 10 tiles; inputs 27-29 give its bearing through walls at any range; crates are not sensed (a sketch).*

**Recommended.** Lock M0083 as the anchor, calber 4348 as the challenger, and the 71 senses as they are, now. Improvement then goes three ways at once:
- measure what each sense is worth (Section XIII);
- win back C7 and T3 in the NEAR home;
- try the attention net on one island (Sections X, XI, XV and XVI).

!html(attention/d-026.html)

*Diagram 26. From the lock, three ways forward at once.*

## V. How the crucible trains

**In plain words.** The crucible is a breeding program. Each generation, 2,048 slightly different brains each play 256 games, every game in a world of its own. Their average scores rank them. The best quarter become parents. Each child is a copy of a parent with every one of its 6,102 knobs nudged a little at random. This repeats every two minutes on each of three graphics cards, day and night. No one tells a brain what it did right. It only learns that its score was good enough to have children. Every 100 generations the best brain is examined. If it has lost no skill and is better, on the tests or in a straight fight with the reigning milestone, it becomes the next milestone.

!html(attention/d-027.html)

*Diagram 27. Breeding, sketched: each generation ranked, the best quarter breed, and a line of descent runs through the parents.*

!html(attention/fig-loop.html)

*Fig. 4. One generation as a loop, the inner circle. Round it are the slower loops: the hall of fame every 5 generations, a segment every 100, and an election at the end of each segment. Generation times are the NEAR segments' wall clocks on 3 and 4 December.*

| Step | As built (`crucible.cu`) |
|---|---|
| the population | 2,048 nets, one CUDA block each; 256 threads a block, one run each |
| the runs | 128 duels of up to 1,200 steps, and 4 warps (128 threads) of task runs (`--task-p 0.5`): files of the gauntlet's families on training's own dice, the same file for every member's warp |
| a member's opponent | one a generation, for all its duels: 50% a scripted bot (aim 0.05–0.6, stand-off 4–9, one of six styles), 20% a ladder milestone (`--lad 0.2`), 30% the hall of fame (half the time one of its newest 16) |
| the dice | each duel's arena comes from the seed, the generation, the member and the thread; each task warp's file is the same for every member, but its dice are the member's own |
| a duel's pay | hits given − hits taken + 2 a win − 2 a loss − 1 a draw (`--draw -1`) + 0.5·aim + 1 a kill + 0.25 a pillbox taken + 0.02 a 10 s held |
| a task's pay | 3 a pass, progress along the route (−1 to 1), hits, captures, holds, kills, stages, ammunition, pellets, ore |
| a member's fitness | the mean of its 256 runs |
| the next generation | the 16 best copied as they are (and scored again); every other child has one parent drawn evenly from the best quarter (512), plus Gaussian noise of σ 0.03 on all 6,102 weights; no crossover; σ fixed (`choose` and `breed`, `crucible.cu`:2843–2860) |
| the hall of fame | the champion every 5 generations, 4,096 kept on the card |
| a segment | 100 generations, 3 to 4 hours, under a 4-hour limit; it ends with the champion played on the 24 gauntlet files (256 runs each), the yardstick and the ladder |
| the islands | three cards, each its own population; after each segment an island's newest champion goes to the others as an opponent (`--import`), and as a migrant into the population (`--migrate`, 8 copies) unless it would carry away a floor the receiver holds (20 November) |
| an election | at a segment's end, the champion against the newest milestone. It is made a milestone if it holds every gauntlet floor (a floor is the milestone's share of a file less 1/√256), reads −2 z or more on the yardstick, and steps forward: the weighed gauntlet or the yardstick over the bar, or more than 2 se ahead head to head with the gauntlet not below zero. The bar starts at 2.0 z, rises 0.25 with each milestone to 3.0, and eases 0.25 for each hour without one, to 1.0 |
| the forced election | after 3 hours without a milestone, the window's best candidate that held every floor, lost nothing on the yardstick and stepped forward on the gauntlet (z > 0) is made the next one |

*Table IV. One generation, and how a champion becomes a milestone (orrery `tools/plans/treadcore.py`: `gpu_bar`, `gpu_floor`, `gpu_force`, and the election at 4985–5020).*

This is the genetic algorithm Such et al. [18] showed can train deep nets for control: truncation selection, Gaussian mutation, an elite, and no crossover. The only signal is a run's total pay. There is no gradient, and nothing gives credit to a step, a unit or a sense.

!html(attention/d-028.html)

*Diagram 28. The crucible's operators in order; no crossover, a fixed sigma, and only the rank as credit.*

**The 24 tests** the gauntlet asks, and training's task warps rehearse, come in seven families:
- **B**, breach: the walled base.
- **C**, combat: fire in reach, the enemy behind, a pillbox from outside its ring, out of a pillbox's ring, two pillboxes one at a time, kiting alone.
- **F**, forest: into the trees, round them, the lurker.
- **K**, keep: the beacon camp, the corridors, the unravelling.
- **M**, mazes: one bar, the S, the 5, the @.
- **N**, the same mazes ending in a pillbox's reach.
- **T**, territory: take a pillbox, take the base, build a base.

!html(attention/d-029.html)

*Diagram 29. The gauntlet's 24 files in seven families; C7 and T3, the two the NEAR candidates lose, in orange.*

The NEAR candidates' C7 and T3 are two of the 24.

!html(attention/d-030.html)

*Diagram 30. C7 and T3 drawn: shell a pillbox from outside its 8-tile ring; take ground and hold it (sketches).*

**Five weeks in numbers.**

| Home | From | Built as | Generations (all islands) |
|---|---|---|---|
| duel | 28 October | 32-32-32-3, the bare arena | 521,737 |
| hybrid | 30 October | 35-32-32-4, the rules and a gate | 484,190 |
| world | 3 November | 55-48-48-4, pillboxes, ore, the depot | 96,565 |
| forest | 6 November (7 hours) | the same, with trees | 6,300 |
| maze | 6 November | 64-48-48-6, the route, arcs, memory | 247,632 |
| NEAR | 3 December 16:02 | 71-48-48-6, whiskers, the bend | 900 |
| all | 37 days | | 1,357,324 |

*The homes and the generations each played, from 9,471 segments in their `growth.tsv`.*

!html(attention/d-031.html)

*Diagram 31. The six homes on one time axis, the net's shape in each, and the generations each played.*

The maze home alone played 247,632 generations of 524,288 runs: about 130 billion runs, each in a world of its own.

!html(attention/d-032.html)

*Diagram 32. What 130 billion runs is made of.*

The ladder's 83 milestones came from boburner (40), calber (30) and whitewolf (13), in three ways:
- 35 by the election's rule, from 2,358 elections in the forest, maze and NEAR homes;
- 33 by the forced election, after three dry hours. On 15 November, M0045 to M0049 came at three-hour intervals;
- 15 before the gauntlet's elections began: M0001, and the world home's M0002 to M0015, elected head to head alone.

!html(attention/d-033.html)

*Diagram 33. The 83 milestones by how they were made and by the island that made them.*

Since M0083, 66 candidates have held every floor, but none stepped forward on the weighed gauntlet (the best read −0.29 z). So not even the forced election has had anything to elect.

!html(attention/d-034.html)

*Diagram 34. The forced election's three conditions, and how many candidates since M0083 passed each.*

!html(attention/fig-growth.html)

*Fig. 5. Five weeks of training, on one time axis. One point is an island's day: the median of its segments. A line breaks where the home changes, because a home changes what is played and paid. From top: the population's mean pay at a segment's end; the yardstick's share of duels won; pillboxes taken a run; seconds a generation. Hover over a point for its island, day and count.*

**What the curves say.**
1. **The pay is comparable only within a home.** Each home pays its own way, so the mean pay jumps at every boundary. The hybrid home's islands even disagree in sign. boburner's line ran there on an older pay.
2. **A level pay is not a stall.** In the maze home the mean pay stayed between 1.8 and 2.4 for four weeks, while the ladder climbed from M0020 to M0083 (Fig. 2). A member is paid against opponents drawn from the hall of fame and the ladder, which improve as the population does. A population that gets better against rivals that get better scores the same. That is the Red Queen of evolution [23]. So the crucible keeps fixed measures beside the pay: the yardstick, the gauntlet, and head to head against frozen milestones.
3. **The yardstick is spent.** It read 0.58 in the maze home's first days and has read 0.65 since mid-November. A scripted tank that the population beats as often as it can no longer separates candidates. The gauntlet and the ladder carry the evidence now.
4. **Pillboxes taken fell.** The maze home's runs took 0.3 pillboxes each at first, and 0.05 to 0.07 in its last week. The NEAR home's first day reads 0.15 to 0.3. Why is not known. The pay changed under the homes, and the hall's opponents learned to defend. The counter is not split by duel and task.
5. **The route made a generation five times dearer.** A generation took 1 to 2 s in the duel home and 17 to 30 s in the maze home. In the NEAR home, with CLEARANCE and the bend, it took 98 to 144 s. An island played about 3,000 maze generations a day, and the NEAR home fewer than 1,000. Pull request #5 takes 44% off on the bench. The islands take it with their next segment.

!html(attention/d-035.html)

*Diagram 35. The shapes Fig. 5 shows, small: calber's pay, yardstick and pillboxes in the maze home, and the seconds a generation by home.*

**The net adapts at three timescales, and the crucible chooses at only one of them.**
- **Within a step**, today's net adapts by its gate alone. `out[3]` is the one place where what the tank sees decides how its parts combine: the rules alone, or the rules corrected. Every other weight is fixed for the run. The 48 switches of Section VIII are the net's whole description of the moment.
- **Within a run**, it adapts by its loops: two bits of memory, the route's cache, READY's state and the watchdog's timers. Except the memory, these are the rules' loops, written by hand.
- **Across generations**, the crucible adapts the genes, and this is where a mechanism is *chosen*. A child differs from its parent in all 6,102 weights at once. It survives if the mean of its 256 runs puts it among the best 512 of 2,048. Nothing gives credit to one weight, one unit or one loop. A change to the gate's weights is judged together with the noise in the other 6,101, and on one draw of opponent.

!html(attention/d-036.html)

*Diagram 36. Three timescales of adapting; only the slowest is chosen by the crucible.*

That has a consequence for attention. In ATTEND, each kind of sense is read by one shared projection, used by every token of that kind. A weight that acts in many places each step changes the fitness more each time it mutates. Few, shared weights are what evolution selects well. This is an argument, not a measurement.

!html(attention/d-037.html)

*Diagram 37. Today each ray slot has weights of its own; in ATTEND one small matrix reads all twelve.*

**Where the training is weak.** These are the levers Sections XIII to XVI pull:
1. **One opponent for all of a member's duels.** A member that drew a weak scripted bot is scored on an easier test than one that drew a hall-of-fame net. Under truncation selection that luck is selected for (Section XIV; M5, M6).
2. **Each member plays on its own dice.** Two members are never compared on the same arenas (Section XIV).
3. **σ is fixed and nothing pulls a weight back.** The weights drift and the units saturate (Section VIII). The fix is QK-norm, a temperature gene, and a pull, with ranges set by Paul (D4).
4. **The pay is a run's total.** Credit reaches the genes only through rank. Shared weights (Section X) make each mutation count more.
5. **A floor refuses any loss.** That keeps skills safe, but a home that trades one skill for another stalls, as NEAR does (N1, N2).
6. **The route is most of a generation's time.** Pull request #5, and what is left of it in the backlog.

!html(attention/d-038.html)

*Diagram 38. Six weaknesses of today's training, and the lever for each.*

## VI. The net as it runs today

**In plain words.** Every tenth of a second the tank reads its 71 gauges. The scripted rules decide what to do, and the net looks at the gauges and the rules' answer together. Its six outputs are three corrections (turn, throttle, fire), a yes-or-no on whether to apply them, and two numbers it passes to itself for the next tenth of a second, its only memory.

!html(attention/d-039.html)

*Diagram 39. One step, 0.1 s of game, as a flow; the memories come back next step.*

!html(attention/fig-today.html)

*Fig. 6. One step of crucible's NEAR build (0.1 s): 71 senses, two layers of 48, six outputs, the gate, and the loops around it. The saturation figures are measured in Section VIII.*

The net is a multilayer perceptron with no attention, 71 → 48 → 48 → 6, with tanh after every layer (`think`, `crucible.cu`:1005–1034). That is 6,102 weights and 6,000 multiply-adds a step.

!html(attention/d-040.html)

*Diagram 40. The layers to scale, the weights between them, and the multiply-adds.*

It is *hybrid*. The scripted rules decide first, and their turn, throttle and fire are three of its inputs. The net answers with a correction for each, and a gate:
- If the gate is open (`out[3]` > 0), the tank does clamp(rules + correction).
- If it is shut, the tank does the rules alone (`crucible.cu`:1282–1311).

!html(attention/d-041.html)

*Diagram 41. The gate as a switch: closed, the net's correction joins the rules'; open, the rules play alone.*

The turn is a heading error of out·π. The throttle has no reverse. Fire needs a ready gun, no shell of its own in flight, and a shell.

| Inputs | What | Kind |
|---|---|---|
| 0–23 | 12 rays, every 30°: the nearest wall, pillar or tank (to 40 tiles), and the enemy on that ray (within sight, 10) | raw, egocentric |
| 24–31 | own speed, armour, gun ready; the enemy's armour, the sine and cosine of its bearing (at any range), its shell's nearness; a constant 1 | raw; 27–29 also unseen |
| 32–34 | the rules' turn, throttle and fire | computed: the script or the errand |
| 35–46 | 12 pillbox rays: a live pillbox not its own, on that ray | raw |
| 47–54 | the nearest live pillbox: bearing, nearness, its reload, its health, "it has you"; own shells and reload | one fixed slot |
| 55–61 | the route: the waypoint's bearing, the route's length, the goal walled off; three arcs, the share of 1.5 s it can drive left, straight and right | computed: search on a 32×32 grid |
| 62–63 | the two memories, the net's own `out[4..5]` from the step before | the loop |
| 64–70 | NEAR: five whiskers (the clear share of 4 tiles at −90° to +90°), the route's bend, the waypoint's distance | computed |

*Table V. The 71 senses (`crucible.cu`:918–1001, 1219–1288). There is no variable-size set: one enemy, one pillbox, and rays.*

!html(attention/d-042.html)

*Diagram 42. What three of the outputs become: a heading error, a forward throttle, and a shot that needs four things.*

**The feedback mechanisms around the net**, each step:
1. **Memory**: `out[4..5]` comes back next step as inputs 62–63, written even while the gate is shut.
2. **The rules' errand** steers along the route to its goal: the enemy, a pillbox (stopping in the gun's reach to shell it), or a point. Under `GUARD_FIRST`, an enemy that is seen, in reach and in a clear line is fought first.
3. **The watchdog** (ANTI_SPIN): if a net-made spin holds the tank on the spot for 1.5 s, the gate is held shut for 2 s.
4. **READY**: when the tank is low on armour or shells before a standing pillbox, and out of a fight, the route's goal becomes the depot until it is ready again.
5. **The route** is cached per tank and rebuilt only when it can have changed.

!html(attention/d-043.html)

*Diagram 43. The five loops round the net, each with its timing.*

Treadcore's `OneNetBrain` runs the same net and loops in the game. Its forward pass matches the GPU's to 2.83×10⁻⁷. It pads the NEAR inputs with zeros, and its champion "plays but does not yet fight" (SPEC-BRAIN-2).

!html(attention/d-044.html)

*Diagram 44. One net, two targets: crucible's think() and the game's, held to 2.83e-7.*

## VII. The senses, at the sensor level

**In plain words.** Before any net, there are instruments. Each tenth of a second the crucible measures the world round a tank and writes 71 numbers, each between −1 and 1. Twelve lines go out round the hull like a range-finder and report how near the first obstacle is, and whether the enemy or a pillbox is on the line. One slot reports the nearest pillbox. A map search says which way the route goes. Three imagined drives say how far the tank could go turning one way, straight, or the other. Five short whiskers feel the walls close by. The net never sees the arena; it sees these numbers. Attention changes how they are read, not what is measured.

!html(attention/d-045.html)

*Diagram 45. The instruments, before any net: five kinds of measurement, 71 numbers.*

**Rays.** Twelve rays leave the hull at its heading plus r × 30° (`sense`, `crucible.cu`:918–953). Each is cast to 40 tiles against the arena's edge, the six pillars, and, in the forest, the walls and groves. The nearest hit at t tiles becomes 1 − t/40: 1 is touching, 0 is nothing within 40. A second channel on the same ray reports the enemy, but only within 10 tiles (the game's `TANK_VISION`), and not when it stands deep in trees more than 3 tiles away (`CONCEAL_RANGE`). A third set of twelve rays, inputs 35–46, reports a live pillbox that is not the tank's own.

!html(attention/d-046.html)

*Diagram 46. Twelve rays cast from the hull; each gives three numbers: the nearest obstacle, the enemy within 10 tiles, a pillbox.*

**The tank and its enemy.** Speed over top speed, armour over 100, the gun ready (1 or 0), and a constant 1. The enemy's armour and the sine and cosine of its bearing come at any range, through walls: the compass of Section IV. Its shell's nearness is reported within 10 tiles.

!html(attention/d-047.html)

*Diagram 47. Inputs 24-31, the tank and its enemy; 28-29 come through walls, at any range.*

**The nearest pillbox, in one slot.** Of the live pillboxes not its own, only the nearest is reported: the sine and cosine of its bearing, its nearness to 40 tiles, its reload (0 when it can fire now), its health, and "it has you", which is 1 inside the pillbox's 8-tile ring with a clear line. Then the tank's own shells over 24 and its reload over 4 s (inputs 53–54).

!html(attention/d-048.html)

*Diagram 48. Only the nearest live pillbox is reported, in one slot of eight numbers.*

**The route.** The arena is cut into 32 × 32 cells of 2 tiles, and a cell is shut when a wall or a pillar covers it. When the straight line to the goal is open for the hull, that line is the route. When it is shut, a breadth-first search from the goal's cell numbers every open cell by its steps to the goal, and the waypoint lies downhill (`route_from`, `crucible.cu`:728). The field is made only when needed, and again only when the goal has left its cell and 30 steps have passed, or a wall falls. Inputs 55–58 carry the waypoint's bearing, the route's length over 40, and whether the goal is walled off.

!html(attention/d-049.html)

*Diagram 49. The route's field, worked on a 10 x 10 corner: each cell its steps to the goal, and the route downhill round two walls.*

**The arcs.** Three imagined drives of 1.5 s each, stepped every 0.25 s (`arc_free`, `crucible.cu`:880): turning one way at half the turn rate, straight, and turning the other way. Each runs at the tank's speed, or at half the top speed if the tank is slower, and reports the share of its six steps before the hull would meet a wall or a pillar. So a wall is felt 1.5 s ahead.

!html(attention/d-050.html)

*Diagram 50. The three arcs: imagined drives of 1.5 s; the steps after a wall is met are orange (a sketch).*

**The whiskers and the bend (NEAR).** Five whiskers at −90°, −45°, 0°, 45° and 90° from the heading are sampled every half tile out to 4 tiles, and each reports its clear share (`crucible.cu`:1248–1260). The bend is the route searched again from the waypoint, and the turn between the two legs (−1 to 1 is −π to π). The waypoint's distance over 40 completes the seven.

!html(attention/d-051.html)

*Diagram 51. Five whiskers feel to 4 tiles; each reports its clear share (a sketch against one wall).*

**How often.** Rays, the tank's state and the memory are read every step (0.1 s). The waypoint, arcs and whiskers are read every third step (`NAV_SENSE` 3). The route's field is rebuilt at most every 30 steps, or when a wall falls.

!html(attention/d-052.html)

*Diagram 52. How often each sense is measured, over three seconds.*

**In the game.** treadcore-brain computes the same senses from the game's `Observation` and map (`onenet_senses.rs`, `onenet_route.rs`, unit U2). Fixtures that hold them to crucible's to 1e-5 are not yet written for every sense (the backlog's U2).

!html(attention/d-053.html)

*Diagram 53. The same senses on both sides; the fixtures that will hold them equal are not yet all written.*

## VIII. What the net does with its senses

**In plain words.** A neuron in this net can act like a dimmer, anywhere from off to on, or like a light switch, only off or on. We looked inside M0083 while it played. Almost all its neurons were switches, and older generations were less so. Its memory is just two switches, so four states. The sizes of its knobs grew the way random nudging alone would grow them, so they cannot tell us which gauges it relies on. To find that out, we must cover a gauge and watch what happens.

!html(attention/d-054.html)

*Diagram 54. The tanh: a dimmer near zero, a switch past 2.65; where M0020's and M0083's sums sit.*

Five measurements, all from files on the Mac.

**The hidden units are switches.** Trial 0028 traced the maze home's twelve generations on P4 (the siege), 8 runs each. This edition recomputes every one through its own weights at every fifth step (`trace_stats`).

!html(attention/d-055.html)

*Diagram 55. How the switches were measured: recomputed from the trace through each generation's own weights.*

At those steps, 97.5% of M0083's first-layer units and 98.5% of its second-layer units sat beyond ±0.99, over 1,292 steps. M0020, of 6 November, read 93.4% and 96.2%. The median size of a first-layer sum before the tanh is 66 for M0083 and 26 for M0020. A unit reads ±0.99 once its sum passes 2.65, so M0083's sums are 25 times past the point where a unit becomes a switch.

!html(attention/d-056.html)

*Diagram 56. One recorded step: M0020's and M0083's 48 first-layer units.*

On M0083's first run, every step, an average of 1.06 first-layer units changed sign (693 steps). The net works as a threshold net: 48 yes-or-no answers, of which about one changes each tenth of a second.

!html(attention/d-057.html)

*Diagram 57. M0083's first layer over its first steps of run 0: about one unit changes sign a step (measured).*

The gate is open in 42% of M0083's steps, 91% of M0081's and 10% of M0020's. How much the net steers has changed more between generations than how switch-like it is.

!html(attention/d-058.html)

*Diagram 58. How often the gate opens, generation by generation.*

!html(attention/fig-switch.html)

*Fig. 7. Left: each generation of trial 0028, the share of each hidden layer's units at ±1. Every generation since M0031 has been above 96%. Right: where the first-layer sums fall before the tanh, for M0020 (grey) and M0083 (blue). Past the dashed line a unit is a switch. Hover for the gate's share.*

The check that this is the net that played: the memory it computes at each step equals the memory the trace recorded as the next step's input, to 7×10⁻⁶ over 2,147 steps.

!html(attention/d-059.html)

*Diagram 59. The check: each step's memory output equals the next step's recorded memory input.*

**The memory is two bits.** Inputs 62 and 63 sat at ±1 in 98.6% of 6,447 steps, and all four of their sign patterns occur.

!html(attention/d-060.html)

*Diagram 60. M0083's two memories over 6,447 steps: four states, one of them nearly always.*

!html(attention/fig-senses.html)

*Fig. 8. Each of M0083's 64 inputs: the norm of the 48 first-layer weights that read it (blue), and M0025's (grey), the first net with all 64. Hover for each input. NEAR's 7 came after M0083, which is widened with zeros for them.*

**Every sense's weights are about the same size.** Inside each group the bars are nearly level. Rays, body and rules run about 90 to 135, the world 60 to 85, and route, arcs and memory 45 to 65. The last three groups started at zero at M0025 (7 November).

!html(attention/d-061.html)

*Diagram 61. M0083's weights by group: within a group nearly level.*

!html(attention/fig-drift.html)

*Fig. 9. Each group's norm per input at every milestone, M0001 to M0083, by the day it was made (one scale). All seven rise together. The early teeth are milestones of different islands' lines, made hours apart.*

**They grew as mutation alone would grow them.** Mutation adds Gaussian noise of σ 0.03 to every weight of every child, and nothing pulls a weight back. A weight on a child's line of descent therefore wanders as σ√k after k mutations.

!html(attention/d-062.html)

*Diagram 62. What mutation alone does to a weight: a random walk inside sigma times the root of k (simulated).*

The route, arc and memory columns started at zero on 7 November. By 30 November they stood at 8.1 to 8.8 per weight. Twenty-three days at about 30 s a generation is some 66,000 generations on one island, and σ√66,000 is 7.7. Fig. 5's maze home ran 17 to 30 s a generation, and each island played about 80,000 there. The parent links do not give an exact count, because a line crosses islands and an elite skips its mutation. So this is the order of the thing, not a fit.

!html(attention/d-063.html)

*Diagram 63. The prediction of the random walk against the measured size of the columns that began at zero.*

The second sign is between milestones. Since M0050, every group has moved by nearly the same amount per weight (the cards' `moved`; M0083 against M0082, 3.56 to 3.84 in every group). Over the 64 milestones with 64 inputs, the median spread between groups is 16%. Selection decides which way a weight goes, but mutation sets how far, and the norms carry only the second. Drifting weights make larger sums, and larger sums make switches. Fig. 7's rise from M0020 to M0083 is the same drift seen from inside.

!html(attention/d-064.html)

*Diagram 64. M0083 against M0082: every group moved alike.*

So nothing in the weights' sizes says which senses M0083 uses. Section XIII measures it the way that can: take a sense away and read what is lost.

!html(attention/d-065.html)

*Diagram 65. How a sense's worth is measured: by taking it away on the same dice.*

The same finding constrains attention. A dot product of drifting weights grows without bound, and a softmax of large numbers picks one thing and ignores the rest. In an evolved attention net, how sharply a head looks must be a gene of its own, with its keys and queries normalised [12] (Section X).

!html(attention/d-066.html)

*Diagram 66. The same five scores, scaled as drift scales them: the softmax hardens.*

## IX. Growing the matrix: how inputs and weights were added

**In plain words.** The brain has grown four times since October, and each time it lost nothing. The trick is plain arithmetic. A net's first layer is a grid of numbers, one row for each hidden unit and one column for each sense. A new sense is a new column, and if every number in that column starts at zero, the new sense is multiplied by zero and the net answers exactly as it did. Evolution then grows the column if the sense helps. Attention can be added the same way: keep today's grid whole, add columns for the heads' readings, and start them at zero.

!html(attention/d-067.html)

*Diagram 67. A sense is a column: added at zero, grown by selection.*

**A sense is a column.** The first layer computes h = tanh(W₁x + b₁), with W₁ a matrix of 48 rows, one for each hidden unit, and one column for each input. A new input j adds a column W₁[·, j]. At zero, x_j is multiplied by zero in every row, every sum is unchanged, and so is every answer. Crucible's `widen` does exactly this when an older champion is read into a wider build (`read_champion`, `crucible.cu`:3014), and so does `montage.py`'s copy of it.

!html(attention/d-068.html)

*Diagram 68. Why a zero column changes nothing.*

**New units and outputs, too.** A new hidden unit is a new row of W₁ and a new column of W₂, all zero, so its output is tanh(0) = 0 and nothing reads it. A new output is a new row of W₃. The hybrid's gate began with its bias at −0.5, shut, so the rules played as before. The memories' outputs come back as inputs whose columns are zero.

!html(attention/d-069.html)

*Diagram 69. New hidden units and outputs, added at zero.*

**Five shapes, one line.**
- The duel's net: 32 senses, 32 units, 3 outputs, 2,211 weights.
- The hybrid's: +3 senses (the rules') and +1 output (the gate), 2,340 weights.
- The world's: +20 senses, and 48 units, 5,236 weights.
- The maze's: +9 senses (the route, the arcs, the memories) and +2 outputs (the memories), 5,766 weights.
- NEAR's: +7 senses, 6,102 weights.

!html(attention/d-070.html)

*Diagram 70. The five shapes the line has had; each holds the last.*

M0001 of 30 October still plays in the NEAR build, widened, as the ladder's oldest rung.

!html(attention/d-071.html)

*Diagram 71. M0001, widened, still plays in today's build.*

**Attention is the next block of columns.** ATTEND-plus keeps M0083's W₁ whole, 48 × 71, and appends 32 columns, at zero, that read the four heads. The attention genes feed only those columns: the kinds' projections and embeddings, the heads' queries, the temperatures, and the matrix that writes a decision into memory, 660 genes in all. So generation 0 is M0083, bit for bit. `attend.py` shows it on all twelve generations of trial 0028: over 14,299 steps, not one output differs in a single bit (Table XII).

!html(attention/d-072.html)

*Diagram 72. ATTEND-plus: M0083's matrix kept whole, 32 columns for the heads at zero; proven bit for bit.*

**What keeping the past costs.** ATTEND-plus is 8,298 genes. A learner of that size beside an MLP milestone needs 57,600 bytes, more than the 48 KB a Pascal card gives a block, and all three islands are Pascal: a GTX 1080 Ti, a 1080 and a 1070 Ti. So the learner stays in shared memory (33,192 bytes), and the opponent is read from global memory through the read-only cache (`__ldg`), where every thread of a warp reads the same address. What that costs a generation is A6's measurement.

!html(attention/d-073.html)

*Diagram 73. The shared memory each pairing needs; ATTEND-plus fits with the opponent read from global memory.*

**Then prune.** When the heads carry the load, the census on ATTEND-plus (E1) says which slot columns no longer matter. Those are set to zero: the widening run backwards, with the census as its guard. When all 60 columns of the slot senses can go, the net is lean ATTEND, 5,418 genes, and both nets fit in shared memory again.

!html(attention/d-074.html)

*Diagram 74. Pruning: the census says which slot columns attention made redundant; lean ATTEND when all can go.*

## X. Attention, in a tank's terms

**In plain words.** Today's net gives each gauge a fixed importance. A pillbox ray counts the same whether the tank is fleeing, repairing or attacking. Attention lets the net point a spotlight. Each tenth of a second it asks a few questions, such as "where is the danger?" or "which way is the route?". It weighs every thing it senses by how well that thing answers, and reads mostly the ones that answer best. The questions are learned. Where the spotlight falls is decided fresh every step by what the tank sees. Language models use the same trick to decide which earlier words matter for the next one.

!html(attention/d-075.html)

*Diagram 75. A fixed importance against one chosen each step (a sketch).*

!html(attention/fig-look.html)

*Fig. 10. A sketch of the idea, not a measurement. ATTEND is not built, so no head has learned anything yet. Left: one scene and the things the tank would sense in it. Right: four heads' weights over the 31 tokens, darker for more. The names are guesses of what heads might come to do.*

The video [3] explains attention for words. Table VI carries each step over to a tank's senses.

| In the video (words) | For the tank (senses) |
|---|---|
| a token: a word fragment | a thing sensed: a ray, a whisker, an arc, the enemy, the nearest pillbox, the waypoint, a moment remembered |
| the embedding, 768 numbers | a token's features (1 to 6 numbers), projected to a latent of 8, one projection a kind |
| position | bearing: every token has one, relative to the hull (the enemy's and the pillbox's are inputs already; a ray's is its slot × 30°) |
| queries and keys; their dot products | the tank's own state (11 numbers: armour, shells, the rules' three, the memories, …) makes each head's query; each token is a key |
| the 9×9 attention pattern, masked to its lower triangle | one row: one tank asking about 31 tokens. The video's KV-cache insight, that only the newest row is needed, is the whole of our case |
| the mask: no peeking at the next word | a sight mask: a token the tank cannot sense (an enemy beyond 10 tiles or deep in trees, a pillbox that is not there) gets a score of −∞ |
| ÷√d and the softmax | a temperature a head, as a gene in a range, over normalised queries and keys, so drift (Section VIII) cannot harden it into an argmax |
| the values, summed by the pattern | what a head reads: Σ_j a_hj c_j, 8 numbers |
| heads that specialise (modifiers, repeats) | heads free to specialise: one might track threats, one the way, one the resupply. Whether they do is for the crucible to find |
| W_O over the stacked heads | the first layer's columns, which read the four heads' 32 numbers |
| the KV cache | memory: the last 8 summaries, one each 0.5 s, kept as tokens: 4 s of past |
| multi-query, grouped-query | one key and value projection shared by every head |
| multi-head latent attention, with absorption | one 8-number latent a token, shared by every head; each head's key up-projection folded into its query, and each value up-projection into the first layer |
| RoPE, rotary positions (the video's note 5) [21] | rotation by bearing: each pair of a latent turned by θ_j, 2θ_j, 3θ_j or 4θ_j, so a query can mean "something 30° to my left" |

*Table VI. The video's attention carried over to the tank.*

!html(attention/d-076.html)

*Diagram 76. Words attend to the words before them; a tank attends to the things round it.*

**The weights come from the data.** The video's phrase for the step that matters is "a neural network where the weights are controlled by the data itself". Today's net weighs a pillbox ray the same whether the tank is fleeing, mending or sieging. The gate alone switches on the situation. Under attention, a head's weights over its tokens are recomputed every step from what the tank sees and what it is: a_hj = softmax_j(t_h q̂_h · ĉ_j). This is the within-step feedback the MLP lacks. The genes decide what a query and a key mean. The scene decides, each tenth of a second, where the tank looks.

!html(attention/d-077.html)

*Diagram 77. What the genes set and what the scene sets: the attention weights are made each step from the data.*

**Why the latent, for us.** DeepSeek compressed keys and values into a shared latent to shrink the KV cache. The cache's memory reads were their bottleneck: 4 MB a token for DeepSeek-R1, 70 KB with MLA. Our context is short (31 tokens), and the cache is small either way (Fig. 11). Crucible's bottleneck is the 48 KB of shared memory that holds a member's weights and its opponent's, read by all 256 threads every step. The latent serves that budget:
- every head reads one shared latent of 8 per token;
- each kind of sense has one projection, however many tokens it has;
- the up-projections cost nothing, because they are absorbed.

!html(attention/d-078.html)

*Diagram 78. Two bottlenecks: DeepSeek's cache reads, and crucible's 48 KB that 256 threads read each step.*

**Absorption is free under evolution.** DeepSeek trains the factors and multiplies them once after training. The score is q_h·(U_h c_j) = (U_hᵀ q_h)·c_j, so U_hᵀ Q_h is stored as one matrix. Crucible has no gradient, so it never needs the factors. It evolves the absorbed matrix A_h = U_hᵀ Q_h directly, and the first layer's columns stand for W_O·U_v. What DeepSeek saves at inference, a neuroevolved net saves from the start.

!html(attention/d-079.html)

*Diagram 79. DeepSeek multiplies its factors once after training; crucible never has factors.*

## XI. The designs compared

**In plain words.** There are several ways to build attention, and the question is which fits on the graphics card. Two brains, a learner and its opponent, must sit together in a 48 KB scratchpad that every game thread reads. Ordinary attention needs too many knobs. DeepSeek's compressed version needs fewer than today's net.

!html(attention/d-080.html)

*Diagram 80. Two nets of each design in the 48 KB box.*

!html(attention/fig-cost.html)

*Fig. 11. Each design for the same 71 senses: weights (against the 6,144 that fit beside a second net), multiply-adds a step, and floats kept a tank. Counted from the shapes, not timed. The latent design includes its normalised queries and keys.*

| Design | Order of senses | Weights on data | Memory | Fits 48 KB | Evolved before |
|---|---|---|---|---|---|
| today: the MLP, fixed slots | fixed: a slot is a meaning | the gate only | 2 floats (2 bits, Section VIII) | yes, 6,102 | this crucible |
| Deep Sets [5]: one shared reader, summed | any order | no | none | yes | — |
| multi-head attention [1] | any order | yes | 512 floats | no, 7,478 | self-attention, yes [8] |
| multi-query [6] / grouped-query [7] | any order | yes | 128 floats | no, 6,470 | — |
| **latent, absorbed (MLA [2]), proposed** | any order | yes | 64 floats | **yes, 5,370** | its parts, yes [8], [9] |
| Perceiver [10]: a few latents read the inputs | any order | yes | in its latents | not counted | — |
| AttentionNeuron [9]: a neuron a sensor | inputs may be shuffled mid-run | yes | in its latents | not counted | evolution strategies, on some tasks |
| relational and entity nets [11], [13] | any order | yes | recurrent | far larger | gradient |
| gated transformer memory [14] | any order | yes | long | far larger | gradient |

*Table VII. The methods, today's and the candidates. "Evolved before" means trained without gradients in the work cited.*

Tang, Nguyen and Ha [8] evolved a self-attention agent with CMA-ES. Its attention chose which few patches of the screen to look at, and the bottleneck made it small enough to evolve. Tang and Ha [9] gave each sensor input its own copy of a shared neuron and joined them by attention, so the input order could be shuffled during an episode without harm. Both are close to what is proposed here: few weights, shared readers, attention as the bottleneck.

!html(attention/d-081.html)

*Diagram 81. The two evolved attention agents closest to ATTEND.*

**The proposed net, ATTEND.** These are the equations behind Fig. 12. Every weight is a gene under Table IV's mutation, with no new machinery.

1. **Tokens.** A token j of kind κ has features x_j and bearing θ_j: c_j = R(θ_j)(P_κ x_j + e_κ). P_κ is 8 × f_κ, e_κ is 8, and R turns the latent's four pairs by θ, 2θ, 3θ and 4θ. There are six kinds: the ray, with 3 features (wall, enemy, pillbox); the whisker; the arc; the enemy (4); the pillbox (6); and the waypoint (6).
2. **Memory.** Every 5 steps, the mean of the heads' reads is pushed into a ring of 8, kept as tokens of a seventh kind, turned by their age.
3. **Queries.** Head h: q_h = A_h s + a_h, where s is the tank's 11 own values and A_h is 8 × 11 (absorbed).
4. **Attention.** a_hj = softmax_j(t_h q̂_h · ĉ_j) over the 23 sensed tokens and the 8 remembered ones. The hat means unit length. A token not sensed is masked. t_h is a temperature gene, one a head.
5. **Reads.** z_h = Σ_j a_hj c_j.
6. **The tail** is today's. h₁ = tanh(W₁[s; z₁; …; z₄] + b₁), with W₁ 48 × 43, then 48, then 6 outputs: turn, throttle and fire corrections, the gate, and two memories.

!html(attention/d-082.html)

*Diagram 82. ATTEND's step as a pipeline, with each stage's shape.*

!html(attention/fig-attend.html)

*Fig. 12. ATTEND: 31 tokens a step, an 8-number latent each, a query a head from the tank itself, and today's tail.*

What it changes:
- **A ray's lesson is every ray's.** One projection reads all twelve. Today 24 ray inputs have 1,152 first-layer weights, each slot learning its own copy of "a wall ahead".
- **The order of the tokens cannot matter**, because the softmax sums over them. A rotation of the ray slots is a test the MLP must fail and ATTEND cannot (Section XIII).
- **A new sense is a new kind of token.** Crates with 4 features cost 40 weights, not 4 × 48 = 192. The ceiling that froze the senses at 71 lifts by some 770 weights.
- **It costs about 8,200 multiply-adds a step**, against 6,000. The net's share of a generation's time has never been timed. The bound from LR 167 is that net and world together are at most 55% of it, and the route at least 45%.

!html(attention/d-083.html)

*Diagram 83. Two of the changes in weights: the ray reader, and the cost of a new sense.*

## XII. The future architecture, outside in

**In plain words.** Zoom out first. The fleet is one Mac that plans and three graphics cards that breed, with CPU machines that test the game's own brain; the game uses whatever brain wins. The future is one brain for all of it: one list of senses, one file, one election. Then zoom in. Inside that brain, attention looks at what the tank senses now, at what it saw and did in the last four seconds, and at what its drones can see. A tank that cannot see far enough can learn to send up a recon drone, because a drone's view is just more tokens.

!html(attention/d-084.html)

*Diagram 84. The future architecture, outside in: the fleet, one brain, the homes, inside the brain, the heads.*

**The fleet, and who does what.** orrery on the Mac plans the work, keeps the queue, holds the elections and makes the films. The three islands each run one crucible home, 100 generations a segment. The CPU lanes run treadcore's census and trainer on the game itself. The game ships the elected brain.

!html(attention/d-085.html)

*Diagram 85. The fleet and its parts: who plans, who trains, who tests, and where a milestone goes.*

**One brain.** The one-net plan (`docs/one-net-plan.md`, U0–U6) makes the GPU's line and the CPU's line one:
- one spec lists the senses and actions as data;
- one file, `TCNET2`, carries any shape, and ATTEND's would be spec 2;
- two targets, CUDA and Rust, are held to each other by fixtures;
- one election reads every candidate on both yardsticks.

!html(attention/d-086.html)

*Diagram 86. One spec, one file, one election, two targets held equal by fixtures: one line.*

ATTEND enters that plan as a shape: the same senses, the same outputs, a different middle.

!html(attention/d-087.html)

*Diagram 87. ATTEND as a shape: the same senses and outputs, a different middle.*

**The homes.** During the trial, two islands keep training the NEAR home's MLP, and one trains ATTEND-plus from M0083. If ATTEND wins at the gate, the homes turn over one at a time, and pruning brings ATTEND-plus down to the lean form (Section IX).

!html(attention/d-088.html)

*Diagram 88. The homes during the trial, after the gate, and after pruning.*

**Inside the brain.** Each step, three sources of tokens meet in four heads:
- the senses now: 23 tokens from the 71 inputs, each turned by its bearing;
- the recent past: 8 remembered moments, each turned by its age;
- the drone's eyes: a token for each thing a recon drone sees, when one is up.

!html(attention/d-089.html)

*Diagram 89. Three sources of tokens, four heads, today's tail.*

The heads' 32 numbers join the tank's own 11 values (in ATTEND-plus, all 71 inputs) in today's tail. The tail answers with the 6 outputs, and with recon a seventh.

!html(attention/d-090.html)

*Diagram 90. What the tail reads in each form.*

**The past as context: the KV cache.** Paul: "previous context of recent inputs or output decision are correlated to current action, that would be the attention." Every 0.5 s the moment is compressed into one latent of 8: the heads' mean read, plus a learned matrix times the decision the tank has just made (turn, throttle, fire, gate, and the memories). Eight moments are kept, newest first, which is 4 s of past, each turned by its age. Each head scores the remembered moments beside the senses, so a decision taken a second ago, and what was seen then, can steer the decision now. This is the decoder's KV cache in the video [3], at a tank's scale: a transformer reads its cache of past tokens, and a tank reads its cache of past moments.

!html(attention/d-091.html)

*Diagram 91. The cache of moments: one latent every 0.5 s, holding the reads and the decision; the eight newest attended to now.*

**Why the latent matters here.** The transcript's point is that the cache is what costs: every new token reads every cached key and value. A tank's cache is read every step by the 256 runs of a block. Kept as multi-head keys and values, 8 moments cost 512 floats a tank and 512 KB a block. As MLA latents they cost 64 floats a tank and 64 KB a block, 8 times less. DeepSeek's ratio, on a far larger model, was 57. The keys' and values' up-projections are absorbed into the heads' queries and the tail's columns, as they are for the senses.

!html(attention/d-092.html)

*Diagram 92. The cache a block keeps, by design: the latent is 8 times smaller than multi-head keys and values.*

**Why the turn keeps absorption exact.** DeepSeek could not absorb its keys' up-projection with RoPE in place. The rotation depends on where the query sits in the sequence, and it falls between the two matrices, so DeepSeek added separate, decoupled dimensions for position. A tank's query always sits at bearing 0 and age 0, because it is the tank, now. So the turn can act on the cached latent itself, and the absorbed product stays one fixed matrix. `attend.py` tests both facts: two turns compose into one, and the absorbed score equals the factored one to 10⁻¹⁴.

!html(attention/d-093.html)

*Diagram 93. Why DeepSeek needed decoupled RoPE and a tank does not.*

**Vision bots.** Paul: "if a tank wants vision. it should request or know to send up vision bots." The game already has them:
- A recon drone ("toothpick", `DroneKind::Recon`) flies at 5 tiles a second for 150 s and sees 20 tiles, twice a tank's 10, within 40 tiles of its link (`rules.rs`:93–106).
- A tank's bay restocks from the depot, and the game's own commander already sends a drone to orbit over a point (`commander.rs`:3494).
- An indirect shot at a spotted target lands within 0.6 tiles; at a blind one, within 4.

!html(attention/d-094.html)

*Diagram 94. The recon drone: 20 tiles of sight against the tank's 10; what it sees comes back as tokens (a sketch).*

The design:
1. A seventh output, "send eyes up". When it opens, a drone is in the bay and none is up, the tank launches one to orbit over its route's goal.
2. What the drone sees comes in as recon tokens: the enemies and pillboxes within its 20 tiles, each with its bearing from the tank, its nearness, its health and the sighting's age.
3. No slot is added, because attention reads any number of tokens. The cost is 105 genes (5,523 against 5,418).
4. Crucible's world has no drones today. A recon there must follow treadcore's rules (U3's parity), so this comes after the gate (W4, W5).

!html(attention/d-095.html)

*Diagram 95. Sending eyes up, as a sequence: from the seventh output to recon tokens a step later.*

**Participation.** Each piece, by repository and machine:
- `crucible.cu`, on the islands: the tokens, the heads, the cache, two shapes, and later the drone.
- treadcore-brain, on the CPU lanes and in the game: the Rust twin and the drone's command.
- orrery, on the Mac: the home, the elections, the films, and `attend.py` as the answer key.
- Paul: the ranges, the island and the gate.

!html(attention/d-096.html)

*Diagram 96. Who builds what: crucible, treadcore-brain, orrery and Paul.*

## XIII. Senses varied often, and tested

**In plain words.** To learn which gauges matter, cover one and watch the score. To learn how sure the brain is of a gauge, make it lie a little and see when the brain starts to fail. To learn whether the brain understands directions or has only memorised the positions of the gauges, rotate them and see whether it still drives. Each test runs the same games with and without the change, so luck cancels out.

!html(attention/d-097.html)

*Diagram 97. The three kinds of test: cover a gauge, make it lie, turn the gauges.*

"We want to vary the values, permutations often and test." Every test below reads the locked anchor on the gauntlet and P1–P5. Each variant and the anchor play on the same dice, run for run. A difference is reported with its standard error, as the census does. E1 to E4 do not train. They run on one island between segments, never during one: the night of 3 December showed what sharing a card with a segment costs.

!html(attention/d-098.html)

*Diagram 98. The paired design: each variant on the anchor's own dice, run for run; on the bench, between segments.*

!html(attention/fig-perm.html)

*Fig. 13. E3 in a picture: the twelve ray slots as the net reads them, as they are, turned by 30°, mirrored and shuffled. Each cell is shaded by the wall's nearness on the ray it holds. Today's net reads slot k with weights of its own. ATTEND reads each ray as a token with its bearing.*

| Test | What is varied | What it answers |
|---|---|---|
| E1, the sense census | each group, then each input: zeroed; held at its mean over a trace; frozen 1 s stale | what M0083 uses; Section VIII shows that the weights cannot say |
| E2, values | noise, scale and offset a group, within ranges Paul sets; a delay of k steps; sight 10 → 8 or 12; NEAR's 4 tiles → 3 or 5 | how far each sense can be wrong before the anchor fails; which ranges matter |
| E3, permutations | the ray slots turned by 30°·k; left and right mirrored (rays r and 12 − r, whiskers, arcs, sines negated) on mirrored maps; the slots shuffled | prediction, written before the test: the MLP fails a turn and a shuffle, and passes a mirror only if it learned symmetry; ATTEND passes all three by construction |
| E4, new senses | crates, depots and ore as tokens; the enemy's compass (27–29) masked by sight | what a sense is worth, by adding it |
| E5, in training | E2's values and E3's permutations drawn afresh in every run [15] | a net that cannot lean on one layout or one calibration |

*Table VIII. The tests, in order. E1 to E3, and E4's compass, need nothing built but a switch on the inputs (M1). E4's new senses and E5 need ATTEND, because the MLP has no room for another sense.*

### The first census, read on 4 December

**In plain words.** We covered one group of gauges at a time and watched the anchor play the whole gauntlet again, on the very same dice. The bars below are how much of its score it lost each time. Its body gauges, its two memories and its rays matter most. The whiskers cost nothing, as they should: M0083 was made before they existed, so its weights on them are zero.

The census build came first (M1, treadcore PR #7). It was run with no switch, and it gave the training build's answers on all 24 files, 256 runs each, on boburner. Only then were the twelve variants read. Each played the anchor's own 6,144 runs (24 files × 256), so the standard errors are small: 0.002 to 0.006 of the mean share.

!html(attention/fig-census.html)

*Fig. 14. E1's first read, from the bench's census-anchor-1 on boburner. Each bar is the mean share of the gauntlet M0083 loses with one group of its senses taken away. The whisker is two standard errors, paired run for run. Beside each bar are the files that lose the most runs. The compass rows are in their own colour; the grey rows are the control. Hover over a bar for its numbers.*

What it says, and what it does not:

1. **The body group (24–31) holds more than the body.** It includes the enemy's compass (27–29) and the constant 1 (31), which acts as the first layer's second bias. Its 0.34 is therefore not the body's alone. The second census zeroes 24–26 and 30 apart.
2. **The compass is used mostly out of sight.** Masked whenever the enemy cannot be seen, it costs 0.083; zeroed outright, 0.093. This is the test D2 asked for before the compass changes: M0083 leans on a bearing given through walls at any range. Taking it away costs a tenth of the score. Keeping it means the line goes on learning to hunt by it.
3. **T3, build a base, breaks under almost any change.** Seven of the groups each cost it 255 runs of 256. The anchor's base-building is a brittle sequence, not a skill tied to one sense. N2's floors and ATTEND's trial should both read T3 with that in mind.
4. **The memories matter as much as the rays.** Zeroing the two numbers the net writes for itself (62–63) costs 0.18, mostly on T2, T3 and M3: the tasks with more than one stage. ATTEND's cache of moments is the same idea, given room.

### The second census, and the challenger's (E3 and N1)

**In plain words.** Two more tests, the same afternoon. First, the anchor's twelve rays were turned, shuffled, flipped left for right, or made a second late. It lost every time, as we predicted it would, because each ray has its own weights. Second, the same gauges were covered on the challenger, a tank from the NEAR line, which fails two tests the anchor passes. Covering its new gauges did not help it. So those gauges are not why it fails.

!html(attention/fig-census-e3.html)

*Fig. 15. E3's first read and the body group split (the bench's census-anchor-2 on boburner; the acceptance again 24 of 24). A turn moves each ray's reading to the slot 30° or 90° round; a shuffle mixes the slots; a mirror flips every left-right sense, then flips the net's turn back; late is ten steps behind. Hover over a bar for its numbers.*

1. **The prediction held for the turn and the shuffle.** Table VIII said, before the test, that the MLP fails a turn and a shuffle. It loses 0.064 with the rays turned 30°, 0.104 at 90°, and 0.075 shuffled. Each slot has its own 48 weights, so a ray read in another slot is read as something else.
2. **The mirror is nearly passed.** The switch flips every left-right sense together: the rays, the pillbox rays, every bearing's sine, the rules' turn, the arcs, the whiskers and the bend. A net that learned the world's symmetry would play exactly as itself. M0083 loses 0.044, and all 256 lost runs are on one file, B1, breaching the walled base. Everywhere else it has learned left as right.
3. **The body group splits.** Its own speed, armour and gun (24–26) cost 0.216 of the group's 0.337; the compass 0.093; the enemy shell's nearness (30) changed no run at all.
4. **A second late costs less than a slot moved.** The rays ten steps stale cost 0.038; the route 0.030.

!html(attention/fig-census-n1.html)

*Fig. 16. N1: the same groups taken from the anchor and from the challenger (the bench's census-challenger-1, acceptance 24 of 24), and each net's own share on the two files the NEAR home fails.*

5. **NEAR's senses are not what costs C7 and T3.** The challenger holds C7 in 0.37 of its runs against the anchor's 0.93, and T3 in 0.79 against 1.00. Taking its whiskers away loses it 29 more C7 runs, and its route's bend and the waypoint's distance (69–70) a few more. So removing NEAR's senses does not win the floors back. N2 should go after them with task weights or a curriculum, not by taking senses away.
6. **The challenger leans on no single group as the anchor does.** Every loss but the arcs' is smaller: its own body 0.061 against 0.216, its memory 0.042 against 0.183. Its arcs (0.124) matter most, the three numbers that say how far it can drive turning each way.

### E2: how wrong each sense may be (five benches, 4 December evening)

**In plain words.** We fed the anchor readings that were a little wrong, one group of gauges at a time. A reading could be shaky (noise), too big or too small (scale), shifted (offset), or late (stale). The anchor tolerates almost none of it. Only the smallest shake passes, and only on four groups. Readings that are too big or too small hurt the most. As in every test so far, the two hard files, T3 and C7, are where it fails.

The ranges are Paul's (D4, "moderate", 4 December):
- noise of sd 0.05, 0.1 and 0.3;
- scale 0.5 and 1.5;
- offset ±0.2;
- a delay of 1, 3 and 10 steps (0.1 to 1 s).

Each of the ten groups was given each of the ten errors: 100 variants in five benches (e2-1 to e2-5), each played through the 24 gauntlet files, 256 runs a file, on the anchor's own dice (seed 20261204). Each bench's acceptance, the census build with no switch against the training build, passed 24 of 24 files.
- The loss is the drop in the mean pass share against the unaltered anchor, ± its paired standard error.
- An error is **tolerated** if its loss lies within 2 se of zero.
- e2-3, the shell's nearness (30) and the rules' three (32–34), ran last, on calber at 18:58, when Paul brought it back.

| Group (inputs) | Tolerated | The smallest loss | The largest loss |
|---|---|---|---|
| rays (0–23) | none; a step late +0.0026 ± 0.0013 is on the line (z 2.0) | late 3 steps, +0.0117 ± 0.0018 | scale 0.5, +0.1465 ± 0.0046 |
| pillbox rays (35–46) | none | scale 1.5, +0.0046 ± 0.0011 | offset +0.2, +0.1079 ± 0.0041 |
| own speed, armour, gun (24–26) | noise 0.05 (−0.0003 ± 0.0010) | late 1 step, +0.0015 ± 0.0007 | scale 1.5, +0.1623 ± 0.0048 |
| the enemy's compass (27–29) | noise 0.05 (−0.0005 ± 0.0010) | noise 0.1, +0.0189 ± 0.0020 | scale 1.5, +0.0858 ± 0.0037 |
| slot (47–54) | none | late 1 step, +0.0107 ± 0.0016 | scale 1.5, +0.1725 ± 0.0049 |
| route (55–58) | noise 0.05 (−0.0007 ± 0.0009) | noise 0.1, +0.0031 ± 0.0013 | scale 0.5, +0.0832 ± 0.0037 |
| arcs (59–61) | noise 0.05 and 0.1; late 1, 3 and 10 steps (exactly 0) | offset +0.2, +0.0067 ± 0.0014 | scale 0.5, +0.0656 ± 0.0033 |
| memory (62–63) | noise 0.05 *helped*: −0.0028 ± 0.0007 (z −4.0) | late 1 step, +0.0031 ± 0.0010 | scale 0.5, +0.1211 ± 0.0043 |
| the shell's nearness (30) | noise 0.05 and 0.1; scale 0.5 and 1.5, late 1, 3 and 10 steps (all five exactly 0) | offset −0.2, +0.0072 ± 0.0016 | noise 0.3, +0.0321 ± 0.0025 |
| the rules' turn, speed and fire (32–34) | none | noise 0.05, +0.0314 ± 0.0025 | scale 1.5, +0.0959 ± 0.0038 |

*Table VIIIb. E2 on M0083, ten groups of ten. `python3 tools/bench.py QUEUE show e2-N` prints each bench's rows in full, with the files that lost the most.*

1. **Almost no error is tolerated.**
   - Of the 100 variants, 84 cost the anchor at 2 se or more, and 15 are within 2 se of zero.
   - One, the smallest noise on the memory, helped.
   - The tolerated fifteen:
     - noise of sd 0.05 on the body's own three, the compass, the route, the arcs and the shell's nearness;
     - noise of 0.1 on the arcs and the shell's nearness;
     - the arcs' three delays;
     - the shell's nearness scaled or delayed.
   - The rules' answer is read the most exactly of all. Its smallest noise costs 0.031, the largest loss any group takes from noise of sd 0.05.
2. **Calibration costs the most.** Scale and offset errors are the dearest in every group:
   - the slot read 1.5 times too big, 0.173;
   - its own speed, armour and gun 1.5 times, 0.162;
   - the rays at half, 0.147;
   - the body at half, 0.127;
   - the memory at half, 0.121.

   The net is saturated (Section VIII: 97.5% of hidden units past |tanh| 0.99), so it reads levels, not differences. A reading 50% off moves units across the point where they switch. This bears on the one net (U2). A sense measured differently in treadcore and in crucible is a different sense to this net, and the parity tolerance of 1e-5 is the right one.
3. **Late costs less than wrong, but the rays and the slot pay even a step late.** One step (0.1 s) costs the slot 0.011, the memory 0.003 and the body 0.0015, and puts the rays on the line. Ten steps cost the pillbox rays 0.053, the compass 0.045 and the slot 0.041.
4. **The losses land on T3 and C7.** In 78 of the 84 costly variants, the file that lost the most runs is T3 (take the ground and hold it) or C7 (a pillbox from outside its ring). These are the same two floors the NEAR home fails (Section XIII, N1). The anchor holds them only while its senses are exactly as trained.
5. **The arcs a second late cost exactly nothing, and it is not a fault.** The arcs' three rows are equal to the anchor's in every file: the same passes and the same median reaction. That looked like a switch that never reached its inputs, so it was checked before being read.
   - **The switch is sound.** `census_in` runs after the senses are written and before `think()` (`crucible.cu`:1369). It keeps the last 11 steps of every input. The census build's log shows each switch parsed.
   - **The net does react to late arcs.** Recorded trials were replayed through M0083 with the arcs delayed. On the siege (trial 0028, P4, not a gauntlet file), the tank's command changes on 73 of 2,069 steps at one step late and 401 at ten.
   - **The gauntlet hardly exercises them.** On B1 (trial 0001), M0083's arcs read 1.0 at every step, because nothing stands within 1.5 s of its path. On T3 (trial 0019) they read 1.0 throughout. A late 1.0 is a 1.0. On M3, the @ maze, the arcs read below 1.0 on 396 of 900 steps and change on 72, but late arcs change the tank's command on only 3 to 27 steps. That is too few to change a pass or a median reaction time.

   The shell's nearness (input 30) reads the same way. It is 0 whenever no enemy shell is near, which is nearly always, so scaled or late it costs exactly nothing; shifted or noised, it costs.

   So the anchor reads its arcs mostly as a constant. That is why scaling or shifting them costs (0.066 at half) and delaying them does not. Read as tolerance, the arcs' zeros say more about the gauntlet than about the arcs. *Replay: `python3 tools/report/late_senses.py QUEUE TRIAL FILE [NET] [GROUP] [K,...]`, for any recorded trial and any group (it reads the trial's trace through montage's `Trace` and `Net`).*
6. **A little noise on the memory helps T2, and only T2.** In e2-5, noise of sd 0.05 on the memory cells *gained* the anchor runs: −0.0028 ± 0.0007 (z −4.0), with none lost anywhere. One bench is not enough, so it was asked again (`docs/alpine-cuda/logs/memnoise-1.txt`):
   - on a second card, saskatchewan's RTX 4060 Ti, run by hand (Paul's D10: "Tests by hand");
   - on a new seed, 20261205;
   - with four times the runs, 1,024 a file.

   | Noise on the memory | Loss | Runs only the anchor won | Runs only the noisy one won | Where |
   |---|---|---|---|---|
   | sd 0.02 | +0.0001 ± 0.0003 | 25 | 23 | T2 +8, C7 −6, M0 −4 |
   | sd 0.05 | −0.0009 ± 0.0003 (z −3.0) | 15 | 37 | T2 +14, M0 +4, M3 +2 |
   | sd 0.1 | +0.0265 ± 0.0011 | 694 | 42 | T2 +14, T3 −645 |

   - **The gain is real but small,** a third of e2-5's, and it is almost all T2 (take the base): 8 to 14 runs of 1,024 at every noise level.
   - **T3 sets the limit.** It loses 645 runs at sd 0.1.
   - **So the memory sometimes holds T2 in a state it would do better to leave,** and a little shaking frees it.
   - **This is an argument for E5 (W3), not a change to make by hand.** Noise in training lets selection find the amount T2 likes and T3 survives.

**What E2 means for the plan.** A net trained on exact senses is brittle to their calibration. E5 (W3 in the plan), with E2's values drawn afresh in every run, is the way to make one tolerate errors. Until then, any change to how a sense is measured is a change to the net, and it goes through the gauntlet like one.

### How reliably selection picks (M5, 4 December)

**In plain words.** We scored the same 2,048 tanks twice, each time with a different set of dice, and compared the two rankings. Scored as training scores them today, the two rankings had nothing in common. The quarter picked as parents overlapped no more than chance would make it. With the same dice for every tank (common random numbers), the two rankings agreed in part.

| Scored | Rank correlation of the two scorings | Parents (the top quarter) picked by both | By chance |
|---|---|---|---|
| as training draws its dice today | −0.050 | 117 of 512 (23%) | 25% |
| with common random numbers | 0.454 | 198 of 512 (39%) | 25% |

*Table VIIIc. The bench's rescore-1, on boburner: the island's own population (the NEAR home), one generation scored on seeds 11 and 12 by treadcore's `rescore` branch (`--fitness-out`, `--crn`). The rank correlation of 2,048 has a standard error of about 0.022.*

1. **Today, selection picks parents as a coin would.**
   - The members of a home are near copies, each a small mutation (σ 0.03) of the same parents. Their true differences are smaller than the noise of their dice and their one opponent, so the dice decide the ranking.
   - This agrees with Section V. The weights' norms move as mutation's random walk, and the elections have refused 282 candidates in a row.
   - −0.050 is about 2 se from zero, and on the side of no signal at all.
2. **Common random numbers make the differences visible.** At 0.454, the same 198 parents are picked on both seeds, 60% more than chance. That is the case for M6: common random numbers on one island for a week against the other two, read by the gauntlet and the yardstick. M6 needs the `rescore` branch as a pull request and an island, so it is Paul's word.
3. **What it does not say.** This is one population, one generation and two seeds. More runs a member (Section XIV's third change) would also lift the correlation, at a cost in time. This bench does not say which buys more per second. The same bench, asked at 128 and 512 runs, would.

## XIV. A world for every tank

**In plain words.** You asked for parallel universes, with every tank in its own world and its own pillboxes. That is already how the crucible works: each of the 524,288 games in a generation has its own board. Only our films put many tanks on one board, because they draw every ghost over one game's pillboxes. Something else is shared too little: each tank meets a different opponent on a different board. Making them meet the same ones would make the comparison fairer.

| Place | Each its own world? | Where |
|---|---|---|
| training | yes: `Arena w` is a local of each thread; pillboxes, their health and owners, crates, ore and the depot's stock are each run's own | `crucible.cu`:2433, 1884–1959 |
| shared memory | holds the two nets' weights (read only) and the score counters, no world | `crucible.cu`:2394–2425 |
| the gauntlet, crucible's and treadcore's | yes: a fresh world a run | `crucible.cu`:2804–2836; `learn.rs`:1086 |
| the mazes, P1–P5 | yes: a thread and a fresh world a run; run k on the same dice for every generation | `crucible.cu`:2737–2745 |
| inside one duel or run | shared on purpose: the learner and its foe or guard contest the same pillboxes. It is the fight | `crucible.cu`:1529–1545 |
| treadcore's game | shared on purpose: one world holds every player and pillbox; it is the multiplayer game | `treadcore-sim` |
| **the films** | **no: one set of pillboxes, the followed run's, under every ghost** | `montage.py`:31, `gen_trial.py`:409–476 |

*Table IX. Where tanks share a world.*

!html(attention/d-099.html)

*Diagram 99. A board for every run in training; one board under every ghost in the films.*

!html(attention/fig-worlds.html)

*Fig. 17. Left, a generation as crucible plays it: a block a member, a thread a run, each its own world (six members of 2,048 shown, eight runs of 256). Right, the films: one health bar a pillbox today, and a bar for each universe as proposed.*

The parallel universes Paul asks for are how crucible has always worked. It runs `play<<<2048, 256>>>`: 524,288 worlds a generation, none sharing a pillbox, a crate or a health. After pull request #5 that is about 4,850 runs a second on boburner and 5,800 on whitewolf. It is the same idea as GPU simulators built for learning [16]: many small worlds, one per thread.

!html(attention/d-100.html)

*Diagram 100. The CUDA launch: a block a member, a thread a run; the nets in shared memory, each world in its thread.*

The shared pillbox is the films'. `montage.py` says so: "The pillboxes are the followed duel's." It draws the crowd of ghosts over one run's pillboxes, as Paul asked on 4 November: "a crowd of tanks on the same map because the pill boxes dont move". A ghost's shells change nothing on the screen. When the followed tank takes a crate or a pellet, it vanishes from under every ghost at once.

!html(attention/d-101.html)

*Diagram 101. Why the films show one pillbox set: the pipeline from the trace to the film.*

Three changes follow, in the order of their cost:
1. **The films draw every universe (F1).** Under each pillbox, a thin health bar for each run drawn (Fig. 17, right), and each run's own crates and pellets. Or, for a few runs, a grid of small worlds side by side. This is orrery's work, with no change to training. *Done 4 December: a cell for every world under each pillbox, in montage and in the trial film.*
2. **The members compare like with like (M5, M6).** Two things are shared too little:
   - Each member's duels are played on dice of its own.
   - One opponent is drawn per member per generation, so a member that drew a weak scripted bot is scored against a different test from one that drew a hall-of-fame net. Under truncation selection that luck is selected for.

   Common random numbers fix both [22]: duel k on the same arena and against the same opponent for every member of a generation, as the task warps already do for their files. The measure comes first. Score one population twice on two seeds, and take the rank correlation of the two scorings. That says how reliably selection picks today, and the same measure says it again with the change. It takes minutes on one card, between segments.
3. **More universes, or better ones.** A member's fitness is the mean of 256 runs, so its noise falls as 1/√256. The same rank-correlation measure answers whether 256 runs for 2,048 members beats 128 runs for 4,096. Faster generations (pull request #5) already bought 44% more of them a day.

!html(attention/d-102.html)

*Diagram 102. Common random numbers: two members on the same arena and opponent, so the difference is skill.*

## XV. How ATTEND would be built

**In plain words.** ATTEND is a new way of reading the same 71 gauges, not new gauges. On the graphics card, we add a second "think" function that turns the gauges into tokens and points four spotlights, and we let a learner of the new kind fight opponents of the old kind. A small Python model is written first and becomes the answer key: the card's version, the game's version and the films must all agree with it to five decimal places. The new brain starts from M0083's later layers. Everything else stays as it is: the game, the scoring, the breeding and the tests.

!html(attention/d-103.html)

*Diagram 103. A new middle between the same senses and the same tail.*

**The implementation, written.** `tools/report/attend.py` (4 December) is ATTEND in plain Python, the answer key the CUDA and the Rust will be held to. It has three forms: lean ATTEND, 5,418 genes; ATTEND-plus, 8,298; and ATTEND with recon, 5,523. It has the tokens, the latent, the turn, the absorbed queries, QK-norm and temperatures, the online softmax, the cache of moments with their decisions, the tail, and the expansion from an MLP. Its tests are in Table XII, run on random cases and on trial 0028's recorded inputs. Crucible's `think_attend` (A2) is a port of it.

!html(attention/d-104.html)

*Diagram 104. attend.py's parts and its tests.*

!html(attention/fig-code.html)

*Fig. 18. Where ATTEND is built: the files in each repository and what changes in each. One reference model ties the three targets together.*

**1. The same senses, regrouped.** ATTEND reads the 71 inputs crucible already computes, so no sense code changes. Its first act is a gather, in Table X's order.

| Kind | Tokens | Features (inputs) | Bearing | Masked when |
|---|---|---|---|---|
| ray | 12 | wall `in[2r]`, enemy `in[2r+1]`, pillbox `in[35+r]` | r × 30° | never |
| whisker | 5 | `in[64+k]` | −90°, −45°, 0°, 45°, 90° | never |
| arc | 3 | `in[59..61]` | left, ahead, right, a fixed bearing each | never |
| enemy | 1 | `in[27..30]`: armour, sine, cosine, its shell's nearness | from its sine and cosine | unseen, if Paul decides so (D2) |
| pillbox | 1 | `in[47..52]` | from its sine and cosine | no live pillbox |
| waypoint | 1 | `in[55..58]`, `in[69]`, `in[70]` | from its sine and cosine | no route |
| memory | 8 | the ring's 8 floats | its age × 45° | not yet written |
| the tank itself: the query | — | `in[24..26, 31..34, 53, 54, 62, 63]`, 11 values | — | — |

*Table X. ATTEND's tokens, gathered from today's inputs (`TOKENS` and `SELF` in `attention.py`).*

!html(attention/d-105.html)

*Diagram 105. The 71 inputs coloured by the token each feeds.*

**2. The genes.** One flat array, as today's, so `breed` and the files need nothing new:

| Block | Shape | Genes |
|---|---|---|
| P_κ, a projection a kind | 8 × (3, 1, 1, 4, 6, 6) | 168 |
| e_κ, an embedding a kind (and the memory's) | 8 × 7 | 56 |
| A_h and a_h, each head's query | 4 × (8 × 11 + 8) | 384 |
| t_h, each head's temperature | 4 | 4 |
| W₁, b₁ | 48 × 43 + 48 | 2,112 |
| W₂, b₂ | 48 × 48 + 48 | 2,352 |
| W₃, b₃ | 6 × 48 + 6 | 294 |
| **all** | | **5,370** |

*Table XI. ATTEND's genes, in their order in the file. Today's net is 6,102.*

!html(attention/d-106.html)

*Diagram 106. The genes of each form to one scale, by block.*

**3. The forward pass, a thread's.** A thread already holds 71 inputs and two hidden layers of 48 in registers. ATTEND must not hold 31 tokens of 8 as well. So each token is made, scored and folded into the heads' sums as it goes. This is the online softmax [19], the device behind FlashAttention [20]. Turning a pair by θ, 2θ, 3θ and 4θ needs no trigonometry, because each multiple's cosine and sine follow from the last by the angle-sum rule.

```cuda
// ATTEND=1 (with NAV and NEAR): the same 71 senses read as 23 tokens and 8 remembered; today's tail.
struct Mind { float ring[8][DC]; int n; };              // a run's own memory, 64 floats (local memory)

__device__ void think_attend(const float* __restrict__ w, const float* in, float* out, Mind& m, int step) {
    float s[SELF];  self_of(in, s);                     // the tank's own 11 values
    float q[HEADS][DC];                                 // a query a head: A_h s + a_h, then unit length
    for (int h = 0; h < HEADS; h++) query(w, h, s, q[h]);
    float mx[HEADS], den[HEADS] = {0}, z[HEADS][DC] = {{0}};
    for (int h = 0; h < HEADS; h++) mx[h] = -INFINITY;
    for (int j = 0; j < 23 + 8; j++) {                  // no token is stored: made, scored, folded in
        float x[6], c[DC], co, si;
        int kind = token(in, m, j, x, &co, &si);       // its features, and its bearing's cosine and sine
        if (kind < 0) continue;                         // the sight mask: a token not sensed
        embed(w, kind, x, c);                           // P_kind x + e_kind
        turn(c, co, si);                                // pair k by k*theta, by the angle-sum rule
        float inv = rnorm(c);                           // QK-norm: the key at unit length
        for (int h = 0; h < HEADS; h++) {
            float sc = T(w, h) * inv * dot(q[h], c);    // t_h times the cosine, in [-t_h, t_h]
            float nm = fmaxf(mx[h], sc), a = __expf(mx[h] - nm), b = __expf(sc - nm);
            den[h] = den[h] * a + b;                    // the online softmax: rescale, then add
            for (int d = 0; d < DC; d++) z[h][d] = z[h][d] * a + b * c[d];
            mx[h] = nm;
        }
    }
    for (int h = 0; h < HEADS; h++) for (int d = 0; d < DC; d++) z[h][d] /= den[h];
    if (step % 5 == 0) remember(w, m, z, out);          // the moment's latent: mean read + P_act x the decision
    tail(w + AT_TAIL, s, z, out);                       // today's think() on [s; z_1..z_4]: 43 -> 48 -> 48 -> 6
}
```

*The sketch the build starts from. Names are the proposal's, not code that exists.*

!html(attention/d-107.html)

*Diagram 107. The online softmax: tokens folded into three registers a head, none stored.*

**4. Two shapes in one block.** An ATTEND island's opponents come in two kinds:
- the hall of fame, which holds its own champions, ATTEND;
- the ladder, the milestones M0001 to M0083, which are MLPs. The head-to-head of every election is against the newest milestone, so the ladder cannot be dropped.

!html(attention/d-108.html)

*Diagram 108. One block, two kinds of opponent; the think function chosen by the kind.*

So `play()` loads the learner's genes and the opponent's, and calls `think_attend` or `think` by the opponent's kind. For lean ATTEND both fit in shared memory. For ATTEND-plus (8,298 genes) the learner does, and the opponent is read from global memory through the read-only cache (Section IX). The kind is the same for a whole block, so no warp diverges on it. The budget changes from "two nets of one shape" to "the larger pairing":

!html(attention/d-109.html)

*Diagram 109. The ATTEND island: other islands' champions arrive as opponents only; no migrants either way.*

`static_assert(4 * (NW_ATT + NW_MLP) <= 49152)`, which is 45,888 bytes (Fig. 19). The gauntlet kernel is templated on the kind, so the candidate and the reference rung are each played by their own `think`. The planner sends an ATTEND island no migrants, because a migrant must be of the island's shape. The other islands' champions reach it as opponents only, through the ladder's slots.

!html(attention/fig-smem.html)

*Fig. 19. The shared memory a block holds for each pairing, learner first, against the 48 KB a Pascal card gives a block. ATTEND against a milestone is the tightest of ATTEND's pairings, with 3,264 bytes to spare.*

**5. The start: the matrix expanded.** The second edition proposed a transplant: M0083's tail reading only the tank's own state, worse than M0083 at first. The third edition starts better, by growing the matrix as every sense was grown (Section IX). `read_champion` gains an expansion. M0083's first layer is kept whole, its other layers are copied, and the 32 columns that read the heads start at zero. The attention genes start as small Gaussian noise, as `seed_pop` starts a hybrid's, and they move nothing until selection grows the columns. So generation 0 is M0083 exactly, which `attend.py` shows bit for bit on trial 0028. The trial then reads, at equal generations, what attention adds to a net that already knows what M0083 knows. The transplant remains for lean ATTEND after pruning.

!html(attention/d-110.html)

*Diagram 110. M0083's genes laid into ATTEND-plus: copied, the heads' columns at zero.*

The house's rule that an either/or becomes a scalar weight is kept here. The heads' columns are the weight, and they start at 0, so the crucible decides how much the tank looks. For lean ATTEND, which cannot start as M0083, there is a fallback: fit it to M0083's recorded choices (imitation, as treadcore's CPU trainer does) before evolution takes over.

!html(attention/d-111.html)

*Diagram 111. The heads' columns as a scalar weight from zero; lean ATTEND's fallback.*

**6. Mutation and ranges.** `breed` is unchanged: every gene gets σ 0.03. Three things are new, and their numbers are Paul's (D4):
- the temperature genes are clamped to a range after each breed;
- QK-norm keeps a score in [−t_h, t_h] however far the weights drift;
- a pull, if Paul wants one: a shrink of every gene each generation, or a σ per block that itself evolves [17].

!html(attention/d-112.html)

*Diagram 112. A gene's way through breeding and scoring; what Paul's ranges bound.*

**7. The tests, written before the build.**

| Test | Where | Passes when | 4 December |
|---|---|---|---|
| order: the rays shuffled with their bearings | `attend.py` | the outputs equal to 1e-6 | passed: 50 cases, worst 3.3e-15 |
| absorption: scores by Q_h and U_h, against A_h | `attend.py` | equal to 1e-6 | passed: 200 cases, worst 1.1e-14 |
| the turn: by θ then φ is by θ + φ | `attend.py` | equal to 1e-9 | passed: 200 cases, worst 2.7e-15 |
| masks: an unsensed pillbox's features set to anything | `attend.py` | the outputs unchanged | passed: 50 cases, exactly |
| the online softmax against the two-pass one | `attend.py` | equal to 1e-12 | passed: 200 cases, worst 2.2e-16 |
| memory: 8 moments kept; another past, another answer | `attend.py` | the ring full; the outputs differ | passed |
| the expansion: ATTEND-plus from each of trial 0028's twelve generations, on its recorded inputs | `attend.py`, the queue's trace | every output equal, bit for bit | passed: 14,299 steps, none differ |
| counts | `attend.py` | 5,370 genes and 8,244 multiply-adds without decisions, as Fig. 11 | passed (5,418 and 8,253 with them; ATTEND-plus 8,298 and 11,133) |
| parity: crucible's `think_attend` against `attend.py` | `--parity-attend`, an ATTEND fixture | 1e-5 on 1,000 inputs and memory states | passed on boburner's card: 60 recorded steps, worst 1.92e-6 (natively: random genes 2.05e-6; M0083 expanded, 300 steps bit for bit). 1,000 not yet |
| two shapes | crucible, one island between segments | an ATTEND net's duel with M0083 plays to the seed, twice | in part: ATTEND learners played MLP opponents for two generations on the card; twice to the seed not yet |
| the start on the card | the same | generation 0 plays as M0083; seconds a generation read | passed: M0083 expanded, 24 of 24 files the same passes; 85.4 s a generation against 62.4 s |
| nothing else moves | the 24 gauntlet files, built without ATTEND | main's answers byte for byte | asked: the bench's attend-off-1 |

*Table XII. ATTEND's acceptance tests, written before the build, and what has passed: `attend.py` (`python3 tools/report/attend.py test QUEUE`), then the card (the bench's attend-1 on boburner, 4 December).*

!html(attention/d-113.html)

*Diagram 113. The acceptance tests as gates, in order; the first is passed.*

**8. orrery.**
- The planner gains the trial's island (A7, built 4 December, off until Paul names it). The NEAR home's flags plus `R_ATTEND=1`, from a pinned source of its own, in a directory beside the home's. It still takes the other islands' champions, expanded exactly. Its own champions are kept and read but never elected, and never sent to the MLP islands. Homes in the planner are global, so a home of its own was set aside for this.
- `netcard.py` groups ATTEND's genes by Table XI's blocks and reports each head's temperature.
- `nets.py` learns the shape from the `TCNET2` header (done 4 December: spec 2 over (71, 48, 6), 8,298 genes).
- The films get their forward pass from `attend.py` itself, so a film shows the net that played. They then draw each head's weights round the hull (F2), Fig. 10's sketch made real.

!html(attention/d-114.html)

*Diagram 114. What orrery gains for the ATTEND home.*

**9. The game, after the trial.** treadcore-brain's `onenet.rs` gains `TCNET2` spec 2, ATTEND's layout, and `attend.rs` its forward pass. `OneNetBrain` plays either kind by the file's header, and keeps a memory ring per tank. `cargo test` holds it to crucible's answers to 1e-5, as U1 does for today's net. This waits for Paul's decision after the trial (G1).

!html(attention/d-115.html)

*Diagram 115. TCNET2 spec 2, byte by byte, and the game's side.*

**10. What does not change.** The senses, the rules, the gate, the worlds, the pay, selection and mutation, the gauntlet and the elections. GAME_VERSION does not change, because no rule of the game changes. The MLP homes keep training on the other islands.

!html(attention/d-116.html)

*Diagram 116. What the build changes, and what it leaves alone.*

**11. What could go wrong.**
- The opponent read from global memory costs more than expected. A6 times it; if it costs too much, ATTEND-plus is pruned sooner.
- The cost: 8,244 multiply-adds against 6,000, and 124 exponentials a step. A6 times it, and the route still dominates.
- Registers. The ring and the heads' sums may spill to local memory. `-Xptxas -v` (A6) says.
- Heads that never specialise. A head that looks everywhere at once is Deep Sets [5], which still shares the reader and still ignores order. That is no loss against today's net.
- The ladder and the hall of fame hold two shapes. A bug there shows as an election that cannot run. Table XII's two-shapes test catches it before the trial.

!html(attention/d-117.html)

*Diagram 117. Each risk and the test that catches it.*

### On the card, 4 December

**In plain words.** The new brain was built on one of our graphics cards and given three tests. First, the old champion was poured into the new brain's shape and run through all 24 tests: it passed every one exactly as before, so the trial can start from what the islands already know. Second, the card's arithmetic matched the reference written in orrery. Third, a generation took about a third longer.

| Test (the plan's) | On boburner (GTX 1070 Ti) | Plain NEAR build |
|---|---|---|
| A5, the start: M0083 expanded through the gauntlet | 24 of 24 files the same passes; mean share 0.838 | the same |
| A4, parity with `attend.py` | worst 1.92e-6 over 60 recorded steps | — |
| A6, a generation's play (pop 2048, eps 256) | 85.4 s | 62.4 s |
| registers a thread; blocks an SM | 128; 2 of 256 (occupancy 25%) | 128; 2 of 256 |
| shared memory a block | 33,192 B (the learner only) | 48,816 B (both nets) |
| spilled to local memory; stack | 2,192 B stored, 2,800 loaded; 11.9 KB | 1,596 and 1,940; 9.8 KB |

*Table XIIb. The bench's attend-1: two builds from one source, the anchor through the gauntlet by each, the fixture, and two generations of each from boburner's own state.*

The extra third is mostly the heads' work and the spills it brings: the play kernel is held to 128 registers, as before, so it keeps its occupancy and spills a little more. Two of step 11's risks are now measured. The opponent read from global memory and the spills are both inside the 1.37. A two-week trial will therefore make about three quarters of the generations NEAR makes in that time. T2 compares the two at equal generations for that reason. The code is treadcore PR #8, stacked on the census (#7) and the lock (#6).

Two more benches the same evening proved the build the trial runs:
- **attend-2, with the heads' temperatures clamped to Paul's 1 to 16 (from 4).** It gave the same as attend-1: A5 24 of 24 files; A4 worst 1.92e-6; A6 85.2 s a generation against 62.4 s (1.36x).
- **attend-off-1, the `attend` branch built without ATTEND, against the pinned brain-3.** The same passes on 24 of 24 files, and 62.4 s a generation for both. The branch costs nothing while ATTEND is off.

The trial's own segments start after boburner's six queued NEAR segments (2331 to 2336). Its pin, `plan/crucible-pin/attend-1/`, is made when the first of them is planned, and it did not yet exist at 18:30 on 4 December.

## XVI. The plan, and its chart

**In plain words.** This is the order of work and the days it should take. It starts with five decisions that are Paul's, which cost no GPU time and unblock everything. Then come two weeks of paperwork and measuring, with ATTEND's build alongside; its reference is already written. Then ATTEND-plus trains for two weeks on one card while the other two carry on as today. On 22 December Paul decides from the results whether it goes on. Each change to the code is a pull request Paul merges, and each measurement waits for a gap between segments, so those two set the pace.

!html(attention/d-118.html)

*Diagram 118. The plan as a road: decide, lock, measure, trial, the gate.*

!html(attention/fig-gantt.html)

*Fig. 20. The plan as a Gantt chart, from Monday 7 December; what was done on 4 December is drawn before it. Each row is a task, grouped by phase, coloured by who does it. Paul's decisions are diamonds. The bold rows, outlined and joined, are the path to the gate G1: any day lost on them moves the gate a day. Hover over a row for what the task needs and when it is done. The same list in `attention.py` draws the chart and Table XIII.*

| | Task | Who | Needs | Days | When | Done when |
|---|---|---|---|---|---|---|
| D1 | M0083 the anchor and calber 4348 the challenger, or others | done | — | — | 4 Dec | Paul, 4 December: M0083 + calber 4348 |
| D2 | the 71 senses locked as they are, and whether inputs 27-29 (the enemy's compass, unseen) stay | done | — | — | 4 Dec | Paul, 4 December: lock as is; test the compass |
| D3 | brain-3: a version change that pins crucible.cu for the islands | done | — | — | 4 Dec | Paul, 4 December: pin it |
| D4 | the ranges for E2's variations and the new genes (temperature, shrink) | done | — | — | 4 Dec | Paul, 4 December: temperatures 1 to 16 from 4; E2 moderate |
| D5 | one island for ATTEND for two weeks: a third of GPU training | done | — | — | 4 Dec | Paul, 4 December: boburner |
| L1 | register M0083 and calber 4348 as TCNET2 files: a hash, the card, an entry in tools/nets.py (which learns M00xx) | done | — | — | 4 Dec | done 4 December: the vault holds both, weights sha e51b1df9edd0 and be09dbdeca9a |
| L2 | the table of the 71 senses into treadcore's SPEC-BRAIN-2 as SENSES-71, in a pull request | a PR | D2 | 1 | 7 Dec to 8 Dec | the PR merged |
| L3 | brain-3: a segment ships the crucible.cu of its version, by hash, not the live file | done | — | — | 4 Dec | done 4 December: plan.json pins brain-3 (crucible.cu 80c8dfa6b2f8); the keeper took it at 12:34 |
| M1 | switches on the inputs in a census build: zero, hold, stale, noise, delay, turn, mirror, shuffle | done | — | — | 4 Dec | done 4 December (treadcore PR #7): no switch, 24 of 24 files as the training build, on boburner |
| M2 | E1: each group, then each input, zeroed, held and stale, anchor and challenger | done | — | — | 4 Dec | done 4 December: the anchor (Fig. 14) and the challenger (Fig. 16), each group ± se |
| M3 | E2: noise, scale, offset, delay, sight and NEAR's range, within Paul's ranges | done | — | — | 4 Dec | done 4 December (e2-1..e2-5): 84 of 100 errors cost the anchor, 15 tolerated; calibration costs most (Table VIIIb); sight and NEAR's range wait for E2b |
| M4 | E3: the ray slots turned, mirrored on mirrored maps, shuffled; the prediction written first | done | — | — | 4 Dec | done 4 December (first read): turned 30 deg 0.064, 90 deg 0.104, shuffled 0.075, mirrored 0.044 (B1 only) |
| M5 | a population scored twice on two seeds; the rank correlation of the two | done | — | — | 4 Dec | done 4 December (rescore-1): today -0.05, the parents no better than chance; with common random numbers 0.45 |
| M6 | common random numbers behind a switch: one island a week against the others | an island | M5 | 7 | 7 Dec to 14 Dec | the rank correlation, and the gauntlet, with and without |
| N1 | E1 on calber 4348: which of NEAR's seven senses cost C7 and T3 | done | — | — | 4 Dec | done 4 December: NEAR's senses are not what costs C7 (0.37) and T3 (0.79); whiskers away lose 29 more C7 runs |
| N2 | C7 and T3 won back in the NEAR home: task weights or a curriculum from N1 | an island | N1 | 14 | 7 Dec to 21 Dec | a NEAR candidate holds every floor |
| A1 | tools/report/attend.py: tokens from the 71 inputs, the latent, the turn, absorbed queries, the online softmax, the cache of moments with their decisions, the expansion; its tests | done | — | — | 4 Dec | done 4 December: every test passed; ATTEND-plus is M0083 bit for bit on 14,299 steps |
| A2 | think_attend under ATTEND=1, ported from attend.py: online softmax, bearings by recurrence, the moments' latents with their decisions, the tail | done | — | — | 4 Dec | done 4 December (treadcore PR #8): built for sm_61 on boburner; the static_assert holds |
| A3 | play() with two shapes: an ATTEND-plus learner in shared memory (33,192 bytes), an MLP opponent through the read-only cache | done | — | — | 4 Dec | done 4 December: ATTEND learners against MLP opponents, two generations on boburner's card |
| A4 | --parity-net for ATTEND against attend.py | done | — | — | 4 Dec | done 4 December: the card within 1.92e-6 of attend.py over 60 recorded steps |
| A5 | the start: M0083's matrix expanded into ATTEND-plus, the heads' columns at zero; the temperature genes in Paul's range | done | — | — | 4 Dec | done 4 December: M0083 expanded, 24 of 24 files the same passes; the temperatures wait for D4 (T1) |
| A6 | a generation timed and the registers read (-Xptxas -v), between segments | done | — | — | 4 Dec | done 4 December: 85.4 s a generation against 62.4 s (1.37x); 128 registers, occupancy as before |
| A7 | orrery: the ATTEND home in the planner (built 4 December, off until crucible.attend is set; nets.py knows the shape); left: the netcard's groups and the films' forward pass | done | — | — | 4 Dec | done 4 December: crucible.attend set for boburner at 14:01; its segments follow six NEAR ones |
| F1 | the films draw every universe: a health bar a run under each pillbox; each run's crates | done | — | — | 4 Dec | done 4 December: a cell a world under each pillbox, in montage and the trial film |
| F2 | where the tank looks: each head's weights drawn round the hull in the trial film | a PR | A7, F1 | 2 | 8 Dec to 10 Dec | a film of ATTEND's generation 0 |
| **T1** | ATTEND's home on one island, NEAR's on the other two | an island | A7, D4, D5 | 14 | 7 Dec to 21 Dec | two weeks of generations |
| **T2** | the read at equal generations: gauntlet, yardstick, E3, seconds a generation | a PR | T1, M4 | 1 | 21 Dec to 22 Dec | a table, each ± se |
| **G1** | continue or stop: Paul's, on T2 | Paul | T2 | — | 22 Dec | Paul's word |
| R1 | the trial's lab report and its film | a PR | T2 | 2 | 22 Dec to 24 Dec | published |
| W1 | AttendNet in treadcore-brain (Rust), TCNET2 spec 2, parity with crucible | a PR, after G1 | G1 | 3 | 24 Dec to 27 Dec | cargo test equal to 1e-5 |
| W2 | new senses as tokens (E4): crates, depots, ore | a PR, after G1 | G1 | 3 | 27 Dec to 30 Dec | each new kind's worth ± se |
| W3 | E5: E2's values and E3's turns drawn afresh in every run | a PR, after G1 | W2 | 7 | 30 Dec to 6 Jan | the gauntlet holds; E3 passes |
| W4 | a recon drone in crucible's world by treadcore's rules: 5 tiles/s, 150 s, 20 tiles of sight, a bay (U3's parity) | a PR, after G1 | G1 | 5 | 6 Jan to 11 Jan | its path within 0.1 tile of treadcore-sim's over 60 s |
| W5 | the seventh output (send eyes up) and the drone's sightings as tokens | a PR, after G1 | W4 | 3 | 11 Jan to 14 Jan | a generation that launches drones, and what they see is read |
| W6 | E1 on ATTEND-plus; the slot columns attention made redundant set to zero; lean ATTEND when all 60 can go | a PR, after G1 | G1, M2 | 7 | 14 Jan to 21 Jan | a lean net that holds every floor |

*Table XIII. The plan. Bold IDs are on the path to the gate. "The bench" is one island between segments, never during one. Days are calendar days and estimates, written before any of it is built.*

**How the chart is made.** A task starts when the last task it needs is done and its worker is free. There are three workers:
- the builder, Claude in this pair, one change at a time, each a pull request;
- the bench;
- the islands' homes, which run beside both.

!html(attention/d-119.html)

*Diagram 119. The scheduler's rule on the first two weeks: a task waits for its needs and its worker.*

A decision takes no time. It is drawn on the first day it can be made.

**What the chart says.**
1. **The trial is the path.** Everything before it was done on 4 December: the lock, the switches, the census on both nets, E3's first read, ATTEND's build and proof on the card, the trial's island, and Paul's decisions. What is left on the way to the gate is two weeks of generations on boburner (T1) and their read (T2). The pull requests (#6 to #8) and E2 run beside it.
2. **All five of Paul's decisions are made.** D1 to D3 opened the lock; D4 set the heads' temperatures (1 to 16, from 4) and E2's ranges (moderate); D5 named boburner, and the trial was started the same day.
3. **The measurements do not wait for ATTEND.** E1 to E3, selection's reliability and common random numbers all read today's net, and finish by 17 December. Whatever G1 decides, they stand.
4. **The trial is two weeks on one island**, from its first segment (after the six NEAR segments boburner already had queued on 4 December), with NEAR's home on the other two. The builder makes the films (F1, F2) meanwhile.
5. **If ATTEND loses at G1**, W1 to W3 are not done. The lock, the census, common random numbers and the films remain, and the NEAR home goes on (N2).

!html(attention/d-120.html)

*Diagram 120. The path to the gate, as scheduled.*

## XVII. Paul's to decide

Decided on 4 December, after the third edition ("wow. looks like we should start a plan. lets impliment"):
1. **D1:** M0083 the anchor and calber 4348 the challenger. Both are kept in orrery's vault as `TCNET2`, their weights the islands' bytes exactly (L1, done).
2. **D2:** the 71 senses locked as they are; the enemy's compass is tested (E4) before anything about it changes. SENSES-71 is written into SPEC-BRAIN-2 (L2, treadcore pull request #6).
3. **D3:** brain-3, the pin of `crucible.cu` for the islands (L3, done at 12:34): with `crucible.pin` set in the queue's `plan.json`, the planner keeps a copy of `crucible.cu` (sha 80c8dfa6b2f8, treadcore f45bf75, the bytes the islands already ran) and the Makefile, and every new segment and version build ships the copy. A change on main reaches the islands only by a version change carrying `pin=NAME`. The segments queued before 12:34 name the live file, which is the same bytes; they run out within a day.
4. **D5:** boburner for ATTEND-plus's trial.
5. **D4** (the same afternoon): the heads' temperatures 1 to 16, from 4; E2's ranges moderate. The trial (T1) was started on boburner at 14:01.

Still Paul's:
1. Merging treadcore's pull requests in order, #6 (SENSES-71), then #7 (the census), then #8 (ATTEND).
2. crate_reach: auto mode promoted 2.5 (4993005, 3 December), while the backlog listed it as Paul's. Confirm 2.5, keep 10, set 0, or ask a wider census.
3. M6: common random numbers on one island for a week (Table VIIIc makes the case), which needs the `rescore` branch as a pull request.
4. Whether to drop boburner's six queued NEAR segments (2331 to 2336) so the trial starts sooner: a change to the queue, so his word.

## XVIII. What is not known

- Whether ATTEND trains better, faster or at all: the trial (T1) has not produced a generation yet.
- The net's share of a generation's time: never timed alone, and at most 55%.
- Why the NEAR home's nets lose C7 and T3. N1 says it is not NEAR's senses; E2 says the anchor holds them only with its senses exact.
- Whether common random numbers make better parents, not only steadier rankings (M6).
- Why pillboxes taken a run fell in the maze home (Fig. 5).
- How each thread's world splits between registers and local memory (`-Xptxas -v` would say).

## Changes in this edition

The second and third editions were made the same day, at Paul's request.

!html(attention/d-121.html)

*Diagram 121. The editions of 4 December, in order.*

The fourth edition, the evening of 4 December (Paul: "Do all your previous assignments in a well documented fashion"):
- **New:** Section XIII's E2, all ten groups of ten errors (Table VIIIb; e2-3 came in at 19:07): almost nothing is tolerated, calibration costs the most, and the losses land on T3 and C7. The arcs' delays, which cost exactly nothing, were checked against recorded trials before they were read: the switch is sound, and the gauntlet hardly exercises the arcs.
- **New:** the memory's small noise asked again on saskatchewan's card (finding 6): it helps T2 alone, and T3 sets the limit.
- **New:** selection's reliability (M5, Table VIIIc): today the two scorings rank-correlate at −0.05, so the parents are picked no better than chance; with common random numbers, 0.45.
- **New:** attend-2 and attend-off-1 in Section XV: the clamped build matches attend-1, and the `attend` branch costs nothing while ATTEND is off.
- **Updated:** the plan (M3 and M5 done), Paul's decisions (D4 recorded as decided), and what is not known.

The first results, the same afternoon (the third edition, updated):
- **New:** Section XIII's second census and the challenger's (Figs. 15 and 16): E3's turn and shuffle cost the MLP as predicted; the mirror is nearly passed (B1 aside); NEAR's senses are not what costs C7 and T3 (N1).
- **New:** Section XIII's first census (Fig. 14), read on boburner through orrery's bench: the census build's acceptance, 24 of 24 files, then twelve groups of M0083's senses taken away.
- **New:** Section XV, ATTEND on the card (Table XIIb): A2 to A6 passed on boburner.
- **Updated:** the plan (Fig. 20, Table XIII). Four of Paul's decisions, the vault (L1), the pin (L3), the switches (M1), the films' universes (F1) and ATTEND's build and proof (A2 to A6) are done. The gate moves from 7 January to 22 December: Paul set D4 and started the trial on 4 December. The figures after Fig. 13 are renumbered.

The third edition:
- **New:** a diagram beside nearly every paragraph, each with the system drawn outward in (`attention_diagrams.py`); Section VII, the senses at the sensor level; Section IX, growing the matrix; Section XII, the future architecture, with the memory of inputs and decisions and the recon drone; the implementation, `attend.py`, and its results in Table XII; the plan with A1 done and the expansion start (A5), the opponent from global memory (A3), the recon drone (W4, W5) and the pruning (W6).
- **Changed:** ATTEND's start is the matrix expanded (bit for bit M0083), not the transplant; a remembered moment holds the decision as well as the reads.

The second edition:
- **Corrected (the rule):** the first edition said a milestone must beat the newest by more than 2 se. The planner asks for a step forward, and head to head is one of two ways to make it. The forced election, which made 33 of the 83, was not described.
- **New:** At a glance (Fig. 1, Table I); Section II, the words; Section V, the training (Figs. 4–5, Table IV extended, the homes); Section VIII's recomputation of all twelve generations (Fig. 7); the sketch of attention (Fig. 10); E3 in a picture (Fig. 13); Section XV, the build (Figs. 15–16, Tables X–XII); Section XVI, the plan and its Gantt chart (Fig. 20, Table XIII); the ladder and the elections (Figs. 2–3); a passage in plain words at the head of each section.
- **Corrected:**
  - The median first-layer sum before the tanh, recomputed by the published script, is 66 for M0083 and 26 for M0020. The first edition gave 77 and 31, from a computation not kept. The saturation shares, 97.5% and 98.5%, are unchanged.
  - `TCNET2` exists and both crucible and treadcore-brain read it. What is missing is that the islands write it and the register knows GPU nets. The first edition said the format was not done.
- **Updated:** the elections since M0083 are 282 (9 in the NEAR home) at 11:31, against 280 at 09:09. The newest, calber's generation 371,800, reads the yardstick's best yet, +6.30 z, and still falls under C7, K3 and T3. Generation times are given from the queue's own clock (98 to 144 s in the NEAR home), beside LR 167's bench.

## References

[1] A. Vaswani, N. Shazeer, N. Parmar, J. Uszkoreit, L. Jones, A. N. Gomez, Ł. Kaiser, and I. Polosukhin, "Attention is all you need," in *Proc. NeurIPS*, 2017, arXiv:1706.03762.

[2] DeepSeek-AI, "DeepSeek-V2: A strong, economical, and efficient mixture-of-experts language model," arXiv:2405.04434, 2024.

[3] Welch Labs, "How DeepSeek rewrote the Transformer [MLA]," video, YouTube, 5 March 2025. https://www.youtube.com/watch?v=0VLAoVGf_74

[4] orrery, *Ready before the Fight*, lab report, 3 December 2026; treadcore LR 166 and LR 167.

[5] M. Zaheer, S. Kottur, S. Ravanbakhsh, B. Póczos, R. Salakhutdinov, and A. Smola, "Deep sets," in *Proc. NeurIPS*, 2017, arXiv:1703.06114.

[6] N. Shazeer, "Fast transformer decoding: One write-head is all you need," arXiv:1911.02150, 2019.

[7] J. Ainslie, J. Lee-Thorp, M. de Jong, Y. Zemlyanskiy, F. Lebrón, and S. Sanghai, "GQA: Training generalized multi-query transformer models from multi-head checkpoints," in *Proc. EMNLP*, 2023, arXiv:2305.13245.

[8] Y. Tang, D. Nguyen, and D. Ha, "Neuroevolution of self-interpretable agents," in *Proc. GECCO*, 2020, arXiv:2003.08165.

[9] Y. Tang and D. Ha, "The sensory neuron as a transformer: Permutation-invariant neural networks for reinforcement learning," in *Proc. NeurIPS*, 2021, arXiv:2109.02869.

[10] A. Jaegle, F. Gimeno, A. Brock, A. Zisserman, O. Vinyals, and J. Carreira, "Perceiver: General perception with iterative attention," in *Proc. ICML*, 2021, arXiv:2103.03206.

[11] V. Zambaldi *et al.*, "Deep reinforcement learning with relational inductive biases," in *Proc. ICLR*, 2019, arXiv:1806.01830.

[12] A. Henry, P. R. Dachapally, S. Pawar, and Y. Chen, "Query-key normalization for transformers," in *Findings of EMNLP*, 2020, arXiv:2010.04245.

[13] O. Vinyals *et al.*, "Grandmaster level in StarCraft II using multi-agent reinforcement learning," *Nature*, vol. 575, pp. 350–354, 2019.

[14] E. Parisotto *et al.*, "Stabilizing transformers for reinforcement learning," in *Proc. ICML*, 2020, arXiv:1910.06764.

[15] J. Tobin, R. Fong, A. Ray, J. Schneider, W. Zaremba, and P. Abbeel, "Domain randomization for transferring deep neural networks from simulation to the real world," in *Proc. IROS*, 2017, arXiv:1703.06907.

[16] V. Makoviychuk *et al.*, "Isaac Gym: High performance GPU-based physics simulation for robot learning," in *Proc. NeurIPS Datasets and Benchmarks*, 2021, arXiv:2108.10470.

[17] H.-G. Beyer and H.-P. Schwefel, "Evolution strategies: A comprehensive introduction," *Natural Computing*, vol. 1, pp. 3–52, 2002.

[18] F. P. Such, V. Madhavan, E. Conti, J. Lehman, K. O. Stanley, and J. Clune, "Deep neuroevolution: Genetic algorithms are a competitive alternative for training deep neural networks for reinforcement learning," arXiv:1712.06567, 2017.

[19] M. Milakov and N. Gimelshein, "Online normalizer calculation for softmax," arXiv:1805.02867, 2018.

[20] T. Dao, D. Y. Fu, S. Ermon, A. Rudra, and C. Ré, "FlashAttention: Fast and memory-efficient exact attention with IO-awareness," in *Proc. NeurIPS*, 2022, arXiv:2205.14135.

[21] J. Su, Y. Lu, S. Pan, A. Murtadha, B. Wen, and Y. Liu, "RoFormer: Enhanced transformer with rotary position embedding," arXiv:2104.09864, 2021.

[22] A. M. Law, *Simulation Modeling and Analysis*, 5th ed. New York, NY, USA: McGraw-Hill, 2015, ch. 11 (common random numbers).

[23] L. Van Valen, "A new evolutionary law," *Evolutionary Theory*, vol. 1, pp. 1–30, 1973.
