# Every Test, and What It Says About the Nets: the Compilers, the Card, the Census and the Training

*Paul Richeson · Lab Report — IEEE Format · 4 December 2026*

Paul Richeson, treadcore.org; Claude Code (Claude Opus 5.5) as the pair, on the Mac. Copyright (c) 2026 Paul Richeson. MIT licensed, as orrery and treadcore.

Companions: `tools/report/tests_diagrams.py` draws this report's diagrams, two of them animated. The tests are `tools/bench.py` (the bench's kinds: census, attend, rescore, compare), `tools/cuda/memfill.cu`, `tools/report/late_senses.py`, and `tools/alpine-cuda.sh`'s test step. Every log and table quoted here is kept in `docs/alpine-cuda/logs/` (its README is the index) or in the queue's `results/`. The two reports this one draws together are *Where the Tank Looks* [4] (the census, E1 to E3, N1, M5 and ATTEND) and *Alpine CUDA Mode* [5] (the card's own tests).

## Abstract

Paul, 4 December 2026, watching copal-tm on saskatchewan's text screen while the card's test built crucible: "clcc is running a lot. is it a compiler. and now ptxas is running tell me what these programs do. why so long. its part of alpine cuda. right. describe the tests. and the improvements to the nets. create diagrams each test. writeup with neural nets described and animations."

**The compilers.** cicc and ptxas are NVIDIA's.
- **cicc** turns crucible's device code into PTX, a portable assembly for NVIDIA cards.
- **ptxas** turns PTX into the card's own machine code, fitting each kernel into the registers it is allowed.

On saskatchewan they took 136.8 s and 32.2 s of a 173-second build, 79% and 19% of it. crucible is one 4,064-line file whose play kernel inlines a whole world, and cicc is a single thread for those two minutes. They run inside Alpine CUDA mode's sandbox, but they are the same programs and the same build as on the Ubuntu cards; only the folder they live in differs.

**The net and its training.**
- **The net:** 71 senses in nine groups, two layers of 48 tanh units, and six outputs (turn, speed, fire, a gate, two memory cells): 6,102 weights.
- **The gate** lets the net correct the rules' own answer, or leaves the rules to drive.
- **The memory** comes back as the next step's senses.
- **Training is evolution on the GPU islands:** 2,048 members of 256 duels each, the top quarter kept, and Gaussian mutation.

**Twelve tests in three groups.**

1. **The card.**
   - A CUDA program added a million pairs on the card with none wrong.
   - A job filled 15.18 GiB, 96% of the card, and checked 1.93 trillion words in a minute with none wrong.
   - The census run on the 4060 Ti matched the 1070 Ti's: the anchor identical on all 24 files.
2. **The census tools.**
   - The census build plays as training does with no switch set.
   - E1: the anchor leans on its body, its memory and its rays.
   - E2: 84 of 100 errors in a sense cost it, calibration the most.
   - E3: turning or shuffling its rays costs it.
   - N1: NEAR's senses are not why the challenger fails C7 and T3.
   - Memory noise, asked again by hand: a little noise on the memory helps T2 alone.
3. **The training.**
   - M5: today's selection picks parents no better than chance, while common dice would let it see real differences.
   - A4–A6: ATTEND-plus, built from M0083, plays as M0083 at 1.36 times the cost.
   - Two compare benches: route-sight is dropped, and the `attend` branch costs nothing while it is off.

**The improvements to the nets**, since 3 December:
- the route 44% cheaper;
- READY;
- NEAR's seven senses;
- the lock and the pin;
- the census tools;
- ATTEND-plus built.

**What the tests ask for next:**
- noise in training (E5);
- common dice for selection (M6);
- a curriculum for C7 and T3 (N2);
- the ATTEND trial (T1).

The page animates the net's forward pass and a census switch. The film follows the report by the film directive.

!html(tests/d-001.html)

*Diagram 1. The twelve tests in three groups: the card, the census tools, the training. Each section of Section IV takes one.*

## I. What Was Asked

**In plain words.** Paul saw two programs at the top of the task manager while the card's test ran, and asked what they were and why they took so long. Then he asked for the whole set of tests written down: what each does and shows, a picture for each, the nets described, and what has been made better.

The report goes outward in:
- the build (Section II);
- the net and how it learns (Section III);
- the tests one by one, each with its reason, its method, its result and a diagram (Section IV);
- what the nets have gained and what the tests ask for next (Section V);
- the animations (Section VI);
- what is still not known (Section VII).

## II. cicc and ptxas: What Was Running, and Why So Long

**In plain words.** A CUDA program is two programs in one file: the part that runs on the computer's processor, and the part that runs on the graphics card. NVIDIA's compiler driver, nvcc [1], splits the two and hands each to its own compilers. The card's part goes through two of them: cicc, which turns C++ into PTX, a portable assembly [2], and ptxas, which turns PTX into this card's own instructions. Those two did almost all of the work.

The build was timed stage by stage on saskatchewan with `nvcc --time` (`docs/alpine-cuda/logs/nvtime-1.txt`). The command was the islands' own: `make -s HYBRID=1 WORLD=1 FOREST=1 NAV=1 R_NEAR=1 H=48`, with crucible's flags `-O3 -use_fast_math -std=c++17`, for sm_89 only.

| Stage | What it does | Seconds |
|---|---|---|
| gcc (preprocessing, twice) | expands the `#define`s and `#if`s: the islands' build is chosen here | 0.6 |
| cudafe++ | splits the file into the host's code and the card's | 1.2 |
| **cicc** | the card's C++ into PTX, through NVIDIA's LLVM-based optimiser (NVVM [3]), at -O3 | **136.8** |
| **ptxas** | PTX into sm_89's machine code (SASS): registers allocated, instructions scheduled | **32.2** |
| fatbinary, nvlink | packs the card's code into the program | 0.1 |
| gcc (compiling, linking) | the host's code, and the program | 2.9 |
| **the whole build** | | **173** |

*Table I. The islands' build of crucible on saskatchewan, by stage (nvcc's own timing).*

