# The Brain, Part 6 of 12: The Census 2.6 Times Faster, a Run Until Stopped, the Own Route Fixed for Big-Lizard, and a Learned Tank Designed and Begun

*Paul Richeson · Lab Report — IEEE Format · 26 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Part 6 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 90 to 96, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

<!-- form:g1 -->

!html(treadcore-brain-6/form/g1.html)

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

!html(treadcore-brain-6/form/seal.html)

**TL;DR.** On 26 October the census that judges treadcore's brain became 2.6 times faster with every match the same, and a run was built to read censuses until stopped. The dodge's forecast along the tank's own route, −6.48 ± 1.56 on big-lizard's 10 seeds, was fixed to work ashore only and turned on; a learned tank was designed in Rust and its phase 0 built; dodge_horizon 2 passed two held-out reads, +1.82 and +1.66 a seat.

**Question.** How can the census that tunes treadcore's brain be made faster without changing a single match, and how should a tank that learns be built beside it?

**Summary.** A profile found 58% of a census's busy time in World::visible_to. Four exact changes, each side's eyes gathered once, the nearest tiles read in rings, site lists kept per map state and an integer heap, cut the bots' time a seat-tick from 64.5 to 20.2 microseconds and the test census from 125.8 s to 48.7 s, 2.6 times, with every team line the same on the Mac and the census machine; two other tries saved nothing and were taken out. The run, ledger.py, suggest.py and converge.sh, fits each weight's curve from every census, plays 12 trials a generation on fresh seeds, and reads anything past two errors twice more on 400 seeds; its first fit took 59 censuses of 51 weights. The dodge's forecast along the tank's own route cut the test census to 38.9 s but read −6.48 ± 1.56 on big-lizard's 10 seeds; 120 seeds read −0.97 ± 0.66, a probe found the two forecasts part most at sea, and the own route, now ashore only (41.4 s), passed three reads and is on by default. Section 95 designed an all-Rust learned tank: about 100 senses as a compass, a small net, evolution on the CPUs first, milestones 0 to 8. Phase 0 built it, 101 senses and 14,068 weights at 7.8 microseconds a decision; a random team read −19.30 ± 0.36 a seat, as expected. dodge_horizon 2 read +1.82 ± 0.27 and +1.66 ± 0.29 on two held-out reads of 400 seeds: a candidate for Paul.

