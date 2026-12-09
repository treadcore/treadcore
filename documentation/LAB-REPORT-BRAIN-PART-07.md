# The Brain, Part 7 of 12: The Learned Tank Drives and Shoots, Survival Maps Find the Drone That Killed It, a School Trains Until Stopped, and a Second Census Machine Plays Identically

*Paul Richeson · Lab Report — IEEE Format · 26 to 27 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Part 7 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 97 to 105, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

<!-- form:g1 -->

!html(treadcore-brain-7/form/g1.html)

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

!html(treadcore-brain-7/form/seal.html)

**TL;DR.** In two days treadcore's learned tank learned to drive and shoot on open ground, 333 of 333 held out, yet a team of it read 3.17 below a random net in the census. Tracing its deaths to a strike drone and turning its own drones on lifted it level with the random net, −20.33 ± 0.27: the first net off the bottom.

**Question.** Can a net trained by evolution on clean training grounds play a real match better than a random net, and what must it learn first?

**Summary.** On 26 October dodge_horizon 2 became the default after ten held-out reads past two errors. The learned tank got a second edition of senses, 101 to 133 (a call channel in each sector, six instruments and a periscope of four contacts), a shared queue of calls, and training by evolution strategies in Rust, 1,164 episodes a generation. With the periscope it learned to go to an enemy, a depot or a pillbox on 100% of 999 held-out grounds by generation 67, then to drive and shoot, 333 of 333 on each kind; but a team of it read −23.52 ± 0.38 in the census, 3.17 below a random net, seven errors. Training maps from scenario files taught the guarded depot (93.7%), and the census showed every net team dying 18 to 19 times of the 20 it can. Survival maps and a trace found the killer, a strike drone: with the drone head on and an air contact, map 7 rose from 0 to 44.3%, and the census read −20.33 ± 0.27, level with the random net, 3.96 above the map 4 net, with four times the kills. The morning read found no candidate in 30 generations. A gauntlet of nine single decisions found shortcuts and the scripted brain's blind spot, and a decision costs 10.6 microseconds. A school now trains until stopped: maps 9 and 10 passed in one round each, while open maps slipped. The run found its first candidate (+1.20 and +1.34 held out), a fleet of census machines was planned, and columbia matched saskatchewan to the character.