!html(tests/d-002.html)

*Diagram 2. nvcc's stages, with their times. cudafe++ splits the file, cicc compiles the card's code to PTX, ptxas to the card's own code, and g++ the host's. cicc and ptxas take 98% of the time.*

1. **Why cicc takes two minutes.**
   - crucible is one file of 4,064 lines with eight kernels, and its play kernel is a whole world in one function. Each thread plays a duel: both tanks' senses, the route through the maze, the rules' own answer, two nets, the gate, the shells and the pillboxes. All of it is inlined (`__forceinline__` and `inline` appear 31 times), so the optimiser sees one enormous function.
   - At `-O3` it unrolls the loops over the rays, the weights and the walls, and tries to keep every value in a register.
   - cicc does this on one thread, which is why copal-tm showed it as the one busy process for two minutes.
2. **Why ptxas takes half a minute.**
   - The play kernel must fit 128 registers a thread: crucible asks for two blocks of 256 threads on every SM (`MINB=2`), and the card has 65,536 registers an SM.
   - ptxas searches for an allocation that fits and spills the rest to local memory. Its report in the build log shows the play kernel at 128 registers, and others at 255 with a few KB of stack.
3. **It is not Alpine's doing.**
   - cicc and ptxas run inside `/opt/cuda-root` through `cuda-run`, as every CUDA program in this mode does. They are CUDA 12.9's own programs, the same ones `cuda-node.sh` installs on the Ubuntu cards.
   - Encapsulation adds 2.6 ms to starting a program and nothing to its work (*Alpine CUDA Mode*, Table I).
   - The same census job, two builds and its gauntlets, took 321 s on saskatchewan's i7-13700F and 629 s on boburner. The build is the CPU's work, so a faster CPU shortens it and a faster card does not.
4. **When it happens.** In every bench, which starts from a clean folder; in each test; and wherever `make` finds the program older than its source.

## III. The Net, Described

**In plain words.** The tank's brain is a small neural net. Every tenth of a second it reads 71 numbers about the world (what its twelve feelers touch, its own speed, armour and gun, the enemy's bearing, the route ahead, and two numbers it remembered from the step before). It passes them through two layers of 48 units, and answers with six: how to turn, how fast to go, whether to fire, whether to take the wheel from the rules at all, and two numbers to remember. Most units end up fully on or fully off, so in practice the net behaves like a large set of switches.