!html(treadcore-brain-6/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later sections of the book and orrery's reports changed much of what this part set. dodge_horizon 2 became the default the same evening, on Paul's word, "Accept the new defaults" (Section 97, 26 October, part 7), and did not stay: the first automatic promotion took it from 2.0 to 1.083 (Section 119, 28 October, part 9). dodge_own_route stayed on, and no later section read big-lizard's forecast again. The run never promoted a weight of its own: its first night played 30 generations, 380 censuses, with no candidate (Section 101, 27 October, part 7); its planning moved to one queue for the fleet (Section 110, 28 October, part 8), and the first promotion came from a fleet trial in orrery's auto mode (Section 119). Of Section 90's plan, the Python bridge and ONNX were never built: behavior cloning was trained in Rust with Burn on calber's GTX 1080 Ti, and its best clone read level with the evolved net, not above it (Sections 106 and 108, 28 October, part 8). The GPU node was that 1080 Ti on Ubuntu 24.04, not the 4060 Ti on 26.04 (orrery's *A CUDA Node for the Fleet*, 28 October 2026); and the census machine's 4060 Ti, said here to need a glibc that Alpine lacks, ran CUDA under Alpine through an Ubuntu sandbox (*Alpine CUDA Mode* and *Two Worlds on One Kernel*, 4 December 2026). The learned tank passed phase 1 at 95.2% (Section 97), but its trained team read 3.17 below a random net in a match. Its senses grew from 101 to 133, 143 and 160, and were locked at 71 (Section 168, 4 December, part 12), in a net of two layers of 48 bred by evolution on the fleet's cards, not taught (orrery's *The Net, Explained*, 7 December 2026). The Gladiator, crucible's world champion brought into the game, still read −2.53 ± 1.21 a seat under the defaults (Section 138, 4 November, part 11).

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** Our robot tanks are judged by a contest: many games played inside a computer, and a count of who scores more. This day the contest was made more than twice as fast, and every game came out exactly the same, only sooner. A helper was built that runs contests all night and suggests which knobs to try next. A shortcut for guessing where a tank will drive looked bad on one island map; looking closer, it went wrong at sea, so now it is used only on land. Then Paul asked for a tank that learns by itself. It was given senses, like a compass that glows brighter when something is near, and a tiny brain of numbers. A brand-new brain plays badly, as expected. And one knob, waiting longer before running from a shell, won clearly. (Figs. P1 and P2.)

!html(treadcore-brain-6/form/pass1.html)

**For everyone.** The census plays whole matches with no window, as fast as the CPU goes: a 900-second match is 18,000 ticks. A profile found 58% of the time asking who can see what. Gathering each side's eyes once, reading tiles in rings, keeping short lists and a cheaper heap cut the bots' time a seat-tick from 64.5 to 20.2 microseconds, with every match the same to the character. The run then reads censuses until stopped: a ledger of every census, a fit of each weight's curve, twelve trials a generation, and any winner read twice more on 400 fresh seeds. The dodge's forecast along the tank's own route was cheaper but cost big-lizard on 10 seeds; at sea the two forecasts part most, so it now works ashore only, and is on. A learned tank was designed in Rust, and phase 0 built: a random net loses, as it should. dodge_horizon 2 passed both held-out reads. (Figs. P3 and P4.)

!html(treadcore-brain-6/form/pass2.html)

**For the engineer.** A census reads d, the trial team's score less the others' a seat, with error e, the spread of its n seeds over √n; z = d / e counts past 2. The speed-up is S = 125.8 / 48.7 ≈ 2.6, the test census's seconds before over after. The ring read stops at ring k once the n-th nearest tile is nearer than k + 0.5: a tile in ring k is at least k − 0.5 away. The run fits d as the sum of a x + b x² over the weights set, x = log₂(v ÷ v₀) for a value v and its default v₀, each census weighted 1 / e². A tank feels s = 1 / (1 + r / 8) for a thing r tiles off; its net has N, the sum of i × o + o over layers of i inputs and o outputs, 101, 64, 64 and 52: N = 14,068. (Figs. P5 and P6.)

!html(treadcore-brain-6/form/pass3.html)

<!-- /form:passes -->

## 90. A learned brain: a study, 26 October

<!-- form:map1 -->

!html(treadcore-brain-6/form/map1.html)

<!-- /form:map1 -->

Paul: "If we were to use CUDA, or some sort of Mac- or PC-based hardware
acceleration, is there a way to define this such that we start
training a normal AI neural network given our current reward system?
Perhaps we need some simple, low-effort rewards, like moving to the
center of the map and shooting ammo with hits. It needs rewards in
order to find how to aim. Write a lab report about this. Perhaps we can
consider training this faster on a GPU." Then: "I can also spin up some more
CPUs." A study; nothing built or run.

<!-- form:s1 -->

!html(treadcore-brain-6/form/s1.html)

<!-- /form:s1 -->

### Yes, and the pieces are mostly here

| A learning setup needs | treadcore has |
| --- | --- |
| an environment that steps without a window | `treadcore-sim`'s `World`, headless and deterministic by seed (the census plays it) |
| an observation | `Observation` (`treadcore-sim`): the tank, every tank in sight, shells in flight, depots, pillboxes, mines, structures, boats, nearest forest and pads, the map's size |
| actions | `Command`: `Move { to }`, `FireDirect { at }`, `FireIndirect { at }`, `Launch`, `Deploy`, `Stop`, `Respawn`, and the rest |
| rewards | `ledger::Tally::hear` counts direct hits, pillbox damage and captures, defenses, kills and deaths from the sim's events, tick by tick (LR 84) |
| opponents | the scripted brain at any weights, the personalities, the skill dial (LR 67) |
| a judge | the census and `make families`, unchanged |

*[Correction, 8 December 2026: This part's LR numbers are the book's sections: LR 90 to 96 are in this part; LR 24 and 25 are in part 2 (sections 24 to 42, 18 to 19 October); LR 53 and 57 are in part 3 (43 to 61, 19 to 21 October); LR 67 and LR 71 are in part 4 (62 to 77, 21 to 24 October); LR 84, 86, 88 and 89 are in part 5 (78 to 89, 24 to 26 October). CENSUS.md is treadcore's census document, not a part of the book.]*

<!-- form:s2 -->

!html(treadcore-brain-6/form/s2.html)

<!-- /form:s2 -->

What is missing: a bridge from the Rust sim to a trainer, the
observation turned into a fixed array, the actions into a fixed set,
and a `Brain` that runs a trained network.

<!-- form:g2 -->

!html(treadcore-brain-6/form/g2.html)

<!-- /form:g2 -->

### Where the time goes: the CPU, not the GPU

The census machine plays about 625 ticks a second a thread with
sixteen seats, scripted brains thinking included (110 seeds, three
matches a seed, 18000 ticks a match, in 6.6 minutes on 24 threads).
At a decision every 4 ticks (5 a second), 24 threads give about 60,000
seat decisions a second, roughly 200 million an hour if every seat
learns.

<!-- form:s3 -->

!html(treadcore-brain-6/form/s3.html)

<!-- /form:s3 -->

A network for this game is small: a few hundred inputs, two layers of
256, a few outputs. Its forward pass is microseconds on a CPU. The
training update (PPO over a batch of a few hundred thousand decisions)
is where a GPU helps: a few times faster than the CPU for a network
this size. On a Mac, PyTorch runs on the Apple GPU through Metal (the
`mps` device); on a PC with an NVIDIA card, CUDA. Either is enough.
GPU simulators (Isaac Gym, Brax) are fast because the game itself runs
on the GPU; that would mean writing the sim again, and is not worth it.

<!-- form:g3 -->

!html(treadcore-brain-6/form/g3.html)

<!-- /form:g3 -->

<!-- form:b1 -->

!html(treadcore-brain-6/form/b1.html)

<!-- /form:b1 -->

So the speed of training is the speed of the sim: **more CPUs is the
lever, and it scales nearly linearly.** A GPU is a convenience for the
update step. Paul's extra CPUs help both the census and training.

<!-- form:g4 -->

!html(treadcore-brain-6/form/g4.html)

<!-- /form:g4 -->

### The rewards: dense and simple first, the census's score last

A network starting from nothing fires at random and almost never hits,
so a hit reward alone teaches nothing for a long time. Paul's
instinct is the standard answer: shaped rewards that pay small steps.
Proposed, each a scalar (the weights rule), all per seat per decision:

<!-- form:s4 -->

!html(treadcore-brain-6/form/s4.html)

<!-- /form:s4 -->

| Reward | Worth | Why |
| --- | --- | --- |
| a direct hit on a hostile tank | +1 | the aim; from `Tally::hear` as LR 84 counts it |
| a shell fired that hits nothing | -0.05 | ammunition has a price, so it learns when not to fire |
| closer to the objective | potential-based: +0.01 times the drop in distance to the nearest neutral or hostile pillbox (or the map's center) | Paul's "move to the center"; potential-based (Ng, Harada and Russell 1999), so it cannot pay for circling and does not change what is best in the end |
| armor lost | -0.01 a point | stay alive |
| a kill | +3; a death -3 | |
| the LR 84 rewards | as the census scores them | pillboxes, defenses, every neutral |
| the match | +10 a win | the census's own objective |

The shaping terms are annealed to zero over training, so what the
network ends up optimizing is the census's score. LR 86 showed a
reward can be gamed (shelling pillboxes earned most of a +7.19); the
census with `CENSUS_REWARDS=0` beside it stays the check.

<!-- form:g5 -->

!html(treadcore-brain-6/form/g5.html)

<!-- /form:g5 -->

### Aim: learn it from the scripted brain first

The scripted brain already aims, leads, dodges and kites. Behavior
cloning (supervised learning of its command from its observation) over
a few million decisions from census games gives a network that moves
and shoots like today's bot in an hour or two of training. Reinforcement
learning (PPO) then starts from that network, not from random. AlphaStar
began this way; it saves most of the cold start, and aiming above all.

<!-- form:s5 -->

!html(treadcore-brain-6/form/s5.html)

<!-- /form:s5 -->

For aim itself, the action is a target from a short list (the k
nearest hostile tanks and pillboxes, or none) and a lead: an offset in
the target's own frame, two numbers, which is what a gunner learns.
A hit is then a reward the network can find.

<!-- form:g6 -->

!html(treadcore-brain-6/form/g6.html)

<!-- /form:g6 -->

### The observation and the actions

- **Observation**, egocentric and fixed: the tank (armor, shells,
  mines, reload, heading, speed, afloat); the 8 nearest hostile tanks
  and the 4 nearest allies (offset, velocity, armor, reload); the 8
  nearest pillboxes (offset, owner, health); shells landing within 4 s
  (offset, time to land); a 32 x 32 tile window of terrain around the
  tank (a small convolution); the direction to the map's center and to
  the base. About 300 numbers and the window.
- **Actions**, at 5 a second: a move (8 headings, or hold), a gun
  (target from the list, or hold) and its lead, the indirect gun the
  same way. Building, drones and the squad stay with the scripted
  brain at first: the network drives and shoots, the commander
  decides the rest. Later the network can pick the commander's goal.

<!-- form:s6 -->

!html(treadcore-brain-6/form/s6.html)

<!-- /form:s6 -->

### The plan, in steps (each recorded as usual)

1. **A bridge**: a Rust crate (`treadcore-gym`) with PyO3 bindings, a
   vectorized environment of many worlds a process, each seat's
   observation as a NumPy array, actions in, rewards out (the
   Gymnasium and PettingZoo interfaces). Measure decisions a second.
2. **Behavior cloning** from census games of the scripted brain.
   Check: the cloned brain, as a `Brain` in Rust (the network exported
   to ONNX and run by `tract`, pure Rust), against the defaults in a
   census. Expected: below, by little.
3. **PPO**, against a pool of opponents: the scripted brain at the
   skill dial's 0.3, then 0.6, then 1, then the personalities and
   earlier copies of itself (self-play with a league, so it cannot
   win by beating only its last self). Sample Factory or CleanRL as the
   trainer.
4. **Judged by the census**, the same rule as any change: two held-out
   reads past two errors above, no map past two below, the families
   held, the old score beside the new.

<!-- form:s7 -->

!html(treadcore-brain-6/form/s7.html)

<!-- /form:s7 -->

**Costs.** Step 1, a day of code. Step 2, an hour of games to collect
and an hour to train. Step 3 at 60,000 decisions a second: 100 million
decisions in about half an hour on the census machine, a billion in
about five hours, if the bridge keeps the sim's pace (a network called
from Python each decision may halve it; step 1 measures it). Games of
this kind have needed billions of decisions to pass a hand-built bot:
a day or more of the machine, less with more CPUs.

<!-- form:g7 -->

!html(treadcore-brain-6/form/g7.html)

<!-- /form:g7 -->

<!-- form:b2 -->

!html(treadcore-brain-6/form/b2.html)

<!-- /form:b2 -->

**What could go wrong.** A network that games a reward (the reason the
old score stays beside the new). One that beats the defaults on a map
or two and loses the rest (every map read). One too strong or strange
for a person (the skill dial, LR 67, must still apply). And the
scripted brain's strengths may be hard to pass: ninety sections of
measured behavior. The census will say.

<!-- form:g8 -->

!html(treadcore-brain-6/form/g8.html)

<!-- /form:g8 -->

**Next**: Paul to choose whether to start step 1, and on which machine.

<!-- form:g9 -->

!html(treadcore-brain-6/form/g9.html)

<!-- /form:g9 -->

## 91. The census 2.6 times faster, every match the same, 26 October

<!-- form:map2 -->

!html(treadcore-brain-6/form/map2.html)

<!-- /form:map2 -->

Paul: "We have CPU, but we can also install some CUDA on Copal and
perhaps adjust the brain to simulate much faster. If it won't be
faster, then just keep with CPU," then "Nice findings and reductions.
Continue to refactor. I like these speedups."

<!-- form:s8 -->

!html(treadcore-brain-6/form/s8.html)

<!-- /form:s8 -->

**Where the time went.** macOS `sample` on a census on the Mac (every
map, 300 s): `World::visible_to` took 58% of the busy time. It is
asked for every shell (twice), drone, tank and boat each seat's
observation holds, each tick, and each time walked every tank and
drone asking `allied`, itself two searches of the player list.

<!-- form:g10 -->

!html(treadcore-brain-6/form/g10.html)

<!-- /form:g10 -->

**The rule for a speed-up**: the same matches. The check is a census
of 6 seeds from 170000, every map, 300 s, 3 respawns (18 matches),
whose every team line and meter line (scores, kills, hits, dodges,
spending, the squad's seconds by task, postures) must match this
morning's binary to the character, the meter's own timing alone apart.
Every step below passed it; `make families` then held with every count
as this morning (the duel 314 of 400, the guarded base 326 of 400, the
ready gun 836 of 1000); the sim's and brain's tests pass.

<!-- form:g11 -->

!html(treadcore-brain-6/form/g11.html)

<!-- /form:g11 -->

<!-- form:b3 -->

!html(treadcore-brain-6/form/b3.html)

<!-- /form:b3 -->

| Step | What | Bots' time a seat-tick |
| --- | --- | --- |
| before | | 64.5 us |
| the eyes | `World::eyes`: a side's tanks and drones with their reach, gathered once an observation; `seen_by` tests a point against them | 26.9 us |
| the rings | `Map::nearest_tiles`: forest and water read in rings outward, stopping once no further ring can hold a nearer tile (a tile k rings out is at least k - 0.5 off); the n nearest by (distance, row order), which is the old stable sort | 22.5 us |
| the heap | `route_by`'s open list: f as its bits (never negative, so the same order), the heap kept between searches | 21.9 us |
| sites and radar | pads and banks (few on most maps) kept as a list per map state (`Map::sites`, keyed as the route cache is); a seat's data centers gathered once | 20.2 us |

The test census: 125.8 s before, **48.7 s after, 2.6 times**; the
bots' part 3.19 times. Two tries changed nothing measurable and were
taken out: regions joined in place as ground opens (702 flood fills a
census, not the cost), and the danger of a `Move`'s route marked once
(the search's size, not its pricing, is the cost).

<!-- form:s9 -->

!html(treadcore-brain-6/form/s9.html)

<!-- /form:s9 -->

New tests: `the_ring_read_finds_what_the_whole_square_did` (3000
points against the old scan, every terrain, pads, banks, edges, radii
to past the map, n from 0 to all, the map edited under the kept
lists). Each check was itself checked by breaking the code it guards
(the ring bound a tile looser; the site key without the edits): the
test failed both times.

<!-- form:g12 -->

!html(treadcore-brain-6/form/g12.html)

<!-- /form:g12 -->

<!-- form:b4 -->

!html(treadcore-brain-6/form/b4.html)

<!-- /form:b4 -->

**Where it goes now**: route search, about 40%. 25% is the dodge's
forecast (`Dodge::hold_fire` asks `drive_path`, which asks the full
route to the errand's end to use its first seconds), 15% the sim's
route for each `Move`. Neither can be made cheaper without sometimes
another route of the same cost, which changes matches (a recorded
replay depends on them): that is a change to play, read by a census
(LR 92).

<!-- form:g13 -->

!html(treadcore-brain-6/form/g13.html)

<!-- /form:g13 -->

**CUDA**: the census machine's GPU is an RTX 4060 Ti on Alpine with
NVK. CUDA needs NVIDIA's driver and glibc; Alpine has neither. And
the census would not use it: its time is branching logic, routes and
per-tank rules, not arithmetic over arrays. The GPU is for training a
network (LR 90), from a glibc system on that card.

<!-- form:g14 -->

!html(treadcore-brain-6/form/g14.html)

<!-- /form:g14 -->

**Deployed**: the census machine moved onto this code between two of
the day's censuses. Every census builds its own binary, and the
matches are the same, so the day's results are unchanged; only its
hours are fewer.

<!-- form:g15 -->

!html(treadcore-brain-6/form/g15.html)

<!-- /form:g15 -->

## 92. The run: a ledger, a fit, and the census until stopped, 26 October

<!-- form:map3 -->

!html(treadcore-brain-6/form/map3.html)

<!-- /form:map3 -->

Backlog 69. Paul: "Is there a way to make the census write lots
that give suggestions that can be picked up and used to adjust the
next generation of runs? We essentially want a method to just start
computing at nighttime, which runs censuses to converge the values,"
then "So night and day need to be consolidated. We just want to have
a run, a way for it to choose eventually from all of the variables,
doing your methods of analyzing them."

<!-- form:s10 -->

!html(treadcore-brain-6/form/s10.html)

<!-- /form:s10 -->

**The ledger** (`scripts/ledger.py`, `make ledger`): every census on a
machine, one row: host, stamp, commit (new in `run.env` from today,
a + for uncommitted source), the frozen binary's hash, seeds, first
seed, seconds, map, respawns, the trial's and baseline's weights, the
difference a seat, its error, z, and each map's. `--merge` joins
machines' ledgers without pooling a census across them. On the census
machine at 10:45: 87 censuses since 22 October.

<!-- form:g16 -->

!html(treadcore-brain-6/form/g16.html)

<!-- /form:g16 -->

**The fit** (`scripts/suggest.py`): each census against today's
defaults (since their last change, 18:13 on 25 October) gives d and
se for the weights it set. A weight at v is x = log2(v / default),
-1 at half and +1 at double. d is fit as the sum over weights of
a x + b x^2, weighted by 1 / se^2, with a ridge of one: a response
surface, each weight's curve read from the screens and searches alone
and in company. Each generation, 12 trials: every weight at its
curve's top where that is past two errors (none yet: the defaults sit
at the top, LR 88), with it less one weight; trials past 1.5 errors on
55 seeds read again on fresh seeds (successive halving); each weight's
half and double not yet read alone (up to half the generation);
draws from the fit's uncertainty (Thompson sampling), four weights a
draw. Weights from 0 to 1 stop halfway to 1; switches, the skill dial
and the score's own blend are left out. Its first fit, at 10:45: 59
censuses, 51 weights; it asked again for coming_r at half (z +1.80),
column_past at half (+1.77) and bridge_soft at half (+1.60).

<!-- form:g17 -->

!html(treadcore-brain-6/form/g17.html)

<!-- /form:g17 -->

<!-- form:b5 -->

!html(treadcore-brain-6/form/b5.html)

<!-- /form:b5 -->

**The run** (`scripts/converge.sh`, `make converge`): generation after
generation until stopped or `UNTIL`, fresh seeds each (SEED0 + g *
10000). Any census past two errors above with no map past two below
is read at once twice more, 400 seeds each on seeds no step saw; both
must pass, then `make families`, then Paul. Its rule is written to
NOTES before it plays; it changes no default. Tested on the Mac (two
seeds of 60 s, four minutes, 36 generations): the ledger, the fit,
the reads, the held-out pairs and the stop all ran; its censuses were
removed after.

<!-- form:s11 -->

!html(treadcore-brain-6/form/s11.html)

<!-- /form:s11 -->

**The day folded in.** The day's queue (LR 89) stopped after stage 1's
half ends; its rows are in the ledger, and the run takes up the rest:
the double ends, the reads again (stage 2), and the search (in place
of SPSA, whose single direction the fit replaces).

<!-- form:g18 -->

!html(treadcore-brain-6/form/g18.html)

<!-- /form:g18 -->

<!-- form:b6 -->

!html(treadcore-brain-6/form/b6.html)

<!-- /form:b6 -->

**Why a census is quick** (Paul: "Why would a simulation go so fast?").
The matches are simulated, not played in real time: a 900 s match is
18000 ticks computed as fast as the CPU goes, with no window, about
6 s each on the census machine since LR 91. *[Correction, 8 December 2026: Section 90's census was 330 matches of 18,000 ticks in 6.6 minutes on 24 threads: 396 × 24 / 330 = 28.8 s of a thread a match (LR 71 measured 23 s of CPU a match). LR 91 made the test census 2.6 times faster, which gives about 28.8 / 2.6 = 11 s a match, not 6; 6 s would be 4.8 times. Section 104 (27 October, part 7) later gives saskatchewan, the census machine, a 55-seed census in about 100 seconds: 165 matches on 24 threads, about 14.5 s a match. Section 95's costs of full matches use the same 6 s, so a generation of 96 nets on 4 seeds is nearer 3 minutes than 2.]* A census of 55 seeds is
165 matches over 24 threads; a job of one seed (55 split 24 ways)
ends in 18 s. Every match still runs its 900 game seconds ("over false
at 900 s" in each log).

<!-- form:g19 -->

!html(treadcore-brain-6/form/g19.html)

<!-- /form:g19 -->

**Checked on the census machine**: one of the day's rows played again
on the binary before LR 91 and the one after, 4 seeds of 300 s, 12
matches: every team line the same. The speed-up is the same matches on
x86 as on the Mac.

<!-- form:g20 -->

!html(treadcore-brain-6/form/g20.html)

<!-- /form:g20 -->

## 93. The dodge's forecast along the tank's own route: off, for one map, 26 October

<!-- form:map4 -->

!html(treadcore-brain-6/form/map4.html)

<!-- /form:map4 -->

Backlog 71. Paul: "Faster route search with census," then "Start
the run and do the route search."

<!-- form:s12 -->

!html(treadcore-brain-6/form/s12.html)

<!-- /form:s12 -->

The dodge forecasts a drive every tick a shell is coming
(`Dodge::hold_fire`, `release`): `drive_path` asked `route_kept` for
the route to where the tank is going, a fresh A* each time the tank
crossed a tile: a quarter of a census (LR 91). `dodge_own_route`
(thresholded at 0.5): at 1, a drive to where the tank's route already
ends follows that route, its waypoint and the rest, as the world will
drive it, with no search (`drive_path_by`). It ships at 0, against
the habit since 20 October of shipping on: at 1 the defaults would
move under the run (LR 92), whose table reads every census against
them. At 0 every match is the same as before (the 18-match check).
Every team at 1, the test census on the Mac: 47.8 s to 38.9 s, the
bots 20.0 to 15.8 us a seat-tick.

<!-- form:g21 -->

!html(treadcore-brain-6/form/g21.html)

<!-- /form:g21 -->

<!-- form:b7 -->

!html(treadcore-brain-6/form/b7.html)

<!-- /form:b7 -->

**The census** (`build/route/` on the census machine, rule in its
NOTES first): 1 against the defaults, 110 seeds from 170000, every map:

| | Read |
| --- | --- |
| every map | -0.53 +/- 0.48 |
| big-lizard | **-6.48 +/- 1.56** |
| atlantic | +1.26 +/- 0.85 |
| generated | +1.43 +/- 1.82 |
| europe | -1.26 +/- 0.89 |
| the other seven | inside one error and a half |

The rule kept it on unless the whole or any map read past two errors
below. Big-lizard does, at z -4.2, more than chance among twelve maps
gives. **It stays off; no default changes.** *[Correction, 8 December 2026: Twelve maps above: the census reads eleven, not twelve: this section's table names four and "the other seven", and MAP=all is the ten map files under maps/ (the world map left out) and a generated map, "the eleven maps of LR 71" in scripts/common.sh; 110 seeds over eleven maps is the 10 seeds a map that big-lizard and the generated maps had. C4 and lesson 7 say twelve too. The verdict stands: a z past 4.2 either way comes by chance about 3 times in 100,000 a map, 3 in 10,000 among eleven.]* Expected inside the
noise, a little above as likely as below: held for the whole, missed
on big-lizard. Why big-lizard is not known: the own route is the
world's, with pillboxes' reach priced in, so where the world's route
and the plain one part (a detour round guns, or a boat's crossing),
the forecast now sees a different drive, and the dodge decides
differently. To look at before it is tried again: a scenario on
big-lizard, and the forecast compared both ways where they part.

<!-- form:s13 -->

!html(treadcore-brain-6/form/s13.html)

<!-- /form:s13 -->

The sim's own search for each `Move` (15% of a census, LR 91) is the
same for every team, so the census's pairing cannot read a change to
it; a change there would be read as two censuses of the same trial on
two binaries, a weaker test, and is not started.

<!-- form:g22 -->

!html(treadcore-brain-6/form/g22.html)

<!-- /form:g22 -->

Found and fixed the same day: the own route ashore only, read again on
110 seeds every map, on big-lizard alone and on the generated maps,
and on by default (LR 94, part C).

<!-- form:g23 -->

!html(treadcore-brain-6/form/g23.html)

<!-- /form:g23 -->

## 94. How it works: a primer on the faster census, the route forecast and the run, 26 October

<!-- form:map5 -->

!html(treadcore-brain-6/form/map5.html)

<!-- /form:map5 -->

Paul: "Find why big-lizard costs and fix the route search. Also give
me a reading link to explain big-lizard. Also write out your
implementation in the lab report. Be detailed, and also give me
introductory information and teach the needed lessons."

<!-- form:s14 -->

!html(treadcore-brain-6/form/s14.html)

<!-- /form:s14 -->

This section is for reading start to finish. Part A teaches the ideas
the day's work rests on. Part B is the implementation, change by
change, with what each one does in the code and how it was checked.
Part C is big-lizard: why the forecast cost there, the fix, and the
reads. Part D is the lessons. The map is drawn and explained at
https://claude.ai/artifact/Mias4vtFMwmMM6Fqsd6wsa.

<!-- form:s15 -->

!html(treadcore-brain-6/form/s15.html)

<!-- /form:s15 -->

### A. The ideas

**A1. A tick, and why a match is quick.** The world advances in ticks,
20 a second (`TICK_HZ`). A tick moves every tank and shell, fires
every ready gun, and asks every bot what it wants (`run_bots`). A
900 s match is 18,000 ticks. Nothing waits for a clock: with no window
the census computes ticks as fast as the CPU goes, so a match takes a
few seconds. "Fast" means fewer CPU instructions a tick, never a
shorter match.

<!-- form:s16 -->

!html(treadcore-brain-6/form/s16.html)

<!-- /form:s16 -->

**A2. The census, and what its numbers mean.** A census plays the
trial team (the weights under test) against two baseline teams on the
same map from the same start, three times a seed, so each team takes
the trial seat once (the fair census, LR 24). Its reading is the trial
team's score less the others', a seat, averaged over the seeds. The
standard error (se) is how much that average would move if the census
were run again on other seeds: the spread of the seeds' differences
over the square root of their number. z is the reading over its se.
"Past two errors" means |z| > 2: chance alone gives that about one
time in twenty. Every census since LR 24 has been read this way.

<!-- form:g24 -->

!html(treadcore-brain-6/form/g24.html)

<!-- /form:g24 -->

**A3. Determinism.** A seed fixes every random draw, so a seed plays
the same match every time, to the bit, on one machine with one binary.
That is what makes a pairing work (both sides meet the same luck), and
it is the test for a speed-up: if the new binary's matches are the
same, character for character, it computes the same game, only faster.
Two machines of different kinds (the Mac's ARM, the census machine's
x86) round some float operations differently, so the same seed can
play a different match on each (CENSUS.md section 5).

<!-- form:g25 -->

!html(treadcore-brain-6/form/g25.html)

<!-- /form:g25 -->

**A4. A profile.** A sampling profiler (macOS `sample`) stops the
program about a thousand times a second and records which function it
is in and who called it. Over 20 s that is a fair picture of where
time goes. Two traps: the compiler inlines small functions into their
callers, so their time shows under the caller's name; and the linker
merges identical machine code, so some time shows under a merged name
(`<deduplicated_symbol>`). The cure for both is the call tree: who
called the unnamed thing.

<!-- form:g26 -->

!html(treadcore-brain-6/form/g26.html)

<!-- /form:g26 -->

<!-- form:b8 -->

!html(treadcore-brain-6/form/b8.html)

<!-- /form:b8 -->

**A5. A route: A\* over tiles.** A tank told to move is given a route
by `Map::route_by`, an A\* search. A\* keeps an "open list" of tiles to
look at, always taking the one with the least f = g + h: g the cost of
the cheapest way found to it, h an estimate of the rest (here the
straight distance times 0.6, the cheapest terrain's cost, so it never
overestimates and the route found is a cheapest one). It looks at a
tile's eight neighbors, prices each step (terrain cost; 1.4142 for a
diagonal; the world adds danger near hostile guns and on known mines),
and stops at the goal. Two routes can cost the same; which one A\*
returns depends on the order it looks at tiles. That is why a faster
search that looks in another order can change a route, and with it a
match.

<!-- form:g27 -->

!html(treadcore-brain-6/form/g27.html)

<!-- /form:g27 -->

**A6. A cache, and its key.** A cache keeps an answer so the same
question is not worked out twice. Its key must hold everything the
answer depends on, or it returns a stale answer. The map's routes,
pads and banks depend on its cells, which change in play (a wall
built, a tree felled), so their key holds the map's identity and its
count of edits (`Edits`): any edit makes a new key. A clone of a map
gets a fresh identity, so two worlds never share an entry.

<!-- form:g28 -->

!html(treadcore-brain-6/form/g28.html)

<!-- /form:g28 -->

**A7. The dodge's forecast.** When a hostile shell is coming, the dodge
asks, for each shot and move the brain wants, where the tank will be
when the shell lands (`drive_path`): it plays the tank's own motion
forward, tick by tick, along a route (turning at `TANK_TURN`, braking
for corners, the ground's cost), and checks the path against the
splash (`clearance`). A shot turns the hull (a tank has no turret), so
it can carry the tank into the splash (`hold_fire`, LR 57); a move can
drive it there (`release`, LR 53). Until LR 93 the route it played
along came from a fresh search (`route_kept`) that leaves the guns
out.

<!-- form:g29 -->

!html(treadcore-brain-6/form/g29.html)

<!-- /form:g29 -->

<!-- form:b9 -->

!html(treadcore-brain-6/form/b9.html)

<!-- /form:b9 -->

**A8. A response surface.** To learn from many censuses at once, each
weight's effect is modeled as a curve: the reading d is the sum, over
the weights a trial set, of a x + b x², where x = log2(value /
default) (x = -1 at half, +1 at double). A weighted least-squares fit
(each census counts by 1 / se²) finds a and b for every weight; a
small ridge (a prior that a and b are near zero) keeps a weight read
once from swinging wildly. The curve's top within half and double is
that weight's best value, with an error of its own.

<!-- form:g30 -->

!html(treadcore-brain-6/form/g30.html)

<!-- /form:g30 -->

**A9. Thompson sampling and successive halving.** To choose the next
trials the fit draws each weight's curve at random from its
uncertainty and takes the drawn curve's top: weights the census knows
little about get tried, weights it knows well stay near their best
(Thompson 1933). Successive halving reads many trials cheaply (55
seeds) and reads again only those that look good (past 1.5 errors),
on fresh seeds (Jamieson and Talwalkar 2016; Hyperband). A read past
two errors is then read twice more, on 400 seeds each, before anyone
believes it.

<!-- form:g31 -->

!html(treadcore-brain-6/form/g31.html)

<!-- /form:g31 -->

### B. The implementation

**B1. The eyes (`World::eyes`, `World::seen_by`; treadcore-sim).** The
profile: `visible_to` 58% of busy time. `observe(p)` builds what player
p may see; for each shell (twice: where it is, where it lands), drone,
tank and boat it asked `visible_to(p, at)`, which walked every tank
and drone asking `allied(owner, p)`, and `allied` searches the player
list twice (`team_of`). With 16 players, 50 to 100 shells in flight
under the cowboy's spending (LR 86), and every seat every tick, that
is millions of list searches a second. Now `observe` first gathers p's
eyes once: each living allied tank and each allied drone with its
reach in the open and into forest (`Eye { pos, open, forest }`); then
each point is tested against that short list. The arithmetic is the
same (`TANK_VISION * 0.5`, `vision * 0.6`, the same `dist`), so every
answer is the same. `visible_to` and `tank_visible_to` keep their
signatures, now built on the eyes.

<!-- form:s17 -->

!html(treadcore-brain-6/form/s17.html)

<!-- /form:s17 -->

**B2. The rings (`Map::nearest_tiles`).** `observe` asks each tick for
the 8 nearest forest tiles within 20 (`forest_near`), the 32 nearest
pads, and the 12 nearest launch sites within 16 (`launch_sites`). The
old code read the whole square, (2r + 1)² tiles (1,681 at r = 20),
kept those within the radius, and sorted them all by distance (a
stable sort: equal distances in row order). The new code reads the
square in rings outward from the tank's tile. A tile in ring k is at
least k - 0.5 from the tank, because the tank is somewhere inside its
own tile; so once n tiles are in hand and the n-th nearest is closer
than k + 0.5, no tile further out can displace it, and the read stops.
The n nearest are kept by (distance, row index), which is the old
stable sort's order exactly, so the answer is the same list. In forest
the read stops after a few rings instead of 1,681 tiles.

<!-- form:g32 -->

!html(treadcore-brain-6/form/g32.html)

<!-- /form:g32 -->

**B3. Sites (`Map::sites`).** Pads and banks are few on most maps, so
the rings find none to stop on and read the whole square anyway. Each
is now also kept as a list of every such tile on the map, built once
per map state (the cache of A6), and when the list is shorter than the
square the read goes through the list instead. Again the same answer:
the same tiles, kept by the same order.

<!-- form:g33 -->

!html(treadcore-brain-6/form/g33.html)

<!-- /form:g33 -->

**B4. The radar.** For each drone not otherwise seen, `radar_sees`
searched every structure for a working allied data center in reach.
Now `observe` gathers the side's data centers once and tests each
drone against them.

<!-- form:g34 -->

!html(treadcore-brain-6/form/g34.html)

<!-- /form:g34 -->

<!-- form:b10 -->

!html(treadcore-brain-6/form/b10.html)

<!-- /form:b10 -->

**B5. The heap.** `route_by`'s open list compared f values as floats.
f is never negative, and for non-negative floats the order of their
bit patterns, read as unsigned integers, is the order of the floats
(IEEE 754), so the list now compares integers (`Open(u32, usize)`):
the same comparisons, the same routes, a little cheaper. The heap's
memory is kept between searches. 3%.

<!-- form:g35 -->

!html(treadcore-brain-6/form/g35.html)

<!-- /form:g35 -->

**B6. Two that did not pay.** Regions (which tiles can reach which)
were relabeled over the whole map whenever a tile changed whether it
can be driven: 702 times in the test census. Joining regions in place
as ground opens was exact (a test against a fresh labeling) but saved
nothing measurable. Marking the danger of a move's route once instead
of testing every gun at every tile was exact and saved nothing: the
search's size, not its pricing, is its cost. Both were taken out. A
profile says where time goes; only a timing says whether a change
saves it.

<!-- form:g36 -->

!html(treadcore-brain-6/form/g36.html)

<!-- /form:g36 -->

**B7. The checks.** (1) Identity: a census of 6 seeds from 170000,
every map, 300 s (18 matches) compared with this morning's binary line
by line, the timer apart. (2) The same on the census machine: one of
the day's rows on the old and new binaries, 12 matches. (3) `make
families`: every count the same. (4) Tests that compare the new code
with the old scan over 3,000 random points, every terrain, the map
edited under the cached lists. (5) Each test broken on purpose (the
ring bound one tile looser; the cache key without the edits) to see it
fail: a test that cannot fail checks nothing.

<!-- form:g37 -->

!html(treadcore-brain-6/form/g37.html)

<!-- /form:g37 -->

<!-- form:b11 -->

!html(treadcore-brain-6/form/b11.html)

<!-- /form:b11 -->

**B8. The run.** `scripts/ledger.py` reads every census folder into a
table (A8's data). `scripts/suggest.py` fits the surface and writes 12
trials: the best point if a curve's top is past two errors, the best
less one weight, reads again of trials past 1.5 errors on fewer than
110 seeds, each weight's half and double not yet read alone, and
Thompson draws of four weights each. `scripts/converge.sh` loops:
ledger, suggest, a census of 55 fresh seeds each, and two held-out
reads of 400 for any census past two errors with no map past two
below. Two faults found in its first hour, both now fixed and both
general lessons: `ls | head -1` under `set -o pipefail` dies with
SIGPIPE once there are enough folders that `head` closes the pipe
before `ls` finishes (exit 141; fixed with `sed -n 1p`, which reads
everything); and the run's own setting `RESUME` leaked into each child
census, which also reads `RESUME`, so every census tried to resume the
run's folder and failed at once (fixed by unsetting it; the run now
also stops after three failures in a row instead of spinning).

<!-- form:g38 -->

!html(treadcore-brain-6/form/g38.html)

<!-- /form:g38 -->

**B9. The own route (`drive_path_by`, `dodge_own_route`).** The dodge's
forecast searched a route every tick under fire: 25% of a census. The
world has already planned the route the tank is driving (`Tank::goal`,
the waypoint it is heading for, and `Tank::route`, the rest), and it
ends where the tank is going. So when the forecast asks for a drive to
exactly that end, it now plays the tank's motion along the tank's own
route: no search, and the drive the world will really make, guns and
mines priced in. Anywhere else (a dodge to a new point) it searches as
before. The weight `dodge_own_route` (thresholded at 0.5, in the
dodge's `tune` array as its ninth number) switches it; at 0 the code
takes the old path exactly, so every match is the same.

<!-- form:g39 -->

!html(treadcore-brain-6/form/g39.html)

<!-- /form:g39 -->

### C. Big-lizard

**C1. The map.** 256 by 256 tiles, 94% water, 60 islands. One island
of 2,615 tiles holds 13 of the 16 starts, 14 of the 16 depots and 12
of the 16 pillboxes; three players start on islets and must cross by
boat. Its matches mostly end in elimination (median 534 s, MAPS.md).
A pillbox reaches 8 tiles, and the world prices every tile within 8.5
of a hostile one at six times its cost, so on that island nearly every
route bends round a gun.

<!-- form:s18 -->

!html(treadcore-brain-6/form/s18.html)

<!-- /form:s18 -->

**C2. What the census read.** Own route everywhere, every map, 110
seeds on the census machine: -0.53 +/- 0.48, but big-lizard's 10 seeds
-6.48 +/- 1.56, every one of them below. Off, by the rule.

<!-- form:g40 -->

!html(treadcore-brain-6/form/g40.html)

<!-- /form:g40 -->

**C3. Why.** A probe computed both forecasts at every ask on
big-lizard and counted where they differ and where they turn the
dodge's verdict (clear of the splash or not):

<!-- form:g41 -->

!html(treadcore-brain-6/form/g41.html)

<!-- /form:g41 -->

| | Asks | Apart > 1 tile | Apart > 4 tiles | Verdict turned |
| --- | --- | --- | --- | --- |
| ashore | 148,887 | 14% | 1.8% | 0.6% (of 46,493 verdicts) |
| afloat | 5,544 | 32% | 9.7% | 1.7% (of 2,036) |

The forecasts part most at sea. There a boat's own route, planned when
the move was given, and a fresh search from where the boat now is
differ far more often than ashore (a boat's turns are slow and its
routes long, and the landing is priced differently). Near guns ashore
the own route is the truer one: the new test
`the_own_route_foresees_a_drive_round_a_gun` puts a hostile pillbox
two tiles beside a tank's straight way; after 3 s the own route's
forecast is 0.00 tiles from the tank and the search's 7.85.

<!-- form:g42 -->

!html(treadcore-brain-6/form/g42.html)

<!-- /form:g42 -->

<!-- form:b12 -->

!html(treadcore-brain-6/form/b12.html)

<!-- /form:b12 -->

**C4. How big the cost is.** Big-lizard alone on the Mac, own route
everywhere, 120 seeds: -0.97 +/- 0.66 (z -1.46), inside the noise. A
big-lizard seed swings about +/-7 a seat (elimination either way), and
ten seeds estimate their own error poorly; with twelve maps read, the
worst is drawn from the tail. So the first census's -6.48 was most
likely a small real cost (about -1) on top of an unlucky draw; it is
not, on 120 seeds, past two errors.

<!-- form:g43 -->

!html(treadcore-brain-6/form/g43.html)

<!-- /form:g43 -->

**C5. The fix.** The own route ashore only (`!me.boat`); afloat the
forecast searches as before. It keeps most of the saving (the test
census at 1: 41.4 s against 47.8 s at 0 and 38.9 s with the own route
everywhere) and removes the case where the forecasts part most.

<!-- form:g44 -->

!html(treadcore-brain-6/form/g44.html)

<!-- /form:g44 -->

<!-- form:b13 -->

!html(treadcore-brain-6/form/b13.html)

<!-- /form:b13 -->

**C6. The reads** (census machine, rule in `build/route/NOTES2.txt`
first; 110 fresh seeds from 400000 each):

| Read | Seeds | Difference a seat |
| --- | --- | --- |
| A. every map | 110 | -0.18 +/- 0.37; generated -1.83 +/- 0.87 (10 seeds), the only map past two below |
| B. big-lizard alone | 110 | +0.58 +/- 0.81 |
| C. the generated maps alone (the rule's read of A's one map) | 110 | +0.51 +/- 0.43 |
| make families at 1 | | all nine hold (the duel 75.2% against 78.5% at 0, inside the noise) |

Each passes its rule. **dodge_own_route is on by default** (1). The
expectations held: A and B inside the noise, B nearer zero than the
expected -1. The generated maps' -1.83 on 10 seeds read +0.51 on 110:
lesson 7 below, in action. The census is faster for it: the test
census 47.8 s at 0, 41.4 s at 1 (ashore only), every team.

<!-- form:g45 -->

!html(treadcore-brain-6/form/g45.html)

<!-- /form:g45 -->

The run (LR 92) reads its trials against the defaults, and the defaults
moved: by CENSUS.md section 4a, a new run begins, its ledger from this
change (`SINCE`). The rows before stay in the table for comparison.

<!-- form:g46 -->

!html(treadcore-brain-6/form/g46.html)

<!-- /form:g46 -->

### D. Lessons

1. **Measure, then change, then measure.** The profile found
   `visible_to`; the timings showed two plausible changes saved
   nothing. Both halves are needed.
2. **An exact speed-up is proven by identity.** The same matches, to
   the character, on every machine that runs the census, and families
   with the same counts. Then no reading anywhere is in doubt.
3. **A test must be able to fail.** Break the code it guards, once,
   and watch it fail.
4. **A cache's key is everything the answer depends on.** Leave the
   edits out and the answer goes stale the first time a tree is felled.
5. **A truer model can still change the game.** The own route is the
   more accurate forecast; the dodge's numbers were tuned against the
   old one. Accuracy is not the verdict; the census is.
6. **Few seeds on a wild map mislead.** Ten big-lizard seeds read
   -6.48 +/- 1.56; 120 read -0.97 +/- 0.66. A map that swings needs
   many seeds before its error means what it says.
7. **The worst of many is not chance-free.** Twelve maps give twelve
   draws; one past two errors is a reason to read that map again on
   its own.
8. **A read that looks good shrinks when read again.** column_past at
   half read +0.39, then -0.35 on fresh seeds (the run's first reread).
   This is regression to the mean, and it is why the run rereads before
   it believes.
9. **Scripts are code.** `pipefail` and an inherited environment
   variable each stopped the run once. Test a long-running script the
   way it will run: with many folders, and resumed.

<!-- form:s19 -->

!html(treadcore-brain-6/form/s19.html)

<!-- /form:s19 -->

## 95. The Tank Generational AI: senses, a small net, generations, in Rust, 26 October

<!-- form:map6 -->

!html(treadcore-brain-6/form/map6.html)

<!-- /form:map6 -->

Backlog 70. Paul: "I want to be able to start converging the neural
net as well. What kind of general sensors can we give to make the
smallest reasonable neural net? Can we use these conclusions as
inputs? Can we give a sensor-like interface to give only reduced
knowledge, so we can minimize the number of inputs in the transformer? I
actually don't know all the AI terminology. I want a tank that has all
the actions available to it. I know we need a million generations, but
can we conceptualize this in the lab report: what data is needed?
Perhaps direction indicators, signal strength. We want a sensor-like
interface so the tank can experience its rewards and its decisions. Do
this. Can we have a good test plan with milestones to move to the
next phase? First the tanks need to be rewarded for driving
toward an enemy, or driving toward bases or pillboxes. Since we have
a working Brainz, we also want a parallel system so we can train
the bots. We can baby-step the training with larger goals as we
develop milestones of the Tank Generational AI Neural Net. Is this a plan
for some library? I read earlier I can convert a box to Ubuntu. I can
use a 1080 Ti or a 4060 Ti. I expect to install Ubuntu 26.10; I heard
it's LTS. I also prefer Rust neural nets. I really hate Python."

<!-- form:s20 -->

!html(treadcore-brain-6/form/s20.html)

<!-- /form:s20 -->

A design, nothing built. It replaces LR 90's plan where they differ:
all Rust, no Python; a sensor interface instead of raw positions;
generations (evolution) first, on the CPUs we have, and gradient
training on the GPU second.

<!-- form:s21 -->

!html(treadcore-brain-6/form/s21.html)

<!-- /form:s21 -->

### A. The words, plainly

| Word | Meaning here |
| --- | --- |
| neural net | a function from numbers in (the senses) to numbers out (the action's scores), built of layers; each layer multiplies by a table of weights, adds, and bends the result (`max(0, x)`) |
| weights, parameters | the numbers in those tables: what training changes. A net of 100 inputs, two layers of 64, and 40 outputs has about 13,000 |
| MLP | the plain kind of net above, layer after layer. The right size for this |
| transformer | a net for long sequences (text) or sets of things; it weighs every item against every other. More than a tank needs while its senses are a fixed list |
| policy | the net that chooses actions |
| reward | a number the game gives the tank for what just happened |
| episode | one try: a scenario or a match, from start to end |
| generation | in evolution: a population of nets tried and the best bred into the next |
| evolution strategies (ES) | training by trying many small random changes of the weights and moving toward those that scored better. No gradients; every try independent: made for many CPUs |
| PPO, gradient training | training by working out, from many decisions and their rewards, which way each weight should move. Faster per decision; wants a GPU for the arithmetic |
| behavior cloning | training a net to copy a teacher (the scripted brain) decision by decision |
| curriculum | easy tasks first, harder ones as each is passed |
| action mask | actions that cannot be taken now (no shells: no shot) switched off, so the net never wastes a try on them |

<!-- form:s22 -->

!html(treadcore-brain-6/form/s22.html)

<!-- /form:s22 -->

### B. The senses: a sensor interface, reduced knowledge

The idea is Paul's: the tank does not see the world's lists of tanks
and positions; it has senses, like a vehicle's instruments, each a
direction and a strength. That keeps the inputs few and the same size
on every map, and it is what the tank would feel.

<!-- form:g47 -->

!html(treadcore-brain-6/form/g47.html)

<!-- /form:g47 -->

**The compass.** Eight sectors round the tank, relative to its heading
(ahead, ahead-right, right, ... ahead-left), so "ahead" means the same
thing facing any way. In each sector, each channel reads a **signal
strength** from 0 (nothing) to 1 (touching): the strongest thing of
that kind in the sector, as `1 / (1 + d / 8)` for something d tiles
off (1 at 0 tiles, 0.5 at 8, 0.2 at 32). The channels:

<!-- form:g48 -->

!html(treadcore-brain-6/form/g48.html)

<!-- /form:g48 -->

| Channel | What sets it |
| --- | --- |
| hostile tank | a hostile tank in sight (its armor scales it down when hurt: a weaker signal is an easier kill) |
| allied tank | a teammate |
| hostile pillbox | a live hostile pillbox; strength 1 inside its reach |
| neutral pillbox | one to take |
| our pillbox | one to keep, mend or stand by |
| depot to take | a neutral or hostile depot |
| our depot | where shells and armor come back |
| shell coming | a hostile shell landing in that sector within 4 s, strength by how soon |
| ground | how far the tank can drive that way before water or a wall (a ray), 1 at the tank, 0 at 16 tiles or more |
| cover | forest that way, near |

8 sectors by 10 channels: **80 senses**. (A 16-sector compass doubles
it, for finer aim later.)

<!-- form:g49 -->

!html(treadcore-brain-6/form/g49.html)

<!-- /form:g49 -->

**The body.** Armor, shells, mines, material (each 0 to 1 of full),
the gun's reload (0 ready, 1 just fired), the mortar's, speed, afloat,
the squad out, each drone kind ready, respawning: **about 14**.

<!-- form:g50 -->

!html(treadcore-brain-6/form/g50.html)

<!-- /form:g50 -->

<!-- form:b14 -->

!html(treadcore-brain-6/form/b14.html)

<!-- /form:b14 -->

**The brain's conclusions, as senses.** Paul asked whether the
scripted brain's conclusions can be inputs. Yes: it already works out
things a small net would take long to learn. Each is a few numbers:

<!-- form:g51 -->

!html(treadcore-brain-6/form/g51.html)

<!-- /form:g51 -->

| Conclusion | Where it comes from | Senses |
| --- | --- | --- |
| the team's posture | `commander`'s five scores (LR 24, 25) | 5 |
| the odds here | `engage_odds` reading (tanks near the fight, ours against theirs) | 1 |
| the base threatened | the team board's threat to the base | 1 |
| the way to the errand | the bearing and distance to the brain's chosen goal, as a compass sector | 2 |

**About 9.** They are hints, and they can be taken away later (sensed
as 0 in some episodes, then always) so the net learns to stand without
them: "hint dropout".

<!-- form:g52 -->

!html(treadcore-brain-6/form/g52.html)

<!-- /form:g52 -->

**Memory.** A tank that loses sight of an enemy forgets it. The first
nets get the last tick's senses beside this tick's (twice the inputs);
a small recurrent layer (a GRU, which carries a few numbers from tick
to tick) comes later if milestone 6 needs it.

<!-- form:g53 -->

!html(treadcore-brain-6/form/g53.html)

<!-- /form:g53 -->

**In all: about 100 senses**, the same on every map and every size of
map. A net of two layers of 64 is about 13,000 weights: small enough to
run every tick on a CPU in microseconds and to evolve by ES.

<!-- form:s23 -->

!html(treadcore-brain-6/form/s23.html)

<!-- /form:s23 -->

### C. The actions: everything the tank can do

The net chooses five times a second, all heads at once, each from a
short list (a "factored" action):

<!-- form:s24 -->

!html(treadcore-brain-6/form/s24.html)

<!-- /form:s24 -->

| Head | Choices |
| --- | --- |
| drive | one of the 8 sectors (a Move 6 tiles that way, routed by the world), or stop |
| gun | hold, or fire at the strongest hostile signal in one of the 8 sectors; with a lead of left, none or right |
| mortar | hold, or fire into one of the 8 sectors at that sector's strongest target |
| drone | hold, or launch recon, interceptor, strike or a longshot toward the strongest target |
| squad | hold, capture the nearest pillbox to take, build (wall, pillbox, road, mine), mend, harvest, come home |
| signal | none, or ping a sector for teammates |

Masks switch off what cannot be done now. Early phases use only the
first heads; the commander (the scripted brain) does the rest until a
milestone hands it over. The net's outputs are scores, one for each
choice; it takes the highest (or samples from them while it learns).

<!-- form:g54 -->

!html(treadcore-brain-6/form/g54.html)

<!-- /form:g54 -->

### D. Rewards it can feel

Each tick the tank's reward is the sum of what it earned. In the order
the milestones turn them on:

<!-- form:s25 -->

!html(treadcore-brain-6/form/s25.html)

<!-- /form:s25 -->

| Reward | Worth | Milestone |
| --- | --- | --- |
| closer to the target: the drop in distance to the nearest enemy, depot or pillbox | +0.05 a tile, as potential (never pays for circling: Ng, Harada and Russell 1999) | 1 |
| a direct hit on a hostile tank | +1 (LR 84's count) | 3 |
| a shell that hits nothing | -0.05 | 3 |
| armor lost | -0.01 a point | 4 |
| a kill, a death | +3, -3 | 5 |
| a pillbox or depot taken; pillbox damage; a defense | LR 84's worths | 6 |
| the match: a win | +10 | 7 |

The shaping terms (closer, misses) fade to nothing over training, so
what the net ends up chasing is the census's own score. The census,
with the old score beside it, stays the check against a reward gamed.

<!-- form:g55 -->

!html(treadcore-brain-6/form/g55.html)

<!-- /form:g55 -->

### E. Milestones: a test plan, each gate before the next

Each phase has a scenario family (TOML in `scenarios/`, as the dodge's
families are) and a floor, run by `make families`; the net moves on
only when the floor holds over 1,000 seeds. The same rule as every
change: the test is written before the training.

<!-- form:s26 -->

!html(treadcore-brain-6/form/s26.html)

<!-- /form:s26 -->

| Phase | Task | Pass |
| --- | --- | --- |
| 0. Senses | the sensor interface, a `NetBrain` that drives by a net, a random net plays a census | sensor tests: an enemy placed due right lights "right" at the expected strength; every match the same twice; decisions a second measured |
| 1. Go to | a lone tank on open ground; a target: an enemy, then a depot, then a pillbox | within 3 tiles inside 60 s on 95% of seeds |
| 2. Go round | the same past water, walls and forest, on the prior-art maps | 90% |
| 3. Aim | a still target, then a moving one, then one that shoots back | hits per shot at least the scripted brain's on `a-duel-in-the-open` |
| 4. Live | the dodge's families (a tank under one or two shells) | their floors (99%) |
| 5. Duel | one against one with the scripted brain at skill 0.3, then 0.6, then 1 | half the duels won at each |
| 6. Supply and take | resupply at depots, capture neutral pillboxes | the raid families' floors |
| 7. Team | four nets against the scripted teams | the census: a team of nets read against the defaults, by the usual rule |
| 8. All of it | every head, the commander's work handed over a head at a time | the census, every map, two held-out reads |

### F. Training: generations first, on CPUs, in Rust

**Track A, evolution (now, the census machine).** Paul's "Tank
Generational AI": a population of nets, each a weight vector. Each
generation adds small random changes to the current best weights
(a population of, say, 96), plays each on the phase's scenario seeds,
scores them by reward, and moves the weights toward the changes that
scored better (OpenAI's evolution strategies, Salimans and others
2017). Every try is an independent episode, so the 24 threads (and any
machine added) are filled; nothing needs a GPU or Python. The run
(LR 92) already is a generational loop over weights; ES is the same
loop over 13,000 numbers instead of 100.

<!-- form:s27 -->

!html(treadcore-brain-6/form/s27.html)

<!-- /form:s27 -->

**Cost**, estimated from LR 91's speed and to be measured in phase 0:
a phase-1 episode is one tank on a small map for 60 s (1,200 ticks),
so tens of thousands of episodes an hour on the census machine at the
least. A generation of 96 nets on 8 seeds each, about a minute. A phase is hundreds of generations: hours,
not the million generations feared. Phases 5 to 8 play full matches
(about 6 s each): a generation of 96 on 4 seeds is about 2 minutes; a
thousand generations is a day or two.

<!-- form:g56 -->

!html(treadcore-brain-6/form/g56.html)

<!-- /form:g56 -->

<!-- form:b15 -->

!html(treadcore-brain-6/form/b15.html)

<!-- /form:b15 -->

**Track B, gradients (the GPU, later).** For phases 5 to 8, if
evolution slows: behavior cloning from the scripted brain first (the
senses and the brain's choice recorded from census matches, about 400
MB a million decisions), then PPO. In Rust: **Burn** (tracel-ai/burn,
0.21), whose CubeCL backends train on CUDA, Vulkan or the CPU, with
`burn-rl` for building blocks. The net trained on the GPU is the same
net `NetBrain` runs; its weights are saved to a file the census loads.

<!-- form:g57 -->

!html(treadcore-brain-6/form/g57.html)

<!-- /form:g57 -->

**The parallel system.** The census and the run go on as now. The
trainer is its own program (`make train PHASE=1`) on the cores the run
leaves, or on the GPU machine; it writes each phase's best net to
`nets/phaseN.bin`. A `NetBrain` reads such a file, and the census can
seat a team of them as its trial (`CENSUS_NET=nets/phase7.bin`), so a
net is judged exactly as every weight change is.

<!-- form:g58 -->

!html(treadcore-brain-6/form/g58.html)

<!-- /form:g58 -->

### G. As a library

Yes: three parts, each a crate or module of this workspace, in Rust.

<!-- form:s28 -->

!html(treadcore-brain-6/form/s28.html)

<!-- /form:s28 -->

| Part | What it is |
| --- | --- |
| `treadcore-senses` | the sensor interface: an `Observation` (and the brain's conclusions) to the 100 numbers; the action heads to `Command`s, with masks. Usable by any learner, and testable alone |
| `NetBrain` (in treadcore-brain) | a `Brain` whose choices come from a net: the MLP's forward pass, a few hundred lines, no framework, so the census needs nothing new |
| `treadcore-learn` | the trainer: evolution strategies over `NetBrain` weights (std and threads only), and later Burn for gradients, behind a feature so the rest of the workspace never builds it |

### H. The machine for track B

The GTX 1080 Ti is a Pascal card: NVIDIA's 580 driver series is the
last to support it, and CUDA 12 the last CUDA that targets it. The RTX
4060 Ti (Ada) has neither limit: use it. Ubuntu 26.10 is an interim
release with nine months of support; the long-term one is **26.04
LTS** (April 2026, supported to 2031), and it is the one to install on
the spare disk (LR 92's commands, with its own repository path).
Track A needs none of this: it runs on the census machine as it is.

<!-- form:s29 -->

!html(treadcore-brain-6/form/s29.html)

<!-- /form:s29 -->

### I. The first step

Phase 0, in one sitting: `treadcore-senses` (the compass, the body,
the conclusions, tests for each), a `NetBrain` with a random net, and a
census of a random-net team against the defaults to measure decisions a
second. Its rule, before it plays: every match the same twice; the
random team reads far below the defaults (it should); the senses' tests
pass.

<!-- form:s30 -->

!html(treadcore-brain-6/form/s30.html)

<!-- /form:s30 -->

## 96. Phase 0 of the learned tank: the senses and a NetBrain; and dodge_horizon 2, a candidate, 26 October

<!-- form:map7 -->

!html(treadcore-brain-6/form/map7.html)

<!-- /form:map7 -->

Backlog 70 and 69. Paul: "Yes. Please. Start." (phase 0, LR 95).

<!-- form:s31 -->

!html(treadcore-brain-6/form/s31.html)

<!-- /form:s31 -->

### Phase 0

**The senses** (`senses.rs`): `sense(obs, map, hints)` gives 101 numbers
from 0 to 1, or none for a tank that is dead.

<!-- form:g59 -->

!html(treadcore-brain-6/form/g59.html)

<!-- /form:g59 -->

- The compass: 8 sectors relative to the tank's heading (sector k
  turns k eighths of a turn clockwise on the screen: 2 right, 4
  behind, 6 left), each with 10 channels (`Channel`): hostile tank
  (weaker when hurt), allied tank, hostile pillbox (1 inside its reach),
  neutral pillbox, our pillbox, depot to take, our depot, shell coming
  (landing within 4 s, by how soon and how near), ground (a ray: 1 if
  the way is shut at once, 0 if open for 16 tiles), cover (forest
  near). A channel's value is the strongest thing of its kind in the
  sector, `1 / (1 + d / 8)`.
- The body (12): armor, shells, fuel, reload, speed, afloat, the
  squad out, its material, and each drone kind's share of a full bay.
- The hints (9): the team's five posture scores, the odds, the base's
  threat, the errand's sector and strength; zero when no brain gives
  them (phase 0's nets have none).

<!-- form:g60 -->

!html(treadcore-brain-6/form/g60.html)

<!-- /form:g60 -->

**The net** (`net.rs`): a multilayer perceptron in plain Rust, 101 in,
two layers of 64 (`max(0, x)` between), 51 out: 14,068 weights. *[Correction, 8 December 2026: The net has 52 outputs, not 51: the heads below have 10 + 9 + 3 + 9 + 5 + 7 + 9 = 52 choices, and net.rs's OUTPUTS, as committed for this section, is their sum. 14,068 is the count for 52: 101 × 64 + 64 + 64 × 64 + 64 + 64 × 52 + 52 = 14,068; 51 outputs would give 14,003.]* Its
seed is mixed (SplitMix64) before the world's `Rng`, which takes 0 as
1 and starts a small seed weakly: before that, seeds 0 and 1 made the
same net (found by a probe of eight seeds). Glorot-uniform weights, 0
biases. `save`/`load`: a magic, the sizes, the weights, little-endian.
`flat`/`with_flat`: every weight as one vector, for a trainer.

<!-- form:g61 -->

!html(treadcore-brain-6/form/g61.html)

<!-- /form:g61 -->

**The heads** (`Head`, `HEADS`): drive (hold, 8 sectors, stop), gun
(hold, 8 sectors), lead (where it is, where it will be, between), mortar
(hold, 8 sectors), drone (5), squad (7), signal (9). Each head takes its
highest score among the choices allowed now (`choose`); hold always
is. **NetBrain** decides five times a second: drive gives a Move 6
tiles toward the sector, renewed every 2 s (a Move costs the world a
route), or Stop; gun fires at the strongest hostile tank in the sector
when the gun is ready and the tank in direct range, aimed by the lead
head (the brain's `lead`); mortar fires at the strongest hostile tank or
pillbox in the sector within the mortar's range. Drone, squad and
signal are scored and held until their phases (LR 95, E).

<!-- form:g62 -->

!html(treadcore-brain-6/form/g62.html)

<!-- /form:g62 -->

<!-- form:b16 -->

!html(treadcore-brain-6/form/b16.html)

<!-- /form:b16 -->

**The census** seats a team of nets in the trial seat with
`CENSUS_NET` (a net's file, or `seed:N` for a random net);
`run.env` records it as `NET`, the ledger as the trial `net=...`, and
the run's fit leaves such rows out.

<!-- form:g63 -->

!html(treadcore-brain-6/form/g63.html)

<!-- /form:g63 -->

**Checks.** Tests: a tank due right is felt in the right sector at its
strength and nowhere else, at 8 headings (and fails with the compass
turned the other way: checked); the body as shares, nothing for a dead
tank; the ground ray finds a wall 4 tiles ahead; a net is its seed and
its file; a masked choice is never taken; random nets drive (7 of 8
seeds; one prefers to hold), each its own way, a seed the same match
twice. The census without `CENSUS_NET` is the same as before to the
character (HEAD against phase 0, 18 matches); a census with a random
net is the same twice. On the Mac: **7.8 us a decision** (the senses
and the forward pass, one tank in a world of sixteen), 128,000 a
second a thread; a random team **-8.18 +/- 0.78** over 6 seeds of
300 s: it does land direct hits (the gun's mask lets it fire only at a
tank in range), and loses.

<!-- form:g64 -->

!html(treadcore-brain-6/form/g64.html)

<!-- /form:g64 -->

<!-- form:b17 -->

!html(treadcore-brain-6/form/b17.html)

<!-- /form:b17 -->

**The census of record** (`build/net0/`, rule first): a random team
(seed 1) against the defaults, 110 seeds from 500000, every map.
**-19.30 +/- 0.36**, every map past two errors below (from -14.54 on
fortressislesx to -24.64 on atlantic): further below than the Mac's
300 s test, as full matches give the scripted teams longer to pull
away. It ran to its end in 4 min 55 s. The rule's third part, a census
no slower than the scripted brain's, cannot be read from it: it shared
the machine with the run, and its timing with it. The decision's own
cost (7.8 us on the Mac, against about 20 us a seat-tick for the
scripted brain) says the net's seat is the cheaper. **Phase 0 passes**
on the first two parts and on that measure; phase 1 (go to a target)
is next.

<!-- form:s32 -->

!html(treadcore-brain-6/form/s32.html)

<!-- /form:s32 -->

### dodge_horizon 2: a candidate for Paul

The run's fit and the day's screen read it high three times on 55
seeds (+2.71, +2.62, +2.12). By the rule Paul chose this morning (LR 88
proposal), two held-out reads on today's defaults (dodge_own_route on),
400 seeds each, rule in `build/horizon/NOTES.txt` first:

<!-- form:s33 -->

!html(treadcore-brain-6/form/s33.html)

<!-- /form:s33 -->

| Read | Every map | Lowest map |
| --- | --- | --- |
| from 3500000 | **+1.82 +/- 0.27** (z 6.7) | constanine -0.32 +/- 0.60 |
| from 3600000 | **+1.66 +/- 0.29** (z 5.7) | fidos-airstrip -0.63 +/- 1.07 |

Both past two errors above, no map past two below. `make families` at
dodge_horizon 2: all nine hold (a standing tank under one or two shells
999 of 1000, floor 990). **A candidate**: the default (4 s) changes
only with Paul. Expected about +1 and one chance in two of passing
both: it read higher and passed both.

<!-- form:s34 -->

!html(treadcore-brain-6/form/s34.html)

<!-- /form:s34 -->

What it means: the dodge starts out from under a shell 2 s before it
lands instead of 4. A tank that starts later spends less of the fight
running from shells that would have missed or that it could outrun at
the last moment, and more of it shooting. The families say it still
gets out from under nearly every shell.

<!-- form:g65 -->

!html(treadcore-brain-6/form/g65.html)

<!-- /form:g65 -->

<!-- form:b18 -->

!html(treadcore-brain-6/form/b18.html)

<!-- /form:b18 -->

The run found the same weight on its own: its fit's best point at
generation 2, from every census since the new defaults, is dodge_horizon
2 alone. Read on 55 seeds at 12:28 (+1.61 +/- 0.76, past two errors), it
went to its own two held-out reads, under way as this is written.

<!-- form:g66 -->

!html(treadcore-brain-6/form/g66.html)

<!-- /form:g66 -->

<!-- form:data -->

## Test Data and Simulations

The speed was measured on a test census on the Mac, 6 seeds from 170000, every map, matches of 300 s, 3 respawns, 18 matches, timed before and after each change and compared with the morning's binary line by line; the bots' time a seat-tick comes from the census's meter. The readings are censuses of 110 seeds on the census machine, the trial team less the others a seat with its error over seeds, each with its rule written first; big-lizard alone was read on 120 seeds on the Mac, and dodge_horizon 2 on two held-out reads of 400 seeds each.

| Run | Seeds | Reading |
|---|---|---|
| Test census, before and after LR 91 | 6 (18 matches) | 125.8 s, then 48.7 s: 2.6 times |
| Bots' time a seat-tick, before and after | 6 (18 matches) | 64.5 us, then 20.2 us: 3.19 times |
| Own route everywhere, every map | 110 | −0.53 ± 0.48; big-lizard −6.48 ± 1.56 |
| Big-lizard alone, own route everywhere | 120 | −0.97 ± 0.66 (z −1.46) |
| Own route ashore only, every map | 110 | −0.18 ± 0.37 |
| A random net team, the census of record | 110 | −19.30 ± 0.36 |
| dodge_horizon 2, two held-out reads | 400 each | +1.82 ± 0.27 and +1.66 ± 0.29 |

!html(treadcore-brain-6/form/data.html)

The first chart is a replay of the measured numbers in Sections 91, 93 and 94: the test census's seconds before the speed-up, after it, and with the own route ashore only and everywhere. The second is a simulation of Section 94's formula for a census's error, the seeds' spread over the square root of their number, e = s / √n, with s = 7, the swing of a big-lizard seed that C4 gives, for n from 10 to 200 seeds. It gives 2.21 at 10 seeds and 0.64 at 120. The census measured 0.66 on 120 seeds, as the formula says, but 1.56 on the first 10, about 30% less than the swing predicts: ten seeds estimate their own error poorly, lesson 6. With the swing's error of 2.21, the first read's −6.48 is z −2.9, not −4.2.

<!-- /form:data -->