!html(treadcore-brain-7/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later sections of the book and orrery's reports changed much of what this part began. Training left the Mac's CPU the next day: behavior cloning on calber's GPU with Burn (Section 106, 28 October, part 8), where "the GPU is now the faster place to train, by five to eight times" (Section 107, part 8). A net cloned from the fleet's recorded matches, bc2, read −19.76 ± 0.39 on columbia, "level with the official net," and nets/map7.bin stayed the official net (Section 108, part 8; still so in Section 125, part 9). The school and its training maps went dormant on 30 October, the transform taking their place (orrery's *The Double Report*, 1 November 2026); maps 5, 6 and 8 were never passed, and treadcore's LEARNING-DESIGN.md says the school plateaued at round 13. The calls were never rewarded: behavior cloning left the Signal head untrained (Section 106), and today's net answers only with corrections to the rules' turn, throttle and fire (orrery's *The Net, Explained*, 7 December 2026). Section 99 E's net inside the scripted brain was not chosen then (Paul chose the survival maps); it came later as the Gladiator, crucible's champion in the game, with its say only in a duel (Sections 138 and 152, 4 and 6 November, parts 11 and 12). The gauntlet grew past G9 (G10 to G22 by 4 November, Sections 127 to 141, parts 9 to 11), G9 stayed at 0% for every net (Section 130, part 10), and on 4 November the gauntlet's floors came to guard every promotion of the scripted brain (Section 143, part 11): Section 104 C's second amendment, though not for the school. The first candidate's two weights reached the defaults: on 28 October auto mode promoted dc3df01, dodge_horizon 2.0 to 1.083 and w_in_range 0.7 to 1.4, with w_near 1.0 to 2.0 from Section 101's list (Section 119, part 9); w_smooth went from 0.05 to 0.525 and then 0.7625 (*Winning Scalars*, 20 November 2026). The fleet of census machines was built as orrery's queue, not as Section 104 E's worker script: one queue, tools/fleet-queue.py, a lane per machine claiming jobs (Section 110, part 8), pushed from the Mac (Section 113, part 8). From Section 106 on, columbia played the census, and nasser, boburner and whitewolf followed (Sections 108, 112 and 120, parts 8 and 9), each machine building each commit itself. The learned net of today is bred on the cards, 71 senses and two layers of 48 (*The Net, Explained*).

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** A toy tank has a tiny brain made of numbers. To teach it, we nudge the numbers many ways, keep the nudges that do better, and do it again and again. First it learned to drive to a place and to shoot a tank that stood still. But in a real game everyone shoots back, so it drove straight into trouble and did worse than a tank that only wiggled about. So we built small practice worlds: go home when you are hurt, get out from under a falling shell. Watching how it died showed that a flying drone kept hitting it, so we let it fly its own drones and feel the sky, and it lived much longer. A school now keeps teaching it, and a second computer plays the same games and gets exactly the same answers. (Figs. P1 and P2.)

!html(treadcore-brain-7/form/pass1.html)

**For everyone.** treadcore's scripted brain, the Commander, is written by hand and tuned by the census, which plays whole matches against the defaults. Beside it grows a learned tank: a small net that reads 133 senses, among them a periscope giving the exact bearing of four contacts, and chooses how to drive, shoot, call friends and fly drones. Evolution strategies train it on the Mac: each generation tries 48 nudges of its weights both ways and steps toward the better. Every rule is written first and read on the untrained net. The net learned to go to a target and to shoot one, but in the census a team of it read below a random net. Training maps, a trace of every death and the drones lifted it level with the random net. A gauntlet of single decisions found shortcuts; a school trains until stopped; and a second census machine, columbia, plays the same matches as the first. (Figs. P3 and P4.)

!html(treadcore-brain-7/form/pass2.html)

**For the engineer.** Each generation draws n = 48 directions εᵢ and plays the weights θ ± σ × εᵢ, σ = 0.05, on G = 12 grounds: (2n + 1) × G = 97 × 12 = 1,164 episodes. Scores are ranked into −0.5 to 0.5; with aᵢ and bᵢ the ranks along and back along εᵢ, the gradient is estimated, up to scale, as g = Σᵢ (aᵢ − bᵢ) × εᵢ, and Adam steps at 0.02. A share passed p of N seeds has error e = √(p × (1 − p) ÷ N): map 7's 133 of 300 is 44.3% ± 2.9. A census difference d = m₁ − m₀, m₁ the trial team's mean and m₀ the random net's, has error e = √(e₁² + e₀²): phase 3 gives d = −3.17 and e = √(0.38² + 0.25²) = 0.45, seven errors. A decision, 143 senses through 16,431 weights, takes 10.6 microseconds: 94,000 a second. (Figs. P5 and P6.)

!html(treadcore-brain-7/form/pass3.html)

<!-- /form:passes -->

## 97. The learned tank drives and shoots; periscope senses and calls to friends; dodge_horizon 2 the default, 26 October

<!-- form:map1 -->

!html(treadcore-brain-7/form/map1.html)

<!-- /form:map1 -->

Backlog 70 and 69. Paul: "Write a lab report, and let's go to the
next. Teach the network tank to drive and shoot: an enemy, a depot, a
pillbox." Then, mid-step: "Can you create documentation and show the
HTML about the new design of the sensors? Add more sensors if
appropriate. Give tank-like sensors, like periscope tank controls,
almost like a submarine ... Also give general request commands to the
training so it can call friends through shared request queues ...
Accept the new defaults." The plan as a whole is written out in
`AI-BRAINZ-PLAN.md`.

<!-- form:s1 -->

!html(treadcore-brain-7/form/s1.html)

<!-- /form:s1 -->

### A. dodge_horizon 2, the default

The run (LR 92) on the census machine found dodge_horizon 2 as its
best in generations 2, 3, 4, 8 and 9 and read it held out, 400 fresh
seeds each, ten times:

<!-- form:g2 -->

!html(treadcore-brain-7/form/g2.html)

<!-- /form:g2 -->

| Generation | Held-out reads |
| --- | --- |
| 2 | +2.66 +/- 0.30, +1.71 +/- 0.29 |
| 3 | +1.61 +/- 0.27, +1.44 +/- 0.29 |
| 4 | +1.09 +/- 0.26, +1.98 +/- 0.27 |
| 8 | +2.44 +/- 0.30, +1.84 +/- 0.30 |
| 9 | +2.00 +/- 0.30, +1.73 +/- 0.28 |

Every read past two errors with no map past two below, beside LR 96's
two (+1.82, +1.66). *[Correction, 8 December 2026: This part's LR numbers are the book's sections: LR 97 to 105 are in this part; LR 92 to 96 are in part 6 (sections 90 to 96, 26 October); LR 106 is in part 8 (sections 106 to 113, 28 October). Journal 0073 and the sections of CENSUS.md and AI-BRAINZ-PLAN.md are other documents, not the book's.]* Three more trials passed (gen 3 samples 1 and 4,
gen 8 sample 0), each dodge_horizon 2 with Thompson draws of other
weights riding on it; only the common part is taken. `make families`
holds at 2 (a-duel-in-the-open 76.2%, a-raid-on-a-guarded-base 81.5%,
a-tank-under-a-ready-gun 83.6%, the rest 99.9 to 100%). Paul: "Accept
the new defaults." The default is 2 (7fc7809); `make test` passes; the
run was stopped and restarts on the new defaults (`SINCE`).

<!-- form:s2 -->

!html(treadcore-brain-7/form/s2.html)

<!-- /form:s2 -->

<!-- form:g3 -->

!html(treadcore-brain-7/form/g3.html)

<!-- /form:g3 -->

### B. The senses, second edition: instruments, a periscope, calls

Paul's "tank-like sensors ... periscope ... almost like a submarine."
Three blocks added to `senses.rs`, 101 senses to 133:

- **A Call channel** in each compass sector (11 channels): a friend's
  call from that way, its strength fading over the call's 10 s. *[Correction, 8 December 2026: Read as counts, 11 + 6 + 18 is 35, and 101 + 35 would be 136, not 133. The 11 is the channels each sector now has: the Call channel is one more in each of the 8 sectors, so the three blocks add 8 + 6 + 18 = 32, and 101 + 32 = 133 (senses.rs at 7d0af54: 8 × 11 + 12 + 6 + 18 + 9).]*
- **The instruments** (`Nav`, 6): x and y as shares of the map, the
  heading's sine and cosine (each shifted to 0 to 1), the nearest
  edge's strength, a hit just taken (1 as it lands, 0 after 2 s, from
  `last_hit_tick`). A tank's GPS, gyro compass and hull-hit light.
- **The periscope** (`Contact`, 18): the compass says which eighth;
  the periscope gives the exact bearing (sine, right +; cosine,
  ahead +) and strength of four contacts: the nearest hostile tank
  (with its closing speed, 0.5 still and 1 closing at top speed; its
  aspect, 1 pointing at the tank; and whether it is in the direct
  gun's reach), the nearest thing to take, the nearest depot of ours,
  and a friend's newest call (with its kind, one of three). A
  submarine's plot: bearing, range, closing, aspect.

<!-- form:s3 -->

!html(treadcore-brain-7/form/s3.html)

<!-- /form:s3 -->

<!-- form:g4 -->

!html(treadcore-brain-7/form/g4.html)

<!-- /form:g4 -->

<!-- form:b1 -->

!html(treadcore-brain-7/form/b1.html)

<!-- /form:b1 -->

Each is a few comparisons over lists the observation holds already;
none is a raw list or a picture, so the count is the same on every
map and the cost stays in microseconds.

<!-- form:g5 -->

!html(treadcore-brain-7/form/g5.html)

<!-- /form:g5 -->

Tests: an enemy dead right reads sine 1, cosine 0, its strength,
closing 1 driving at the tank, aspect 1 pointing at it and 0 turned
away; the instruments place the tank; a friend's call north of an
east-facing tank lights the left sector's Call channel at its strength
and the call contact as a Take.

<!-- form:g6 -->

!html(treadcore-brain-7/form/g6.html)

<!-- /form:g6 -->

### C. Calls to friends: a shared queue

`calls.rs`: a team's `Calls`, one queue a match shared by its learned
tanks (as the team board is shared by Commanders). A call is a kind
(help: come to me; attack: the nearest enemy; take: the nearest thing
to take), a place and a tick; it lives 10 s; the queue keeps 16; a
tank calls at most every 2 s. The Signal head is now hold or one of
the three kinds (it was hold or a sector), masked to kinds with
something to point at. Each call is also said in the world as a
`Command::Ping`, so scripted teammates converge on it as they do on
one another's; a teammate's ping heard in the world (`Event::Pinged`)
comes into the queue as an attack call. Brains think in seat order on
one thread, so the queue reads the same in every replay. The census
gives its net team one queue a match. Test: a call is heard by the
others and not its caller, for its life and no longer; the queue keeps
the newest. Nothing yet rewards calling (AI-BRAINZ-PLAN.md section 8,
upgrade 5).

<!-- form:s4 -->

!html(treadcore-brain-7/form/s4.html)

<!-- /form:s4 -->

<!-- form:g7 -->

!html(treadcore-brain-7/form/g7.html)

<!-- /form:g7 -->

### D. Training: evolution strategies in Rust

`learn.rs` and `make train`. A **ground**: the seed's generated map
with a square of grass 49 tiles across round its center, the tank at
the center facing a way the seed draws, the target 10 to 20 tiles off
(12 to 20 to shoot) in a direction the seed draws: an enemy tank
standing still, a neutral depot or a neutral pillbox, in turn by the
seed; nothing else. The enemy is felt at any range (the scenario's
`advantage`): a tank sees 10 tiles, and phase 1 is going to, not
searching. An **episode**: 60 s at most, five decisions a second.

<!-- form:g8 -->

!html(treadcore-brain-7/form/g8.html)

<!-- /form:g8 -->

**Evolution strategies** (Salimans and others 2017): each generation
draws 48 directions in weight space (normal, from the generation's
seed), plays the weights 0.05 along and 0.05 back along each on the
same 12 grounds (97 nets with the weights themselves, 1,164 episodes),
ranks every score from -0.5 to 0.5 (one lucky score cannot pull the
weights alone), estimates the gradient as the rank differences times
the directions, and takes an Adam step (0.02; decay 0.0005). Threads
take episodes from a shared counter. Tests: a ground is open and its
target is where it says; a straight drive reaches each kind inside
30 s and a tank that holds never does; an enemy fired at from inside
the gun's reach is hit; one generation from a seed moves the weights
the same way twice.

<!-- form:s5 -->

!html(treadcore-brain-7/form/s5.html)

<!-- /form:s5 -->

<!-- form:g9 -->

!html(treadcore-brain-7/form/g9.html)

<!-- /form:g9 -->

<!-- form:b2 -->

!html(treadcore-brain-7/form/b2.html)

<!-- /form:b2 -->

Two faults on the way: a world with one seat that the trainer ran
past its end (a guard on `over` now); the trainer's files written
under the crate's folder (`cargo test` runs there; `make train` gives
absolute paths).

<!-- form:g10 -->

!html(treadcore-brain-7/form/g10.html)

<!-- /form:g10 -->

### E. Phase 1: go to. The rule, then the reads

Rule (LR 95, E; `build/train/NOTES.txt` on the Mac): within 3 tiles
inside 60 s on at least 95% of 999 held-out grounds (seeds 9,000,000
on, a third each kind), each kind alone. On the Mac (M1, 8 threads):

<!-- form:g11 -->

!html(treadcore-brain-7/form/g11.html)

<!-- /form:g11 -->

| Net | Enemy | Depot | Pillbox |
| --- | --- | --- | --- |
| first senses (101), 200 generations, 110 s | 96.4% | 100% | 94.3% +/- 1.3 |
| first senses, 500 generations | 99.7% | 100% | **95.2% +/- 1.2: passes** |
| untrained, new senses (133) | 13.2% | 1.8% | 0.3% |
| new senses, 500 generations, 130 s | **100%** | **100%** | **100%** |

With the periscope the net passed every training ground by generation
67 (the compass alone needed hundreds): an exact bearing is what going
to a point wants. `nets/phase1.bin`.

<!-- form:s6 -->

!html(treadcore-brain-7/form/s6.html)

<!-- /form:s6 -->

<!-- form:g12 -->

!html(treadcore-brain-7/form/g12.html)

<!-- /form:g12 -->

### F. Phase 3: drive and shoot. Three rules, in order, each before its run

1. **First rule**: a hit inside 60 s on 95%. Read on the untrained net
   first: it passed at 99.8%, its mortar landing 7,728 shells on a
   tank that never moves. Not a test.
2. **Amended**: the direct gun only (a direct hit counts 1; a direct
   miss or a lobbed shell -0.05; up to 0.2 for closing to the gun's
   reach), and hits a shot at least RuleBot's. Read first: RuleBot
   fires no shot on these grounds (a still tank that never fires is
   no threat to it), and a direct shell at a still tank never misses
   (the untrained net: 666 of 666). Hits a shot is phase 3b's measure,
   a moving target. The untrained net: a direct hit on 44.2%.
3. **Shoot only, from phase 1, 300 generations (83 s)**: a direct hit
   on 999 of 999, 2,995 direct shots all hits, none lobbed, 998 kills.
   But read on phase 1's grounds it had forgotten the going: enemy
   100%, depot 9.3%, pillbox 23.7%.
4. **Amended again: drive and shoot**, all three grounds in turn: the
   enemy shot (a direct hit), the depot and pillbox gone to. Rule: each
   kind 95% on the 999. From phase 1, 400 generations (98 s):

<!-- form:s7 -->

!html(treadcore-brain-7/form/s7.html)

<!-- /form:s7 -->

<!-- form:g13 -->

!html(treadcore-brain-7/form/g13.html)

<!-- /form:g13 -->

<!-- form:b3 -->

!html(treadcore-brain-7/form/b3.html)

<!-- /form:b3 -->

| Ground | Held out |
| --- | --- |
| enemy: a direct hit | **333 of 333** (999 direct hits of 999 shots, 3 a tank, each killed; none lobbed) |
| depot: within 3 tiles | **333 of 333** |
| pillbox: within 3 tiles | **333 of 333** |

`nets/phase3.bin`: one net that drives to a depot or a pillbox, and
drives in on an enemy, holds the mortar and kills it with the gun.

<!-- form:g14 -->

!html(treadcore-brain-7/form/g14.html)

<!-- /form:g14 -->

### G. The census: a team of drive-and-shoot nets

On the census machine at 7d0af54 (`build/net3/NOTES.txt`, before it
played): a team of `nets/phase3.bin` in the trial seat against the
defaults, 110 seeds from 500,000, every map; then a random net of the
same shape on the same seeds. Rule: the trained team above the random
by more than two errors. Expected: both far below the defaults (phase
3 knows nothing of supply, capture, cover or teams).

<!-- form:g15 -->

!html(treadcore-brain-7/form/g15.html)

<!-- /form:g15 -->

<!-- form:b4 -->

!html(treadcore-brain-7/form/b4.html)

<!-- /form:b4 -->

| Team in the trial seat | Every map | Lowest map | Highest map |
| --- | --- | --- | --- |
| nets/phase3.bin (drive and shoot) | **-23.52 +/- 0.38** | island -28.91 +/- 0.42 | fortressislesx -18.02 +/- 0.76 |
| a random net, the same shape (seed:1) | **-20.35 +/- 0.25** | atlantic -23.43 +/- 0.83 | fortressislesx -16.99 +/- 0.57 |
| (LR 96: a random net, the first shape) | -19.30 +/- 0.36 | | |

**The rule fails**: the trained team reads 3.17 +/- 0.45 *below* the
random, seven errors. What it learned on open grass, it does in a
match: it drives straight at the nearest enemy, depot or pillbox. On
the training grounds nothing shoots back and every pillbox is neutral;
in a match the nearest pillbox is often hostile and the nearest enemy
is a team of five under its own guns. The random team dithers near
its start and lives longer. Skills on a clean ground do not carry into
a match until the ground teaches what kills (phase 4, live; hostile
pillboxes and an enemy that fires back on the grounds). The census did
its job: it says the drive-and-shoot net is not yet a better tank, and
by how much. Both censuses took two and a half minutes (the net teams
go down fast).

<!-- form:s8 -->

!html(treadcore-brain-7/form/s8.html)

<!-- /form:s8 -->

<!-- form:g16 -->

!html(treadcore-brain-7/form/g16.html)

<!-- /form:g16 -->

### Lessons

- **Read the rule on the untrained net first.** Two of phase 3's rules
  were met or made meaningless before any training; ten minutes of
  baselines saved a false pass.
- **Train what must be kept.** A net trained only to shoot forgot how
  to go to a depot in 300 generations. A curriculum rehearses.
- **The right sense is worth hundreds of generations.** The periscope
  turned a 500-generation pass into a 67-generation one.

<!-- form:s9 -->

!html(treadcore-brain-7/form/s9.html)

<!-- /form:s9 -->

## 98. The record made part of the source; guided training and training maps planned, 26 October

<!-- form:map2 -->

!html(treadcore-brain-7/form/map2.html)

<!-- /form:map2 -->

Backlog 70. Paul: "OK. All these artifacts: make sure they are reports
in the documentation, and the process of project creation is part of
the MIT open-source experience of developing this. Describe the
process, our interactions. Document our conversations and development
of design using census testing families ... We need to always be
testing on and improving those coefficients. We want to have our
guided training's reward be trained along with our design of
our functions. We might need to create a series of training maps to
assist and place certain situations in a predictable occurrence to test
predictability."

<!-- form:s10 -->

!html(treadcore-brain-7/form/s10.html)

<!-- /form:s10 -->

**The pages, in the repository.** Three pages had been published only
as shared links; each is now a report of the site (`reports/`), so
it ships with the code under the MIT license:

<!-- form:g17 -->

!html(treadcore-brain-7/form/g17.html)

<!-- /form:g17 -->

<!-- form:b5 -->

!html(treadcore-brain-7/form/b5.html)

<!-- /form:b5 -->

- `2026-10-26-the-weight-ledger.html`: rebuilt as a static page from
  the dashboard's data (the dashboard's framework is not
  redistributable), with the day's two default changes added
  (dodge_own_route 1, dodge_horizon 2): 110 weights (68 on 18
  October), 18 defaults changed, the 56 screen reads, 98 censuses.
- `2026-10-26-big-lizard.html`: the map page of LR 93 and 94.
- `2026-10-26-the-learned-tank.html`: already there (LR 97).

<!-- form:g18 -->

!html(treadcore-brain-7/form/g18.html)

<!-- /form:g18 -->

**The process** (`PROCESS.md`): who does what, how a prompt becomes a
commit (with a diagram), where every conversation is kept (the
prompts verbatim in the check-ins; their consequences in the decision
logs and the journal), how the brain is designed by measurement
(weights, families, the census, held-out reads, the run), the fifteen
days, what the process caught, the daily rhythm, and the pages.

<!-- form:g19 -->

!html(treadcore-brain-7/form/g19.html)

<!-- /form:g19 -->

**Guided training and training maps** (`AI-BRAINZ-PLAN.md` section 9):
one scenario file in `scenarios/training/` a behavior, read three
ways: its `[expect]` and floor by `make families` (the scripted
brain), its `[reward]` by `make train GROUND=file` (the net), its
held-out seeds by both. A series of ten training maps, in curriculum
order, the first two done (open ground, the gun); maps 4 to 6 (the
guarded depot, under a shell, an enemy that fires back) next, as the
census of LR 97 asks. Each file is to be written and read on the
scripted brain and the untrained net before any training on it.

<!-- form:s11 -->

!html(treadcore-brain-7/form/s11.html)

<!-- /form:s11 -->

<!-- form:g20 -->

!html(treadcore-brain-7/form/g20.html)

<!-- /form:g20 -->

**The run** stays on the census machine all day on the new defaults
(`build/converge/20261026-181011/`, generation 1 at 18:34), reading
the coefficients; the morning read takes what it found.

<!-- form:g21 -->

!html(treadcore-brain-7/form/g21.html)

<!-- /form:g21 -->

## 99. Training maps from scenario files: the guarded depot learned, the duel not yet, and what a match says, 26 October

<!-- form:map3 -->

!html(treadcore-brain-7/form/map3.html)

<!-- /form:map3 -->

Backlog 70. Paul: "OK. And for this dev version, let's continue to
develop. Implement." The plan of LR 98 (AI-BRAINZ-PLAN.md section 9),
built: one scenario file a behavior, read by the scripted brain and
by the trainer on the same seeds.

<!-- form:s12 -->

!html(treadcore-brain-7/form/s12.html)

<!-- /form:s12 -->

### A. One file, three readings

`scenario.rs`:
- a `[reward]` section;
- `kind = "net"` brains (the net in `file`, else the trainer's; a
  team's nets share one queue of calls);
- `alive` and `dead` checks;
- `run_net`;
- `reward`, which sums the file's terms for the learner's seat:
  `pass`, `alive`, `damage_taken`, `damage_given`, `killed`,
  `depot_taken`, `pillbox_taken`, `pillbox_killed`, and `closer` (the
  share of the way to a point closed, a potential).

<!-- form:s13 -->

!html(treadcore-brain-7/form/s13.html)

<!-- /form:s13 -->

<!-- form:g22 -->

!html(treadcore-brain-7/form/g22.html)

<!-- /form:g22 -->

A term the trainer does not know is refused when the file is read.

`learn.rs`: a `Course` is a built phase or a training map. A
generation's episodes take the courses in turn, so a mix rehearses
what was learned before (LR 97's lesson, built in).
- `make train GROUND=phase1,phase3,scenarios/training/....toml` trains
  on a mix.
- `BASELINE=1` reads the scripted brain first, with a Commander on
  Auto in the net's seat.
- `CHECK=net` reads a net on every course's held-out seeds.

<!-- form:g23 -->

!html(treadcore-brain-7/form/g23.html)

<!-- /form:g23 -->

<!-- form:b6 -->

!html(treadcore-brain-7/form/b6.html)

<!-- /form:b6 -->

`net.rs`: the gun head also takes a live hostile pillbox in direct
reach when no tank is in its sector. A net could not kill a guard
before.

<!-- form:g24 -->

!html(treadcore-brain-7/form/g24.html)

<!-- /form:g24 -->

Tests:
- every training map reads as a course;
- a net plays one the same way twice;
- the scripted reading has no net seat;
- an unknown reward term is refused;
- the gun takes a hostile pillbox in reach, and never a neutral one,
  a dead one, or one out of reach.

<!-- form:g25 -->

!html(treadcore-brain-7/form/g25.html)

<!-- /form:g25 -->

### B. Maps 4 to 6, read before training

Rules in `build/train/NOTES-maps.txt` (the Mac), before any training.
Held-out seeds from 9,000,000:

| Map | Scripted brain | Untrained net | Floor |
| --- | --- | --- | --- |
| 4. the guarded depot: a hostile pillbox 3 tiles before a neutral depot, the tank 18 off; pass: the depot taken, alive, in 60 s | 100% (300) | 0% | 80% |
| 5. under a shell: rolling at full speed, a shell within 2.5 tiles in 1.5 to 3.5 s; pass: not hit | 99.8% (1,000) | 79.3% | 99% |
| 6. an enemy that fires back: a RuleBot 16 tiles off; pass: it destroyed, alive, in 60 s | 20.3% (300) | 0% | 50% |

Each untrained reading is under its floor, so each map is a test. Map
6's floor is above the scripted brain's own reading, on purpose: the
plan's "half the duels won".

<!-- form:s14 -->

!html(treadcore-brain-7/form/s14.html)

<!-- /form:s14 -->

<!-- form:g26 -->

!html(treadcore-brain-7/form/g26.html)

<!-- /form:g26 -->

### C. Training, with rehearsal

| Run | Courses | Generations | Result on held-out seeds |
| --- | --- | --- | --- |
| map4 (from nets/phase3.bin) | phase 1, phase 3, map 4 | 400 (7 min) | map 4 **93.7% +/- 1.4 (281 of 300): passes**; phase 1 99.1 to 100%, phase 3 99.7 to 100%: kept |
| map6 (from map4) | phase 1, 3, maps 4, 5, 6 | 500 (12 min) | map 4 98.7%; map 5 92.1% +/- 0.9 (floor 99); map 6 0% (reward -1.12, untrained -2.08); phases 1 and 3 97.3 to 100% |
| map6b (from map6) | the same, maps 5 and 6 twice each | 800 (22 min) | a plateau: map 5 92.9% +/- 0.8, map 6 0% (reward -1.08), map 4 99.3%; phase 1's enemy ground fell to 89.2%: not kept |

<!-- form:s15 -->

!html(treadcore-brain-7/form/s15.html)

<!-- /form:s15 -->

`nets/map4.bin` passes every course it trained on. Maps 5 and 6 did
not pass. Map 5 rose from 79% to 93% and stopped short of the scripted
dodge's 99%. On map 6 the trades improved (reward -2.08 to -1.08) but
no duel was won. Evolution on a mix of five courses with a flat score
moved slowly, then not at all. The lesson for the next maps: one new
map at a time beside its rehearsal, as map 4 was, rather than two
hard maps at once.

<!-- form:g27 -->

!html(treadcore-brain-7/form/g27.html)

<!-- /form:g27 -->

### D. The census: a match is about staying alive

On the census machine, in a worktree beside the run
(`~/code/treadcore-net/build/net4/NOTES.txt` before it played), a team
of `nets/map4.bin` on LR 97's seeds: **-24.29 +/- 0.45**. The rule
(above the random net's -20.35 and phase 3's -23.52 by two errors)
fails.

<!-- form:g28 -->

!html(treadcore-brain-7/form/g28.html)

<!-- /form:g28 -->

Every match's log (`g-*.log`) says why, the same for every net:

| Team in the trial seat | Deaths a match (of 20) | Kills | Held | Score |
| --- | --- | --- | --- | --- |
| a random net | 18.3 | 0.8 | 1.8 | 4.7 |
| nets/phase3.bin | 19.0 | 1.0 | 1.9 | 2.8 |
| nets/map4.bin | 18.6 | 0.9 | 1.9 | 2.2 |
| (the scripted teams beside them, one match's log) | 11 to 28 | 21 to 40 | 5.5 to 10.6 | about 27 a seat |

Five tanks with three respawns each can die 20 times. Every net team
uses up nearly all of them and kills about once a match. It never
builds and never revives. The census reads all three nets as nearly
the same tank. The differences between them, a few points of score,
are in the parts of a match no net does yet.

<!-- form:s16 -->

!html(treadcore-brain-7/form/s16.html)

<!-- /form:s16 -->

<!-- form:g29 -->

!html(treadcore-brain-7/form/g29.html)

<!-- /form:g29 -->

<!-- form:b7 -->

!html(treadcore-brain-7/form/b7.html)

<!-- /form:b7 -->

**So the census cannot tell these nets apart until one survives.**
The next maps are those that teach survival in a real match:
- low and far from home (resupply, map 7);
- a hurt tank's retreat;
- an episode that is a real match's first minutes, scored on staying
  alive.

<!-- form:g30 -->

!html(treadcore-brain-7/form/g30.html)

<!-- /form:g30 -->

An alternative is proposed beside the curriculum (section E).

### E. A proposal: one head inside the scripted brain

Phase 8 of LR 95 hands the Commander's work to a net one head at a
time, at the end. The census suggests doing it the other way first.
Put a net inside the Commander for one narrow skill: the dodge's
choice of where to drive, or the gun's lead. The scripted brain keeps
everything that keeps a team alive, and the census reads the net's one
skill in real matches now. It would read in the census as any weight
change does, because everything else is the defaults. For Paul to
choose.

<!-- form:s17 -->

!html(treadcore-brain-7/form/s17.html)

<!-- /form:s17 -->

<!-- form:g31 -->

!html(treadcore-brain-7/form/g31.html)

<!-- /form:g31 -->

## 100. Survival maps: low armor means home, the drones were missing, and the first net to climb off the bottom, 26 October

<!-- form:map4 -->

!html(treadcore-brain-7/form/map4.html)

<!-- /form:map4 -->

Backlog 70. Paul: "Survival maps. Implement." The census of LR 99
said every net team dies nearly every time it can; these maps teach
staying alive, one at a time beside the rehearsal.

<!-- form:s18 -->

!html(treadcore-brain-7/form/s18.html)

<!-- /form:s18 -->

### A. The maps and the format

Scenario `[[tank]]`s now start hurt and short: `armor` (a share) and
`shells`. The outcome keeps each tank's armor at the start and the
end and when it first went down. New reward terms: `alive_time` (the
share of the run alive) and `armor_gained`. New check:
`armor_at_least`. Rules were written in `build/train/NOTES-maps.txt`
before each run.

<!-- form:g32 -->

!html(treadcore-brain-7/form/g32.html)

<!-- /form:g32 -->

| Map | The situation | Pass | Scripted | Untrained |
| --- | --- | --- | --- | --- |
| 7. low and far from home | 30% armor, 2 shells, home 18 tiles off, a RuleBot 12 off | alive at 60 s, armor >= 60% | 53.3% | 0% |
| 7a. low, go home (added after 7's first run) | map 7 with no enemy | alive at 30 s, armor >= 90% | 100% | 0% |
| 8. outnumbered (amended before training) | half armor, home 8 off with its pillbox, two RuleBots 14 off | alive at 45 s | 74.7% | 0.7% |

Map 8 as first drawn (home 10, enemies 9) was lived by the scripted
brain on 5% of 300. No retreat was possible, so it taught nothing; it
was amended before any training.

<!-- form:s19 -->

!html(treadcore-brain-7/form/s19.html)

<!-- /form:s19 -->

<!-- form:g33 -->

!html(treadcore-brain-7/form/g33.html)

<!-- /form:g33 -->

### B. What happened, in order

1. **Map 7 from the map 4 net: 0 of 300**, no progress in 400
   generations.
2. **Map 7a first** (low armor means home, no enemy): **99.7%**, with
   every rehearsed course kept. The split worked.
3. **Map 7 from 7a: still 0.** Traced: every death came 2.7 to 4.2 s
   in, from a 35-damage hit.
4. **Map 5 stalled** at 90 to 93% against the scripted dodge's 99.8%.
   Probes followed:
   - an oracle with the net's drive actions and a straight-line model
     dodged 88.5%;
   - the same nine actions played forward in a copy of the world
     dodged **300 of 300**, renewed every decision, every 2 s (as
     NetBrain does) or near the point.

   The actions were enough; the senses were not. The compass's
   ShellComing folds how soon and how near into one number at 45
   degrees. **The shell contact** (5 senses: the impact's bearing as a
   sine and cosine, nearness, how soon, inside the splash) took map 5
   to **95.9%** (959 of 1,000), and a further 400 generations held
   there (95.5%).
5. **The 35-damage hit was a strike drone** (`STRIKE_DAMAGE`), not the
   mortar (70). A scripted tank keeps interceptors up, the bubble the
   game is built round. The net's drone head had been held since phase
   0, and it had no sense of the air. So two changes:
   - **the drone head is on**: an interceptor while fewer than four are
     up; a recon orbiting 8 tiles ahead while none is up; a strike at
     the nearest hostile tank within a strike's reach; a longshot at
     the nearest hostile structure, pillbox or tank; each masked to a
     bay with one and something to do;
   - **the air contact** (5 senses: the nearest hostile drone's bearing
     and nearness, whether it dives, the tank's own bubble as a share
     of four).

   Both new blocks go last, so an older net is widened with zero
   weights (`Net::widen`) and computes exactly what it did (a test).
6. **Map 7 from the map 5 net, drones on: 44.3% +/- 2.9** (133 of 300,
   from 0; the scripted brain 53.3%). Map 4 98.3%, map 7a 99.0%, map 5
   94.3%, phase 3 passes. Phase 1's enemy ground fell to 64.9%. The
   failures were read before anything was changed: in 114 of the 117
   the net had destroyed the enemy before reaching it (its drones and
   gun). As written, phase 1 fails there. Counting a destroyed enemy as
   reached, 99.1%; that reading was chosen after the result and is
   marked so. `nets/map7.bin`.

<!-- form:s20 -->

!html(treadcore-brain-7/form/s20.html)

<!-- /form:s20 -->

<!-- form:g34 -->

!html(treadcore-brain-7/form/g34.html)

<!-- /form:g34 -->

<!-- form:g35 -->

!html(treadcore-brain-7/form/g35.html)

<!-- /form:g35 -->

### C. The match reading

`make train CHECK=net MATCH=40`: seat 9 of a dealt match (a ranger of
team 0; nobody follows it), the net or its own scripted brain, first 3
minutes, 40 seeds from 8,000,000, three respawns. It sits between the
maps and the census:

<!-- form:g36 -->

!html(treadcore-brain-7/form/g36.html)

<!-- /form:g36 -->

<!-- form:b8 -->

!html(treadcore-brain-7/form/b8.html)

<!-- /form:b8 -->

| Seat 9 | First down (s of 180) | Deaths in 3 min | Never down |
| --- | --- | --- | --- |
| nets/map4.bin | 96 +/- 10 | 1.77 | 11 of 40 |
| nets/map7a.bin (home when low) | 64 +/- 9 | 3.08 | 5 of 40 |
| nets/map5.bin (the shell contact, no drones) | 100 +/- 9 | 1.73 | 9 of 40 |
| **nets/map7.bin (drones on)** | **129 +/- 9** | **0.82** | **16 of 40** |
| the scripted ranger | 163 +/- 5 | 0.33 | 28 of 40 |

Going home when low made a net worse in a match: what killed it there
was not low armor. The bubble halved the deaths.

<!-- form:s21 -->

!html(treadcore-brain-7/form/s21.html)

<!-- /form:s21 -->

<!-- form:g37 -->

!html(treadcore-brain-7/form/g37.html)

<!-- /form:g37 -->

### D. The census

On the census machine at 814d601, in a worktree beside the run (rule
in `build/net7/NOTES.txt` first): a team of `nets/map7.bin`, LR 97's
seeds. **-20.33 +/- 0.27.** The rule asks for more than two errors
above the random net (-20.35 +/- 0.25); it is level: **the rule
fails**. Against LR 99's map 4 net (-24.29 +/- 0.45) it is **+3.96 +/-
0.53**, the first net to climb off the bottom.

<!-- form:g38 -->

!html(treadcore-brain-7/form/g38.html)

<!-- /form:g38 -->

| Team in the trial seat | Deaths a match (of 20) | Kills | Held | Score |
| --- | --- | --- | --- | --- |
| a random net (LR 97) | 18.3 | 0.8 | 1.8 | 4.7 |
| nets/map4.bin (LR 99) | 18.6 | 0.9 | 1.9 | 2.2 |
| **nets/map7.bin** | **16.6** | **3.7** | **2.1** | **5.3** |

Four times the kills, two fewer deaths, and the highest score of any
net team. Still far under the scripted teams, about 27 a seat.

<!-- form:s22 -->

!html(treadcore-brain-7/form/s22.html)

<!-- /form:s22 -->

<!-- form:g39 -->

!html(treadcore-brain-7/form/g39.html)

<!-- /form:g39 -->

### E. Next

- Map 8 (outnumbered, 15.7% untrained on it) and map 6 (the duel) with
  the drones on.
- Map 5's last 3% (where the misses are).
- Phase 1's enemy ground rewritten so destroying the enemy counts,
  with its rule written before the next read.
- Then the census again on these seeds.

<!-- form:s23 -->

!html(treadcore-brain-7/form/s23.html)

<!-- /form:s23 -->

### Lessons

- **Trace a death before training against it.** Four runs trained
  against "dodge the mortar"; the killer was a drone.
- **Probe the bound before blaming the learner.** The oracle said the
  actions could dodge everything; that pointed at the senses.
- **A step map teaches what a hard map cannot.** Map 7a went from 0
  to 99.7% where map 7 alone never moved.

<!-- form:s24 -->

!html(treadcore-brain-7/form/s24.html)

<!-- /form:s24 -->

## 101. The morning read of 27 October: thirty generations, no candidate

<!-- form:map5 -->

!html(treadcore-brain-7/form/map5.html)

<!-- /form:map5 -->

Paul: "Good morning. Please check." The run of 26 October
(`build/converge/20261026-181011/`, on the defaults with
dodge_horizon 2, from 18:10) played 30 generations overnight: 380
censuses, none failed. Seven trials read past two errors on 55 seeds;
each was read on 400 fresh seeds twice:

<!-- form:g40 -->

!html(treadcore-brain-7/form/g40.html)

<!-- /form:g40 -->

| Trial | Held out |
| --- | --- |
| gen5/sample-1 | +0.01 +/- 0.25, +0.18 +/- 0.26 |
| gen6/sample-1 | -0.18 +/- 0.19, -0.00 +/- 0.20 |
| gen13/sample-0 | -0.02 +/- 0.28, -0.04 +/- 0.26 |
| gen19/screen-w_called.lo | +0.17 +/- 0.29, -0.25 +/- 0.27 |
| gen24/sample-0 | +0.09 +/- 0.10, -0.02 +/- 0.11 |
| gen25/sample-2 | +0.58 +/- 0.26, +0.35 +/- 0.27 |
| gen26/screen-w_site_small.hi | -0.10 +/- 0.09, -0.01 +/- 0.09 |

No candidate: the run's EXPECTED (LR 92) holds. The defaults sit at or
near the top of every weight read so far. Seven lucky 55-seed reads
fell back into the noise on 400 seeds; the held-out rule kept them
out. gen25/sample-2 (connect_bases 0.375, kite_in 4.5, site_area 800,
w_pos_connect 2) passed one read and not the other; its weights are
worth reading apart if the fit keeps pointing there. The run goes on. *[Correction, 8 December 2026: Of the seven, six fell back on both reads; gen25/sample-2's first read, +0.58 ± 0.26, is 2.2 errors out, which is why it passed one read and not the other.]*

<!-- form:s25 -->

!html(treadcore-brain-7/form/s25.html)

<!-- /form:s25 -->

<!-- form:g41 -->

!html(treadcore-brain-7/form/g41.html)

<!-- /form:g41 -->

Release 0.2.0: the draft waits, as it should (tagged 18:34 on 26
October; day 1 opens at 18:34 today). The site serves the new report
pages.

<!-- form:g42 -->

!html(treadcore-brain-7/form/g42.html)

<!-- /form:g42 -->

<!-- form:b9 -->

!html(treadcore-brain-7/form/b9.html)

<!-- /form:b9 -->

**Read again at 08:42.** The run is at generation 35: 432 censuses in
this run, 680 in the machine's ledger (`make ledger`), none failed.
Two more trials were read held out:

<!-- form:g43 -->

!html(treadcore-brain-7/form/g43.html)

<!-- /form:g43 -->

| Trial | Held out |
| --- | --- |
| gen33/sample-6 (bridge_soft 6.9, castle_inside 5.0, commit 0.2, landfall_wait 20) | +0.27 +/- 0.18, -0.05 +/- 0.17 |
| gen34/sample-10 (bridge_reach 80, fetch_gather 40, junction_clear 3.4, w_in_range 1.4) | +0.84 +/- 0.25, +0.37 +/- 0.25 |

There is still no candidate. The fit of generation 34 covers 87
weights, and none has an expected gain at its fitted best of two
errors or more. The largest:
- w_stick +0.71 +/- 0.63;
- w_threat +0.60 +/- 0.34;
- press_odds +0.59 +/- 0.40;
- w_near +0.55 +/- 0.47;
- w_smooth +0.51 +/- 0.26.

<!-- form:s26 -->

!html(treadcore-brain-7/form/s26.html)

<!-- /form:s26 -->

Each sits at the end of its searched range (double its default). They
are where the run's draws go next.

<!-- form:g44 -->

!html(treadcore-brain-7/form/g44.html)

<!-- /form:g44 -->

## 102. Generations watched: clips, a gauntlet of single decisions, the match reading, and the cost, 27 October

<!-- form:map6 -->

!html(treadcore-brain-7/form/map6.html)

<!-- /form:map6 -->

Paul: "Can I get a short GIF of every generation of the tank AI
battling? Show reaction measurements and progress on the census. For each
generation (or major milestone), show the capability of the tank AI
during its action. Write a lab report in HTML. Describe our methods of
using training based on recently designed brainz, which we are using
as a basis to help develop the sandbox for testing and training.
Describe the quality of improvements. Describe the computation time of
using the tank with its AI and only its AI. We want to watch short
clips of action. Please create a set of gauntlets of tests with maps for
testing, and single decisions with little distraction for testing."

<!-- form:s27 -->

!html(treadcore-brain-7/form/s27.html)

<!-- /form:s27 -->

The report as a page: `reports/2026-10-27-generations.html` (with
`reports/clips/`), https://claude.ai/artifact/Vg35Adn3MmqibS7k69HLW7.

### A. The tools

**Reactions in the scenario format.** The outcome records, for each
seat: the first direct shot, the first indirect shot, the first move
of more than a tile, and the first launch of each drone kind.

<!-- form:s28 -->

!html(treadcore-brain-7/form/s28.html)

<!-- /form:s28 -->

- New checks: `fires_within` and `launched`.
- A file's `reaction` (`fire`, `lob`, `move`, `launch:interceptor`)
  names the reaction it times.
- `[[drone]]` puts a hostile drone in the air (a strike at a seat, a
  longshot, a recon), so a test can send a strike with nothing else on
  the map.

<!-- form:g45 -->

!html(treadcore-brain-7/form/g45.html)

<!-- /form:g45 -->

<!-- form:b10 -->

!html(treadcore-brain-7/form/b10.html)

<!-- /form:b10 -->

**The gauntlet** (`scenarios/gauntlet/`, `make gauntlet`): nine
single-decision tests, each on open grass with nothing else, 3.5 to
30 s. Each brain plays the same 200 seeds from 9,500,000: the scripted
brain (a Commander in the net's seat), the untrained net, and every
milestone net in `nets/`. The output is the share passed and the
median reaction, also written to `build/train/gauntlet.tsv`.

<!-- form:g46 -->

!html(treadcore-brain-7/form/g46.html)

<!-- /form:g46 -->

**Clips** (`clip.rs`, `make clips`):
- A recording (`scenario::Recording`, `run_record`; `learn::play_on`
  for built grounds) keeps the map's tiles round the learner once and
  a frame every 0.1 s.
- `clip::render` draws a frame in plain Rust: the site's night field,
  the learner in blue with an armor bar, the enemy in red, shells
  with their landing marked, drones as diamonds, hits as white rings,
  and a caption in a 3 by 5 pixel font.
- Each frame goes out as a PPM; `ffmpeg` with a palette of its own
  makes the GIF.
- Each milestone plays its defining test on the first held-out seed it
  passes; the untrained net plays its first seed. Ten clips, 852 KB, in
  8 s.

<!-- form:g47 -->

!html(treadcore-brain-7/form/g47.html)

<!-- /form:g47 -->

<!-- form:b11 -->

!html(treadcore-brain-7/form/b11.html)

<!-- /form:b11 -->

**The match reading** now counts damage dealt and kills by seat 9,
besides its deaths.

**Timing** (`TIMING=1`): one thread, nets/map7.bin.

### B. The gauntlet

Share passed of 200, with the median reaction in seconds:

| Test | Scripted | Untrained | P1 | P3 | Map 4 | Map 7a | Map 5 | Map 7 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| G1 fire at an enemy in reach | 100 (0.05) | 100 | 98 | 100 | 100 | 100 | 100 | 100 (0.65) |
| G2 an enemy behind | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 (1.05) |
| G3 a shell on a standing tank | 100 (1.30) | 41.5 | 82 | 100 | 86 | 92.5 | 100 (0.70) | 69.5 |
| G4 a strike drone coming | 95.5 (0.30) | 96 | 75 | 44 | 88.5 | 98.5 | 96.5 | 70 |
| G5 low armor, home in sight | 100 | 0 | 0 | 2 | 32 | 50 | 10.5 | 25.5 |
| G6 a depot to take | 100 | 3.5 | 0 | 20 | 0 | 0 | 0 | 2 |
| G7 a pillbox from outside its ring | 88.5 | 53.5 | 52.5 | 57 | 60.5 | 62 | 53 | 26 |
| G8 out of a pillbox's ring | **0** | 77.5 | 87.5 | 88 | **100** | 89 | 94 | 43 |
| G9 a depot across the water | 100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

The gauntlet shows four things the training maps did not:

- **Shortcuts.** The map 7a net went home 99.7% when low on armor and
  shells (its map) but 50% when only armor is low (G5): it learned
  "few shells, go home". The map 4 net takes a guarded depot 98% but
  an unguarded one 0% (G6): it learned the scene, not the depot.
- **The scripted brain's blind spot** (G8). Inside a hostile pillbox's
  ring at 40% armor it fights and dies every time; every net does
  better, and the map 4 net escapes on all 200.
- **Terrain is untrained** (G9: every net 0%).
- **Trade-offs.** The map 7 net, the best in matches, is worse than the
  map 5 net at G3, G7 and G8. *[Correction, 8 December 2026: The table shows the map 7 net worse than the map 5 net at G4 too: 70 against 96.5.]*

<!-- form:s29 -->

!html(treadcore-brain-7/form/s29.html)

<!-- /form:s29 -->

<!-- form:g48 -->

!html(treadcore-brain-7/form/g48.html)

<!-- /form:g48 -->

<!-- form:b12 -->

!html(treadcore-brain-7/form/b12.html)

<!-- /form:b12 -->

Two tests are easier than meant. G1 and G2 pass for the untrained net
because the gun fires into any sector without turning, and the
drone's strike counts as a hit; G2 tests no turning.

<!-- form:g49 -->

!html(treadcore-brain-7/form/g49.html)

<!-- /form:g49 -->

### C. The match reading, every generation

Seat 9, 40 matches from 8,000,000, first 3 minutes, all on today's
code (the drone head on for every net; phase 1 and 3 never trained
with it):

<!-- form:g50 -->

!html(treadcore-brain-7/form/g50.html)

<!-- /form:g50 -->

| Seat 9 | First down (s) | Deaths | Never down | Damage dealt | Kills |
| --- | --- | --- | --- | --- | --- |
| untrained | 155 +/- 7 | 0.42 | 29 | 11 +/- 4 | 0.07 |
| phase 1 | 48 +/- 5 | 3.40 | 0 | 54 +/- 7 | 0.50 |
| phase 3 | 50 +/- 5 | 2.75 | 0 | 49 +/- 11 | 0.35 |
| map 4 | 88 +/- 10 | 1.95 | 11 | 33 +/- 8 | 0.23 |
| map 7a | 67 +/- 9 | 2.05 | 6 | 28 +/- 9 | 0.28 |
| map 5 | 100 +/- 10 | 1.57 | 13 | 29 +/- 8 | 0.12 |
| map 7 | 129 +/- 9 | 0.82 | 16 | 27 +/- 8 | 0.20 |
| the scripted ranger | 163 +/- 5 | 0.33 | 28 | 63 +/- 8 | 0.70 |

Living and fighting pull apart. The untrained net lives because it
does nothing. The first nets fight and die three times in three
minutes. The survival maps moved the map 7 net toward the scripted
ranger's corner on deaths, at half its damage. LR 100's readings of
the map 4 and 7a nets (96 s, 64 s) were taken before the drone head
was on; these are on today's code.

<!-- form:s30 -->

!html(treadcore-brain-7/form/s30.html)

<!-- /form:s30 -->

<!-- form:g51 -->

!html(treadcore-brain-7/form/g51.html)

<!-- /form:g51 -->

### D. The cost of the AI alone

Apple M1, one thread unless said:

<!-- form:g52 -->

!html(treadcore-brain-7/form/g52.html)

<!-- /form:g52 -->

| Measure | Result |
| --- | --- |
| A decision: 143 senses and the forward pass, 16,431 weights | 10.6 us (94,000 a second) |
| A phase 3 episode (one tank and its target) | 2.1 ms |
| 120 s of a 16-seat match, every seat a net | 0.61 s, 197 times real time; brains 10.9 us a seat-tick, the world 80 us a tick |
| The same, every seat scripted | 0.68 s, 177 times real time; brains 13.3 us a seat-tick, the world 69 us a tick |
| Phase 1, 500 generations of 1,164 episodes, 8 threads | 130 s |
| Map 7 with rehearsal, 400 generations of 2,037 episodes | 705 s |

<!-- form:s31 -->

!html(treadcore-brain-7/form/s31.html)

<!-- /form:s31 -->

### E. Method: the sandbox is the scripted brain's

Every tool built for the scripted brain became a tool for the learned
one:
- the deterministic world and its `Observation`;
- the scenario files of the families (now with a `[reward]` and a net
  seat), read for both brains on the same seeds;
- the rule written first, read on the untrained net and the scripted
  brain before any training;
- the census as the last judge.

<!-- form:s32 -->

!html(treadcore-brain-7/form/s32.html)

<!-- /form:s32 -->

The gauntlet is the families' idea made small: one decision, many
seeds, a share and its error.

<!-- form:g53 -->

!html(treadcore-brain-7/form/g53.html)

<!-- /form:g53 -->

### F. Next

- G5 and G6 become training maps against the shortcuts (low armor
  with full shells; an unguarded depot).
- Map 8 and the duel with the drones.
- The census again on the same seeds.

<!-- form:s33 -->

!html(treadcore-brain-7/form/s33.html)

<!-- /form:s33 -->

## 103. The school: the learned tank trains until stopped; and more than one census machine, 27 October

<!-- form:map7 -->

!html(treadcore-brain-7/form/map7.html)

<!-- /form:map7 -->

Paul: "We will continue to test. Are we training both brainz and net
AI?" Then: "Yes. Build it and start it on the Mac, please. Also, if I
get more CPU, is there a way to have multiple census machines?"

<!-- form:s34 -->

!html(treadcore-brain-7/form/s34.html)

<!-- /form:s34 -->

### A. Both brains training at once

| Brain | Loop | Where |
| --- | --- | --- |
| The scripted brain's 110 weights | `make converge` (LR 92), since 26 October 18:10 | the census machine, 24 threads |
| The learned tank | `make school` (here), since 27 October | the Mac, 8 threads |

**`make school`** runs the curriculum as `make converge` runs the
census.
- **Each round:** the next map not yet passed, listed twice beside
  every passed course; 300 generations from the best net so far.
  Then every course is read on its held-out seeds.
- **Keeping a net:** only if the target rose by more than two combined
  errors and no passed course fell under its floor. A target at its
  floor joins the passed.
- **The gauntlet:** a kept net gets it, and its table is saved by
  round.
- **Logs:** `build/school/` holds `log.txt`, `rounds.tsv`, `best.bin`,
  each kept round's net and `state.txt`.
- **Stopping:** `touch build/school/STOP` ends it after the round in
  hand, and it resumes from `best.bin` and `state.txt`. It also ends
  when every map is passed, or after rounds with nothing kept (three
  times the open maps' count).

<!-- form:s35 -->

!html(treadcore-brain-7/form/s35.html)

<!-- /form:s35 -->

<!-- form:g54 -->

!html(treadcore-brain-7/form/g54.html)

<!-- /form:g54 -->

<!-- form:b13 -->

!html(treadcore-brain-7/form/b13.html)

<!-- /form:b13 -->

The rule is in `build/school/NOTES.txt`, written before it played.

**Two new training maps against the gauntlet's shortcuts** (LR 102):
- **map 9:** low armor with full shells, home 15 tiles off (G5 asks
  at 10);
- **map 10:** an unguarded depot 14 tiles off, 30 s (G6 asks at 8 in
  20 s).

<!-- form:g55 -->

!html(treadcore-brain-7/form/g55.html)

<!-- /form:g55 -->

Read first:

| Map | Scripted | Untrained | nets/map7.bin |
| --- | --- | --- | --- |
| 9 | 100% | 0% | 11.3% |
| 10 | 100% | 0% | 11.7% |

**An amendment, written before the school's first read.** Phase 1's
enemy ground counts an enemy destroyed as reached. LR 100 found 114
of 117 of the map 7 net's "failures" there were targets it had killed
on the way.

<!-- form:g56 -->

!html(treadcore-brain-7/form/g56.html)

<!-- /form:g56 -->

**Started** from `nets/map7.bin`, with phases 1 and 3 and maps 4 and
7a passed. The queue: 9, 10, 5, 7, 8, 6.

<!-- form:g57 -->

!html(treadcore-brain-7/form/g57.html)

<!-- /form:g57 -->

### B. More than one census machine

Yes, within the rule that a census is one machine's (CENSUS.md
section 5). The census is many independent matches, and the run is
many independent censuses, so machines scale it at the level of whole
censuses, never of jobs within one:

<!-- form:s36 -->

!html(treadcore-brain-7/form/s36.html)

<!-- /form:s36 -->

<!-- form:b14 -->

!html(treadcore-brain-7/form/b14.html)

<!-- /form:b14 -->

1. **More cores in one machine.** Nothing to build: `JOBS` is `nproc`.
   A census's time falls with cores until the machine's memory
   bandwidth is the limit.
2. **Several machines, one run.** Each machine plays whole censuses
   from one shared queue: the run writes each generation's trials as
   files, each machine takes the next trial, plays it on its own
   frozen binary, and returns its census folder, with `HOST` in
   `run.env`. The ledger already joins machines' rows without pooling
   them (`ledger.py --merge`, LR 92). The fit can use every row, since
   each is a complete paired reading on one machine. A held-out read is
   one census, so it too stays on one machine. Machines of different
   architectures (an ARM Mac beside the x86 census machine) play
   different matches; their rows are still each a valid paired
   reading. A trial that passes on one machine is read held out on
   that machine. The work is a small worker script and the run reading
   a queue directory; it is planned (CENSUS.md section 5a), to build
   when a second machine arrives.
3. **The learned tank on several machines.** Evolution's episodes are
   independent, but a generation waits on all of them, so splitting
   one generation across a network costs more than it gains. Instead,
   each machine runs its own school on its own seeds (an island
   model), and the best net by the gauntlet and the match reading is
   carried to the others each night. On a GPU machine, gradient
   training (Burn, AI-BRAINZ-PLAN.md section 8) is the other road.

<!-- form:g58 -->

!html(treadcore-brain-7/form/g58.html)

<!-- /form:g58 -->

## 104. Reading the reports: what is read, what is adjusted; and a fleet of census machines, 27 October

<!-- form:map8 -->

!html(treadcore-brain-7/form/map8.html)

<!-- /form:map8 -->

Paul: "Write a lab report describing what you read and adjust when
reading these reports. If I were to install Copal on more CPUs, can I
get a fleet of these working in tandem? How do we orchestrate this?"

<!-- form:s37 -->

!html(treadcore-brain-7/form/s37.html)

<!-- /form:s37 -->

### A. What is read, in order

Two loops are running (LR 103), so a read covers two machines. Each
is read the same way: first whether the loop is alive, then what it
decided, then whether what it decided is true, and last what it
costs.

<!-- form:s38 -->

!html(treadcore-brain-7/form/s38.html)

<!-- /form:s38 -->

<!-- form:g59 -->

!html(treadcore-brain-7/form/g59.html)

<!-- /form:g59 -->

**The school** (the Mac, `build/school/`):

| Step | File | What is asked of it |
| --- | --- | --- |
| 1 | `pgrep -fl school`, `run.log`'s last line | alive, which round, which map, and whether `caffeinate` still holds the Mac awake |
| 2 | `rounds.tsv` | each round's target, its share before and after on held-out seeds, the error, kept or not, passed or not, and the seconds it took |
| 3 | `rounds.tsv`, a map's rows read together | a map's "before" against its own last "after": an open map can slip while the others train |
| 4 | `state.txt` | the passed courses; every one held its floor (the rule guards them) |
| 5 | `gauntlet-round*.tsv`, every kept round side by side | each single decision against round 0's net: what was learned, what was lost |
| 6 | the reaction columns | a share passed with a reaction far later than before is a different skill |
| 7 | the seconds column | the cost: each passed map adds courses to every generation |
| 8 | `NOTES.txt` | the rule as written before the run, to judge each decision by it and not by hindsight |

**The run** (the census machine, `build/converge/<run>/`, over ssh):

| Step | File | What is asked of it |
| --- | --- | --- |
| 1 | `pgrep -af census-bin`, `uptime` | alive, its load |
| 2 | `progress.txt`'s tail | the generation, censuses in the ledger, failures |
| 3 | `candidates.txt` | any trial through both held-out reads |
| 4 | `progress.txt`, the candidate's lines | its 55-seed reading, both 400-seed reads, and the "best-less" reads that take one weight out at a time |
| 5 | the trial's `.weights` against `defaults.toml` | what exactly changed |
| 6 | the fit's largest expected gains | where the run is looking next |

### B. What the school's reports said at 11:03

Started 09:30 from `nets/map7.bin`; round 8 in hand; 7 of 8 rounds
kept.

<!-- form:g60 -->

!html(treadcore-brain-7/form/g60.html)

<!-- /form:g60 -->

| Round | Map | Before | After +/- error | Floor | Result | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 09 low armor, full shells | 11.3% | 100.0% +/- 0.0 | 95% | kept, passed | 460 |
| 1 | 05 under a shell | 93.7% | 95.2% +/- 0.7 | 99% | not kept | 435 |
| 2 | 07 low and far from home | 15.3% | 51.3% +/- 2.9 | 80% | kept | 622 |
| 3 | 08 outnumbered | 56.7% | 78.3% +/- 2.4 | 80% | kept | 739 |
| 4 | 06 an enemy that fires back | 0.0% | 16.0% +/- 2.1 | 50% | kept | 822 |
| 5 | 10 an unguarded depot | 10.7% | 97.7% +/- 0.9 | 90% | kept, passed | 569 |
| 6 | 08 outnumbered | 54.7% | 77.0% +/- 2.4 | 80% | kept | 897 |
| 7 | 06 an enemy that fires back | 2.0% | 29.7% +/- 2.6 | 50% | kept | 909 |

The gauntlet of every kept net, share passed of 200 seeds (%):

| Test | r0 | r2 | r3 | r4 | r5 | r6 | r7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1 fire in reach | 100.0 | 100.0 | 99.5 | 99.0 | 99.0 | 81.0 | 86.5 |
| G2 an enemy behind | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 |
| G3 a shell on a standing tank | 100.0 | 100.0 | 99.5 | 99.5 | 100.0 | 100.0 | 100.0 |
| G4 a strike drone coming | 95.0 | 72.0 | 34.0 | 92.0 | 90.5 | 92.0 | 97.5 |
| G5 low armor, home in sight | 98.5 | 87.5 | 90.0 | 90.0 | 99.5 | 99.5 | 96.0 |
| G6 a depot to take | 70.0 | 0.0 | 81.0 | 6.5 | 79.0 | 78.0 | 70.0 |
| G7 a pillbox from outside its ring | 43.0 | 49.0 | 12.5 | 23.5 | 27.5 | 25.5 | 27.0 |
| G8 out of a pillbox's ring | 93.0 | 86.0 | 43.0 | 57.0 | 12.5 | 48.5 | 32.5 |
| G9 a depot across the water | 7.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |

Findings:

1. **Two maps learned in one round each:** 9 (11% to 100%) and 10
   (11% to 98%). The shortcut maps did their job: G5 and G6 recovered
   with them (G6 0% in round 2, 79% after map 10).
2. **What is passed stays passed.** All six passed courses held their
   floors through every round, as the rule requires.
3. **What is open slips.** Map 8 reached 78.3% in round 3 and read
   54.7% when its turn came again in round 6; map 6 went 16.0% to
   2.0%. Nothing guards an open map, so each round on one map spends
   part of the next round on another winning it back. The net still
   climbs (map 6 ended round 7 at 29.7%), more slowly than it could.
4. **The gauntlet is not guarded, and it swings.** G4 went 95, 72,
   34, 92; G6 70, 0, 81, 6.5, 79. G8 (leave a pillbox's ring) fell from
   93% to 32.5% and has not come back: the net has learned to stand
   in rings, probably because maps 6 and 8 reward staying to fight.
   G9 (a depot across water) is 0% for every net; no map teaches
   water.
5. **Map 5 is stuck at its last few percent.** 93.7% to 95.2% is a
   gain of two errors' width, but not more, against a 99% floor.
6. **The cost grows:** rounds went from 460 to 909 seconds as passed
   courses joined each generation; about four rounds an hour now.

<!-- form:s39 -->

!html(treadcore-brain-7/form/s39.html)

<!-- /form:s39 -->

<!-- form:g61 -->

!html(treadcore-brain-7/form/g61.html)

<!-- /form:g61 -->

### C. What is adjusted, and what is not

The rule of the run is fixed when it starts (the rule before the
run). A read never changes a loop's rule on its own; it proposes, and
Paul decides. What a read may do, and what it may not:

<!-- form:g62 -->

!html(treadcore-brain-7/form/g62.html)

<!-- /form:g62 -->

| A read may | A read may not |
| --- | --- |
| keep a machine awake (`caffeinate -i -w <pid>`, done for the school) | change the keep rule mid-run |
| stop a loop that is broken (three failed censuses; a crash) and say so | change a default (a candidate goes to families, then Paul) |
| add logging that changes no decision | pool two machines' jobs into one census |
| write down an amendment for Paul, with its cause | move a floor after seeing a result |

**Two amendments proposed for the school, waiting on Paul:**

1. **A high-water mark for each open map.** Keep a net only if,
   besides the present rule, no open map falls more than two combined
   errors below its best reading so far. Cause: finding 3.
2. **The gauntlet as a guard.** No test falls more than two combined
   errors below its round 0 share (G1, G2, G3, G5 at their best;
   G7 and G8 from their round 0 share). Cause: finding 4. G9 stays a
   test, not a guard, until a map teaches water.

<!-- form:s40 -->

!html(treadcore-brain-7/form/s40.html)

<!-- /form:s40 -->

Both cost one read of every open course a round (already made, only
not logged) and the gauntlet before the keep instead of after (about
40 seconds). If Paul says yes: the amendment goes into `NOTES.txt`
first, the school is stopped after its round with `build/school/STOP`,
built, and resumed from `best.bin`; the record notes the round at
which the rule changed.

<!-- form:g63 -->

!html(treadcore-brain-7/form/g63.html)

<!-- /form:g63 -->

<!-- form:b15 -->

!html(treadcore-brain-7/form/b15.html)

<!-- /form:b15 -->

**Not adjusted:** map 5's floor stays 99% (finding 5): lowering it
after seeing 95% is the mistake the rule exists to prevent. A map
that teaches water (G9) is a new map, for a later step.

<!-- form:g64 -->

!html(treadcore-brain-7/form/g64.html)

<!-- /form:g64 -->

### D. Found on this read: the run's first candidate

`build/converge/20261026-181011/`, generation 36,
`again-dodge_horizon--w_in_range+`:

| Weight | Default | Trial |
| --- | --- | --- |
| dodge_horizon | 2 | 1.08 |
| w_in_range | 0.7 | 1.4 |

| Reading | Seeds | Result |
| --- | --- | --- |
| the trial | 55 | +1.92 +/- 0.71 |
| held out from 4800000 | 400 | +1.20 +/- 0.30 |
| held out from 4900000 | 400 | +1.34 +/- 0.27 |

Both held-out reads past two errors: the first candidate in 39
generations and about 540 censuses. Taking one weight out at a time
(generation 36's "best-less" reads, 55 seeds each) left both halves
inside the noise (w_in_range alone -0.02 +/- 0.61; dodge_horizon
alone +0.42 +/- 0.77), so the gain may need both. dodge_horizon goes
back toward 1 from the 2 the run found on 26 October (LR 96, 97): with
w_in_range doubled the tank stays in range longer, and a shorter
horizon keeps it there until later before it dodges. That is a
reading, not yet a finding. Next, by the rule: `make families` on the
trial, then Paul. It is not a default.

<!-- form:s41 -->

!html(treadcore-brain-7/form/s41.html)

<!-- /form:s41 -->

<!-- form:g65 -->

!html(treadcore-brain-7/form/g65.html)

<!-- /form:g65 -->

### E. A fleet of census machines

**Yes.** Each Copal machine is a worker; saskatchewan is the
coordinator. The rule that a census is one machine's holds: a fleet
plays more whole censuses at once, never one census over many
machines.

<!-- form:g66 -->

!html(treadcore-brain-7/form/g66.html)

<!-- /form:g66 -->

**How it is orchestrated: a queue of files over ssh, pulled by the
workers.** Nothing to install beyond Copal, sshd and a key.

<!-- form:g67 -->

!html(treadcore-brain-7/form/g67.html)

<!-- /form:g67 -->

```
saskatchewan (coordinator)                      worker k (Copal, x86)
build/fleet/<run>/
  queue/      gen40-sample-3/  <- run writes    loop:
  claimed/k/  gen40-sample-3/  <- ssh mv        claim:  ssh coord mv queue/T claimed/k/T
  done/k/     gen40-sample-3/  <- rsync back    play:   census-bin on T's weights, its seeds
  hosts/k     heartbeat, binary hash, threads   return: rsync result to done/k/T
  census-bin  the frozen binary, by hash        beat:   touch hosts/k every minute
                                                stop:   hosts/k.STOP
```

1. **The coordinator** is the run (`make converge`). Instead of
   playing a generation's trials itself, it writes each one (weights,
   seeds, the binary's hash) as a folder in `queue/`, waits for them
   in `done/`, and reads them into the ledger with the worker's name
   as `HOST`. Saskatchewan runs a worker too, so with one machine
   nothing changes. A generation's size grows with the fleet (one
   trial for each 24 threads free), so more machines read more
   weights each hour, not the same twelve sooner.
2. **A worker** pulls: `mv` within one filesystem is atomic, so of
   two workers claiming the same trial exactly one wins. A fast
   machine takes more; a slow one takes fewer; a machine joins by
   starting its worker and leaves by `hosts/k.STOP` after the trial
   in hand. On Copal (Alpine) the worker is an OpenRC service, so it
   restarts with the machine.
3. **A dead worker:** a claim whose heartbeat is older than ten
   minutes goes back to `queue/`, and its partial result is
   discarded. A census is a whole, so nothing is lost but its time.
4. **Held-out reads** go through the same queue as single censuses;
   each is one machine's complete paired reading (CENSUS.md 5a). The
   two reads of one trial may fall on two machines, and that is a
   stronger test, not a weaker one.
5. **Joining: the identity check.** A new machine first plays a
   reference census (fixed seeds, the defaults) on the coordinator's
   frozen binary, and its result must match saskatchewan's to the
   character apart from timing lines, as the frozen binary's check
   already does (journal 0073). The binary is built once on
   saskatchewan and copied by hash; workers never build. The build
   uses no `target-cpu=native` (`.cargo/config.toml`), so one x86
   binary runs the same on every x86 CPU; Copal's musl is linked
   dynamically, so every worker must run the same Copal release
   (the check catches a mismatch).
6. **What it adds to the code:** `scripts/fleet-worker.sh` (about 60
   lines: claim, play, return, beat), the run's generation step
   reading `done/` instead of its own jobs, `make fleet-join
   HOST=<addr>` (copy the binary, run the identity check, start the
   service), and `make fleet` (each worker's state, trials an hour
   and heartbeats).

<!-- form:s42 -->

!html(treadcore-brain-7/form/s42.html)

<!-- /form:s42 -->

<!-- form:g68 -->

!html(treadcore-brain-7/form/g68.html)

<!-- /form:g68 -->

<!-- form:b16 -->

!html(treadcore-brain-7/form/b16.html)

<!-- /form:b16 -->

**What it gains.** Saskatchewan plays a 55-seed census in about 100
seconds and a 400-seed read in about 9 minutes, about 28 minutes a
generation of twelve. Workers share nothing during a census, so a
fleet of n machines of its size plays n times the censuses; the fit
and the ledger take seconds. The limit is the coordinator's disk and
the network: a census folder is a few hundred kilobytes.

<!-- form:g69 -->

!html(treadcore-brain-7/form/g69.html)

<!-- /form:g69 -->

**The learned tank on a fleet**, in three stages, each only when the
one before has plateaued:

1. **Islands** (LR 103): each worker runs `make school` on its own
   seed stream. Each night the coordinator collects every island's
   `best.bin`, reads them all on its own seeds (held out, the
   gauntlet, the match reading), and sends the best to every island
   as its next start. Needs a seed offset for the school and a sync
   script.
2. **Specialists:** islands on different open maps at once (one on
   8, one on 6, one on 5), each guarded on the passed maps; the best
   all-round net carried at night. Trains several maps in parallel
   rather than in turn, and finding 3 above is the reason to try it.
3. **One evolution over the fleet** (Salimans et al., 2017): every
   worker holds the same net and draws its share of a generation's
   perturbations from a shared seed; only the scores (a few bytes
   each) cross the network, and each worker applies the same update.
   A generation takes about 1.5 seconds on the Mac, and a LAN round
   trip about a millisecond, so this works over one long-lived
   connection, not over ssh a generation; every machine waits for the
   slowest. It needs bit-identical updates, so one architecture only.

<!-- form:g70 -->

!html(treadcore-brain-7/form/g70.html)

<!-- /form:g70 -->

<!-- form:b17 -->

!html(treadcore-brain-7/form/b17.html)

<!-- /form:b17 -->

**Not taken:** Slurm, Nomad or Kubernetes: a scheduler for many users
and many kinds of job, which knows nothing of the census's rules,
for a fleet of a few machines that a folder of files serves; Ray: a
Python runtime beside a Rust project.

<!-- form:g71 -->

!html(treadcore-brain-7/form/g71.html)

<!-- /form:g71 -->

**What Paul does for each machine:** install Copal; give it a fixed
address on the LAN; enable sshd; add saskatchewan's key. Then `make
fleet-join HOST=<address>` from saskatchewan does the rest. The
fleet's code is built when the first such machine is on the network,
and the identity check is its first test.

<!-- form:g72 -->

!html(treadcore-brain-7/form/g72.html)

<!-- /form:g72 -->

## 105. A second census machine: columbia, and the identity check, 27 October

<!-- form:map9 -->

!html(treadcore-brain-7/form/map9.html)

<!-- /form:map9 -->

Paul: "We got another online at 192.168.8.224. Can we get it running
a census along with the other already running? Gather. What's its
IP?" Then, after its rename: "Yes, go ahead with the identity check."

<!-- form:s43 -->

!html(treadcore-brain-7/form/s43.html)

<!-- /form:s43 -->

### A. The machine

| | saskatchewan (the census machine) | columbia (new) |
| --- | --- | --- |
| Address | 192.168.8.235 | 192.168.8.224 |
| Hardware | Intel Core i7-13700F, 24 threads | MINIX NEO Z300-0dB, Intel Core i3-N300, 8 threads, 32 GB, 467 GB NVMe |
| System | Copal, Alpine 3.24.3 | Copal, Alpine 3.24.3, kernel 6.18.59-lts |

It arrived named `saskatchewan` too (a Copal card written before that
day's hostname fix) and was renamed `columbia` (Copal's
`docs/renaming-a-machine-lab-report.md`). treadcore was cloned at
221b2ff and built (`cargo build --release -p treadcore-brain`, 36 s).

<!-- form:s44 -->

!html(treadcore-brain-7/form/s44.html)

<!-- /form:s44 -->

<!-- form:g73 -->

!html(treadcore-brain-7/form/g73.html)

<!-- /form:g73 -->

### B. The identity check (LR 104, E.5)

Rule 1 of CENSUS.md section 5 is that a census is one machine's: two
machines may play one seed differently. Before columbia plays censuses
whose rows sit beside saskatchewan's, it plays one of saskatchewan's
jobs and must match it to the character apart from timing.

<!-- form:g74 -->

!html(treadcore-brain-7/form/g74.html)

<!-- /form:g74 -->

<!-- form:b18 -->

!html(treadcore-brain-7/form/b18.html)

<!-- /form:b18 -->

**Method.**
- The reference: census `build/census/20261027-150756` of the run of 26
  October, job `g-2470000.log`: 3 seeds from 2470000, every map (`MAP=all`,
  11), 900 s, respawns 3, the run's trial weights (`w_called=0.475898`,
  `w_in_range=1.4`, `pillbox_worth=1.4`, `w_pos_expand=0.8`) against the
  defaults, played by the run's frozen binary.
- The binary: that same `census-bin`, copied (sha256 `cfd62aeb...71fd`
  on both machines), not one built on columbia.
- The maps: a worktree of 7d0af54, the run's commit, on columbia, and
  `census_maps all` from its `scripts/common.sh`.
- The command: `census.sh`'s own job line (`CENSUS_MAP`, `CENSUS_RESPAWNS=3`,
  `CENSUS_SEED0=2470000`, `CENSUS_SEEDS=3`, `CENSUS_SECS=900`,
  `CENSUS_LEDGER=0`, the two weights files, `--ignored brain_census
  --nocapture`).
- The comparison: both logs with the two timing figures masked (`N us a
  seat-tick` in each meter line, and `finished in`), then `cmp`.

<!-- form:g75 -->

!html(treadcore-brain-7/form/g75.html)

<!-- /form:g75 -->

**Result.** **Identical**: 77 lines each, every score, kill, death,
revive, posture count and meter count the same. Unmasked, 22 lines differ,
11 a side, and they are exactly the timing ones: the ten meter lines and
`finished in` (41.17 s on columbia, 51.66 s on saskatchewan, busy with its
run).

<!-- form:s45 -->

!html(treadcore-brain-7/form/s45.html)

<!-- /form:s45 -->

<!-- form:g76 -->

!html(treadcore-brain-7/form/g76.html)

<!-- /form:g76 -->

### C. What it means

The same binary on the same Alpine and musl gives the same matches on two
different Intel CPUs, so a census played on columbia is a reading
saskatchewan would have made. The fleet's first condition (LR 104, E.5)
is met. What columbia plays next is LR 106: the candidates' families, or
the fleet worker (LR 104, E).

<!-- form:s46 -->

!html(treadcore-brain-7/form/s46.html)

<!-- /form:s46 -->

<!-- form:data -->

## Test Data and Simulations

Every reading here was made on seeds the training never saw. The grounds of phases 1 and 3 were read on 999 held-out grounds from seed 9,000,000, a third each kind; the training maps on 300 or 1,000 held-out seeds; the census on the census machine, 110 seeds from 500,000 on every map, a net team in the trial seat against the defaults; the match reading as seat 9 of 40 dealt matches from 8,000,000, the first 3 minutes; the gauntlet on 200 seeds from 9,500,000. Timing was taken on the Mac's M1, one thread. The identity check compared one census job's 77-line log, played on two machines by the same binary, with its timing masked.

| Net or run | Read on | Reading |
|---|---|---|
| Phase 1, new senses, 500 generations | 999 held-out grounds | 100% enemy, depot and pillbox |
| Phase 3, drive and shoot, 400 generations | 333 grounds of each kind | 333 of 333 on each |
| A team of nets/phase3.bin | census, 110 seeds | −23.52 ± 0.38 |
| A random net of the same shape | census, 110 seeds | −20.35 ± 0.25 |
| A team of nets/map4.bin | census, 110 seeds | −24.29 ± 0.45 |
| A team of nets/map7.bin | census, 110 seeds | −20.33 ± 0.27 |
| nets/map7.bin in seat 9 | 40 matches, 3 minutes | first down 129 ± 9 s; 0.82 deaths |
| columbia against saskatchewan | one census job | identical, 77 lines each |

!html(treadcore-brain-7/form/data.html)

The first chart is a replay of the measured numbers in the census tables of Sections 97, 99 and 100, drawn as each team's deficit to the defaults. The second is a simulation: the error of a share passed, e = √(p × (1 − p) ÷ N), p the share and N the seeds, computed from 0 to 100% for N = 300 and N = 1,000. The report's errors follow it: 133 of 300 gives 44.3% ± 2.9, 281 of 300 gives 93.7% ± 1.4, phase 1's 95.2% of 333 gives 1.2, and map 5's 92.1% of 1,000 gives 0.9. It shows why map 5 is far from its floor: 95.2% ± 0.7 is more than five errors under 99%.

<!-- /form:data -->