| Group | Inputs | What they are |
|---|---|---|
| rays | 0–23 | twelve feelers round the hull, each the distance to an obstacle and to the enemy |
| body | 24–31 | its own speed, armour and gun (24–26); the enemy's armour and bearing, the compass (27–29); an enemy shell's nearness (30); a constant (31) |
| rules | 32–34 | what the scripted rules would do now: turn, speed, fire |
| pillbox rays | 35–46 | twelve rays to the pillboxes |
| slot | 47–54 | the nearest pillbox, and the gun's state |
| route | 55–58 | the waypoint's bearing (two), the route's length, whether the goal is walled off |
| arcs | 59–61 | how far it could drive turning left, straight, right, for 1.5 s |
| memory | 62–63 | the net's own two memory outputs from the step before |
| NEAR | 64–70 | five whiskers, the route's bend, the waypoint's distance (zero in nets from before NEAR) |

*Table II. The 71 senses in nine groups (`crucible.cu`; the attention report's Table V gives each one).*

!html(tests/d-003.html)

*Diagram 3 (animated). The net, one step: 71 senses in nine groups light in turn, then the two layers of 48, then the six outputs. The gate (output 4) decides whether the net's turn, speed and fire are added to the rules' or left out, and the two memory outputs come back as the next step's inputs 62 and 63. Hold still with reduced motion.*

1. **The shape.** 71 inputs, 48 tanh units, 48 tanh units, 6 outputs. That is 71×48 + 48 + 48×48 + 48 + 48×6 + 6 = 6,102 weights, which fit with a second net in the 48 KB of a Pascal card's shared memory.
2. **The gate.** The rules (crucible's scripted tank, the one the yardstick plays) answer every step. If the net's fourth output is above zero, its turn, speed and fire are added to the rules' and clamped to ±1. Otherwise the rules drive alone. A fresh net with a shut gate already plays the rules: learning starts from competent play.
3. **The memory.** The net's last two outputs are written to the tank and read back next step as inputs 62 and 63: two numbers of state.
4. **Switches, not dials.** Recomputed on a recorded trial, 97.5% of M0083's hidden units sit past |0.99|. The net reads levels and flips switches. That is why a sense 50% off moves units across their switching points, and costs (E2 below).

!html(tests/d-004.html)

*Diagram 4. How a net is trained on one GPU island, and how a champion is chosen.*

**How it learns.** Not by gradients: by evolution [8].
- Each GPU island keeps a population of 2,048 nets.
- In a generation, each plays 256 duels: its own dice, one opponent for all of them, drawn from the ladder, the hall of fame or a scripted tank.
- Its fitness is the mean of those duels.
- The top quarter, 512, become parents. Sixteen are kept unchanged, and the rest of the next generation are copies of parents with Gaussian noise of σ 0.03 on their weights. There is no crossover.
- A generation takes about a minute on a card: 62.4 s on boburner's GTX 1070 Ti.
- **The election.** orrery's planner reads each island's milestones and elects one to the world ladder only if it holds every gauntlet floor and steps forward on the yardstick. M0083 has held the ladder since 30 November, and 282 candidates were refused after it.

**The net on trial: ATTEND-plus.** The improvement being tried is attention [6]. The senses become 23 tokens plus 8 remembered moments, and four heads each learn which tokens to read for the step. It is built so that its generation 0 is M0083 itself: M0083's matrix expanded, the heads' columns at zero. It is 8,298 weights (*Where the Tank Looks*, Sections X to XV).

## IV. The Tests

Each test below says why it was run, how it works, what it found, and what it means for the nets. The numbers are the benches' own tables, and the logs are named under each.

### A. The card

#### 1. A CUDA program on the card

**Why.** The first proof that the whole chain works: Alpine's NVIDIA module, the card's firmware, the sandbox's libcuda, the compiler, and the device files.

**How.** `alpine-cuda.sh test` writes `hello.cu` and builds it in the sandbox for the card's own compute capability (sm_89):
1. it fills two arrays of 1,048,576 numbers on the host (a[i] = i, b[i] = 2i);
2. it adds them on the card, in 4,096 blocks of 256 threads;
3. it checks every sum on the host.

!html(tests/d-005.html)

*Diagram 5. The first test: a million pairs added on the card and checked on the host.*

**Result.** "NVIDIA GeForce RTX 4060 Ti, sm_89, 34 SMs, 15.6 GiB; driver CUDA 13.2, runtime 12.9" and "0 of 1048576 sums wrong", three times after the boot into CUDA mode: the pair's first test (`test-1.txt`), Paul's (the machine's own log), and the pair's second (`test-2.txt`).

#### 2. The whole card's memory

**Why.** Paul: "can we have a large job to fill its full memory. maybe even 16GB?" A card with a bad patch of memory passes a small test and fails a large one.

**How.** `tools/cuda/memfill.cu`:
1. It asks the card what is free (15.43 GiB of 15.57) and keeps 256 MiB back for the driver.
2. It takes the rest in 1 GiB pieces.
3. Pass after pass for a minute, it writes every 32-bit word with a pattern made from its address and the pass's number.
4. It reads every word back and counts the ones that differ.

The pattern changes each pass, so a word that kept an old value is caught.

!html(tests/d-006.html)

*Diagram 6. memfill: the card's memory as the job held it, the three stages of a pass, and the minute's numbers.*

**Result** (`memfill-1.txt`, `memfill-1-smi.csv`):
- 15,694 of 16,380 MiB in use for the whole minute, 96%. The rest is the driver's and the firmware's.
- 473 passes; 1.93 trillion words checked; none wrong.
- 245 GB/s written and 269 read, against the card's rated 288.
- 117 W and 66 °C at the end.

#### 3. Two cards, one answer

**Why.** A card can only do treadcore's tests if its answers are treadcore's answers. The 4060 Ti is a newer architecture (Ada, sm_89) under a different system (Alpine, in a sandbox) than the islands' Pascal cards (sm_61, Ubuntu).

**How.** The bench census-anchor-1, which boburner ran at 13:27, was run on saskatchewan by hand (Paul: "Tests by hand"). It used the same `crucible.cu`, the same 24 gauntlet files, the same anchor (sha256 c13855600bba), the same seed and its own commands, through `cuda-run`. Its two tables were compared with boburner's row by row.

!html(tests/d-007.html)

*Diagram 7. The same census on two cards, compared row by row.*

**Result** (`sk2-census-anchor-1.txt` and its tables):
- **The training build:** the anchor plays all 24 files identically, the same passes and the same median reactions.
- **The census build:** 324 of 336 rows are identical, and 12 differ by one or two runs of 256. The paired losses agree to a tenth of their standard error: the body 0.3374 against 0.3372, the memory 0.1831 against 0.1833.
- **Why a run or two differs** is not measured. The likely reason: crucible is built with `-use_fast_math`, so its sines, cosines and divisions use each architecture's fast approximations, which need not round alike. A net with a sense taken away sits nearer its decisions, and now and then takes the other branch.

**For the nets:** saskatchewan's card can run treadcore's tests, and its results stand beside the islands'.

### B. The census tools

#### 4. The census build's acceptance

**Why.** The census switches live in a separate build of crucible (`R_CENSUS=1`). A switch's result means something only if that build, with no switch set, plays exactly as the training build.

**How.** Every census bench builds both and plays the anchor through the gauntlet with each, before any switch.

!html(tests/d-008.html)

*Diagram 8. The census build's acceptance: with no switch set, it must play as the training build on every file.*

**Result.** 24 of 24 files with the same passes in every bench: census-anchor-1 and -2, census-challenger-1, e2-1 to e2-5, and again on saskatchewan.

#### 5. E1: a group of senses taken away

**Why.** The weights cannot say what M0083 uses. Their sizes are mutation's random walk (*Where the Tank Looks*, Section VII). Only taking a sense away, and watching what the tank loses, says it.

**How.**
1. The anchor plays each gauntlet file 256 times.
2. A copy plays the same 256 runs on the same dice, with one group of senses set to zero.
3. Each run is paired: the anchor won and the copy lost, the reverse, or both alike.
4. The loss is the mean difference, ± its standard error.

!html(tests/d-009.html)

*Diagram 9 (animated). E1: the anchor's loss with each group taken away, the bars pulsing in turn. At right, a group of senses dims while the run is replayed on the same dice.*

**Result** (census-anchor-1, boburner).
- **What the anchor leans on:**
  - its body 0.337 (its own speed, armour and gun alone 0.216);
  - its memory 0.183;
  - its rays 0.153;
  - the arcs 0.102, the rules' answer 0.100, the route 0.098, the compass 0.093, the slot 0.088.
- **What it barely uses:** the pillbox rays, 0.026.
- **The control:** the NEAR senses it never had. They cost exactly 0, as they must: they came in by widening, with zero weights.

T3 lost 255 of 256 runs under seven different groups. The anchor holds T3 only with almost everything.

#### 6. E2: a group made wrong

**Why.** A sense in the game is never measured exactly as the islands measured it in training. A treadcore build, a new map scale or a changed rule each move it. E2 asks how wrong each sense may be before the anchor fails.

**How.** Ten groups, each given ten errors within Paul's moderate ranges (D4):
- noise of sd 0.05, 0.1 and 0.3;
- scale 0.5 and 1.5;
- offset ±0.2;
- a delay of 1, 3 and 10 steps.

That is 100 variants in five benches, each paired against the anchor as in E1.

!html(tests/d-010.html)

*Diagram 10. E2: the four kinds of wrong drawn on one sense (a sketch), and what they cost the anchor (the benches' numbers).*

**Result** (e2-1 to e2-5).
- **84 of the 100 errors cost the anchor, and 15 are within the noise.** The 15 are mostly noise of sd 0.05.
- **Calibration costs the most:** the slot 1.5 times too big, 0.173; the body 1.5 times, 0.162; the rays at half, 0.147.
- **The rules' three tolerate nothing.** Their smallest noise costs 0.031.
- **The losses land on T3 or C7** in 78 of the 84.
- **Two zeros that are not tolerance:**
  - the arcs late, which sit at 1.0 wherever the gauntlet's outcomes are decided;
  - the shell's nearness scaled or late, which is 0 whenever no shell is near.

  Both were checked by replaying recorded trials (`tools/report/late_senses.py`).

**For the nets.** A net trained on exact senses is brittle to their calibration. Any change to how a sense is measured is a change to the net. The cure is in training: E5, with errors like these drawn afresh in every run [9].

#### 7. E3: the rays moved

**Why.** A net that has learned the world, and not the layout of its inputs, should play as well with its feelers turned or its left and right swapped. Attention reads tokens by what they are, not by which slot they arrive in, and the plan predicted before the test that the MLP would fail.

**How.** The twelve rays (with their pillbox rays) are turned 30° or 90°, or shuffled into a random order. Or every left-right sense is mirrored, with the net's turn mirrored back.

!html(tests/d-011.html)

*Diagram 11. E3: the twelve rays and what turning, shuffling and mirroring them cost the anchor.*

**Result** (census-anchor-2): turned 30° costs 0.064, turned 90° 0.104, shuffled 0.075, mirrored 0.044. Every mirrored loss is on B1: everywhere else, M0083 has learned left as right.

**For the nets.** Each of the MLP's ray slots has its own 48 weights, so a ray read in another slot is read as something else. ATTEND's tokens carry their bearing with them, and T2 will say whether that helps.

#### 8. N1: the challenger

**Why.** The NEAR home's nets beat M0083 head to head by 27 to 33 standard errors, and fail two of its gauntlet floors, C7 and T3. The NEAR home added seven senses, so the first suspect was the senses themselves.

**How.** E1 on the challenger, calber's segment 4348, with the same groups taken away, NEAR's own seven among them.

!html(tests/d-012.html)

*Diagram 12. N1: the anchor and the challenger on C7 and T3, and what taking NEAR's whiskers away does.*

**Result** (census-challenger-1). The challenger holds C7 in 0.37 of its runs against the anchor's 0.93, and T3 in 0.79 against 1.00. Taking its whiskers away loses it 29 *more* C7 runs, so NEAR's senses are not what costs it.

**For the nets.** N2 should win C7 and T3 back by task weights or a curriculum, not by taking senses away.

### C. The training

#### 9. M5: how reliably selection picks

**Why.** Selection keeps the top quarter by fitness, and a fitness is 256 duels on the member's own dice against one opponent. If those dice decide more than the net does, selection is picking by luck.

**How.** One generation of boburner's own population was scored twice, on seeds 11 and 12 (treadcore's `rescore` branch, `--fitness-out`). The two rankings were compared by rank correlation, and by how many of the 512 parents both picked. The same was then done with common random numbers (`--crn`): every member plays duel k on the same arena against the same opponent [7].

!html(tests/d-013.html)

*Diagram 13. M5, sketched with 14 members: two scorings of one population, ranked. Today the lines cross at random; with common dice they mostly agree. The numbers under the sketch are the 2,048's.*

**Result** (rescore-1):
- **Today:** a rank correlation of −0.050, and 117 parents picked by both, against 128 by chance.
- **With common dice:** 0.454, and 198 picked by both.

**For the nets.** In a converged population of near copies, the dice decide the ranking, and the weights drift by mutation alone. That agrees with 282 elections refused in a row. Common random numbers make the real differences visible. M6 tries them on one island for a week (Paul's word, D8).

#### 10. ATTEND on the card (A4 to A6)

**Why.** Before a trial can compare attention with the MLP, the new build must start from where the islands are, compute what the reference computes, and be affordable.

**How.** The bench's attend kind builds crucible twice from one source, with and without `ATTEND=1`:
- **A5, the start:** M0083 expanded into ATTEND-plus plays the gauntlet.
- **A4, the parity:** the card's forward pass is compared with `tools/report/attend.py` on 60 recorded steps.
- **A6, the cost:** two generations of each are timed from boburner's own state.

!html(tests/d-014.html)

*Diagram 14. ATTEND on the card: M0083 expanded into ATTEND-plus plays as itself, matches the reference, and costs 1.36 times a generation.*

**Result** (attend-1 and attend-2, the second with the heads' temperatures clamped to Paul's 1 to 16):
- **A5:** 24 of 24 files exactly as M0083 played them.
- **A4:** within 1.92e-6 of the reference.
- **A6:** 85.2 s a generation against 62.4, 1.36 times as long. The play kernel keeps its 128 registers and spills a little more.

**For the nets.** The trial can start from what the islands already know. In two weeks it will make about three quarters of the generations NEAR makes, which is why T2 compares the two at equal generations.

#### 11. The compare benches

**Why.** A change made only for speed must answer exactly as before. Then the clock decides.

**How.** The compare kind builds two sources, plays the anchor through the gauntlet with each, and times two generations of each.

!html(tests/d-015.html)

*Diagram 15. The two compare benches: route-sight answers the same but slower, and is dropped; the attend branch, off, costs nothing.*

**Result.**
- **route-1, the route-sight branch.** Its route search is best-first, and asks 60% fewer hull tests on the Mac. It gave the same answers on 24 of 24 files, and a generation slowed from 62.5 to 71.3 s, 14% more. It is dropped. Why a search with fewer tests is slower on a card is not measured.
- **attend-off-1, the `attend` branch built without ATTEND.** The same answers, and 62.4 s against 62.4. It is safe to merge with ATTEND off by default.

#### 12. The memory's noise, again, by hand

**Why.** In E2, noise of sd 0.05 on the memory cells *gained* the anchor runs (−0.0028 ± 0.0007). One bench is not enough to read it as a finding.

**How.** On saskatchewan's card, by hand:
- a new seed, 20261205;
- four times the runs, 1,024 a file;
- three noise levels, sd 0.02, 0.05 and 0.1.

!html(tests/d-016.html)

*Diagram 16. The memory's noise at three levels: sd 0.05 helps T2, and sd 0.1 breaks T3.*

**Result** (`memnoise-1.txt`):

| Noise | Loss | Where |
|---|---|---|
| sd 0.02 | +0.0001 ± 0.0003 | T2 +8, C7 −6, M0 −4 |
| sd 0.05 | −0.0009 ± 0.0003 | T2 +14, M0 +4, M3 +2; F3 −1 |
| sd 0.1 | +0.0265 ± 0.0011 | T2 +14; T3 −645, C7 −12, M0 −10 |

**For the nets.** The memory sometimes holds T2 in a state it would do better to leave, and a little shaking frees it. T3 sets the limit. This is an argument for E5, which would let selection find the amount T2 likes and T3 survives. It is not a change to make by hand.

## V. The Improvements to the Nets

**In plain words.** Since 3 December the nets have become cheaper to train, have gained a few habits and senses, and have been locked down so they can be measured. The tests now say clearly what to try next, and why.

!html(tests/d-017.html)

*Diagram 17. The improvements: what was done since 3 December, and what each test asks for next.*

**Done since 3 December:**
1. **The route's cost:** a GPU generation 44% cheaper (treadcore PR #5), every gauntlet file and the pac-maze's traces byte for byte as before.
2. **READY:** a tank going for a pillbox goes home to mend and rearm first, out of a fight (PR #4).
3. **NEAR's seven senses:** five whiskers, the route's bend and the waypoint's distance, trained in their own home.
4. **The lock and the pin:** M0083 the anchor and calber 4348 the challenger, in the vault as TCNET2; brain-3 pins `crucible.cu` for the islands; SENSES-71 written into the brain's spec (PR #6).
5. **The census tools:** switches in a census build (PR #7), the bench on one island between segments, and a second card that answers the same.
6. **ATTEND-plus:** written as a reference in orrery (`attend.py`), ported to the card, proved, and merged (PR #8). Its trial began on boburner at 19:54 on 4 December (segment 2337, after Paul dropped the five NEAR segments ahead of it).

**Next, and the test that asks for it:**

| Change | The test that asks for it | What it would show |
|---|---|---|
| E5: E2's errors drawn afresh in every training run | E2 (84 of 100 errors cost); the memory's noise (helps T2) | a net that tolerates calibration error; the noise T2 likes and T3 survives |
| M6: common random numbers for selection (by hand on saskatchewan, from 20:00, 4 December) | M5 (−0.05 today, 0.45 with common dice) | parents chosen for their nets, not their dice; the gauntlet with and without |
| N2: C7 and T3 by task weights or a curriculum | N1 (not NEAR's senses); E1 (T3 needs almost everything) | a NEAR candidate that holds every floor, and an election again |
| T1: the ATTEND trial (running since 19:54, 4 December) | A4 to A6 (it plays as M0083, at 1.36 times); E3 (the MLP fails a turn) | at equal generations, the gauntlet, the yardstick and E3 for attention against the MLP |

*Table III. What to change next, and the evidence for each.*

**Ruled out by the tests:**
- best-first routing (route-1);
- taking NEAR's senses away (N1);
- the sandbox as a cost (two cards, one answer, and *Alpine CUDA Mode*'s Table I).

## VI. The Animations

Two of the diagrams move:
- **Diagram 3:** the net's forward pass. The nine groups of senses light in turn, then the two hidden layers, then the six outputs, and the connections run left to right.
- **Diagram 9:** the census. A group of senses dims while the run is replayed, and the bars of the groups' losses pulse in turn.

The motion is CSS inside each figure (`tests_diagrams.py`'s `MOTION`). It needs no script, and a reader who has asked the system for reduced motion sees the diagrams still. The film follows this report by the film directive: its storyboard beside the report, stills checked before it is drawn, and its state said plainly in the next edition.

## VII. What Is Not Known

- How fast the 4060 Ti trains: a timed generation from an island's state (the plan's SK2b).
- Whether ATTEND trains better, faster or at all: T1 began at 19:54 on 4 December, and T2 reads it at equal generations.
- Whether common random numbers make better parents, not only steadier rankings: M6.
- What wins C7 and T3 back in the NEAR home: N2.
- Whether noise in training cures E2's brittleness without costing T3: E5, after the gate.

## Changes in this edition

- **First edition (4 December, 20:00).**

## References

[1] NVIDIA, "CUDA compiler driver NVCC," CUDA Toolkit documentation, release 12.9. https://docs.nvidia.com/cuda/cuda-compiler-driver-nvcc/

[2] NVIDIA, "Parallel thread execution ISA," CUDA Toolkit documentation. https://docs.nvidia.com/cuda/parallel-thread-execution/

[3] NVIDIA, "NVVM IR specification," CUDA Toolkit documentation. https://docs.nvidia.com/cuda/nvvm-ir-spec/

[4] orrery, *Where the Tank Looks: Attention, a Locked Generation, and a World for Every Tank*, lab report, 4 December 2026, fourth edition.

[5] orrery, *Alpine CUDA Mode: an RTX 4060 Ti under Copal's Alpine*, lab report, 4 December 2026, fourth edition.

[6] A. Vaswani, N. Shazeer, N. Parmar, J. Uszkoreit, L. Jones, A. N. Gomez, Ł. Kaiser, and I. Polosukhin, "Attention is all you need," in *Proc. NeurIPS*, 2017, arXiv:1706.03762.

[7] A. M. Law, *Simulation Modeling and Analysis*, 5th ed. New York, NY, USA: McGraw-Hill, 2015, ch. 11 (common random numbers).

[8] F. P. Such, V. Madhavan, E. Conti, J. Lehman, K. O. Stanley, and J. Clune, "Deep neuroevolution: Genetic algorithms are a competitive alternative for training deep neural networks for reinforcement learning," arXiv:1712.06567, 2017.

[9] J. Tobin, R. Fong, A. Ray, J. Schneider, W. Zaremba, and P. Abbeel, "Domain randomization for transferring deep neural networks from simulation to the real world," in *Proc. IROS*, 2017, arXiv:1703.06907.
