# The Brain, Part 8 of 12: A Clone Taught on the GPU, a Trainer Made Fast, Twenty Times the Data, and the Fleet's Training Handed to Orrery

*Paul Richeson · Lab Report — IEEE Format · 28 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Part 8 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 106 to 113, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

<!-- form:g1 -->

!html(treadcore-brain-8/form/g1.html)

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

!html(treadcore-brain-8/form/seal.html)

**TL;DR.** On 28 October the scripted brain was cloned into a net on calber's GPU: the clone agreed with its teacher two times in three but played 2.85 a seat worse than map7, and twenty times the data only drew it level (+0.57 ± 0.37), because the senses set the ceiling. The trainer was made 7.8 times faster than the CPU, and the fleet's training moved into one orrery queue that played 37,905 games in four hours.

**Question.** Can a net that copies the scripted brain, trained on the fleet's recordings and calber's GPU, play as well as the official net, and what holds it back?

**Summary.** Recorded five times a second in 60 matches, 2,490,248 samples of the scripted brain's choices taught bc1 on calber's GTX 1080 Ti in 91 s. It agreed with its teacher on the drive 65.5% of the time, against 36.5% for always stopping, and the Rust brain reproduced its figures exactly; but in the census it read −23.18 ± 0.49 a seat against map7's −20.33 ± 0.27, 2.85 worse, so rule part 2 failed. At first the GPU was slower than the CPU, 6.4 ms a step against 5.6, the card about half a percent busy; with the recording kept on the card, one loss for every head and the loss read once an epoch, a settled epoch fell from 4.3 s to 0.643 s at batch 32,768, 7.8 times faster than the CPU, the drive agreement kept at 65.1%. The fleet recorded 1,200 more matches in 14 minutes (49,807,225 samples, 29.2 GB), and bc2, on twenty times the data, moved the drive by 1.1 points to 66.6% and played 3.42 ± 0.41 a seat better than bc1, level with map7 (+0.57 ± 0.37). The clones survive, one death in 40 matches, but go nowhere: the senses, not the data, set the ceiling. The day then built a loop and one queue for the fleet. In 4 hours 10 minutes the queue played 37,905 games, 10.4 billion seat-ticks and 1.46 billion thinks; castle_inside 8 passed both held-out reads twice and became a candidate; all 42 candidates held every family's floor; and the orchestration, sync and Shutdown Now moved from make and hand commands into orrery.

!html(treadcore-brain-8/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later sections of the book and orrery's reports settled much of what this part left open. The rest of the move from make into orrery came the same day: every make target a run of the fleet (Section 114), everything a button (Section 115), and promotion with a Makefile without training (Section 116, all 28 October, part 9). castle_inside 8 became a default within hours: auto mode's first promotion, grove/w0034, took castle_inside from 4 to 8, with w_near, w_in_range, kite_in, dodge_horizon and longshot_every close to gen64/best's, and pushed it as dc3df01 (Section 119, 28 October, part 9); by 30 October it was 6.53, and *Too Many Shots* set it to 2. Neither of full-1's net rounds promoted, and the clone's lane went dormant on 30 October (*The Whole Line*, 1 November 2026). The book does not take up PPO from the clone again, and DAgger was not tried; the cards went to evolution, with crucible as a second project for the GPU (Section 121, 28 October, part 9). Cloning went on, on the CPU: the squad head cloned, rare labels weighted, and bc3 to bc5 (Sections 132 to 135, 3 November, part 10), where "Scholar stays bc2 until Paul says otherwise"; orrery's clone road re-learned the rules on calber's card four times, each clone below the Scholar within its error (*Outgrowing Yourself*, 6 November 2026). A route waypoint became a sense for crucible's maze nets (*Round the Corner*, 6 November 2026) and for the game's Gladiator, as nav_senses (Section 152, 6 November, part 12), not for the clone. nets/map7.bin stayed the official net (Section 125, part 9). By 29 October all eight Linux machines had a working power-off command (*Two Copal Machines Join the Fleet*), and the fleet was shut down on 31 October at 14:04 (*A Dead Clock Battery and an Expired Certificate*, 1 November 2026). grove, begun at 09:35 that morning, is still the live queue: its record runs from 28 October to 7 December (*How to Use Orrery*, 7 December 2026).

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** Our game has a tank brain made of rules, and we wanted a learning brain to copy it. We watched the rule brain play many games, wrote down what it saw and what it did, and a fast graphics card practiced copying it. The copy did the same thing two times out of three. But in real games it hid, stayed alive and hardly went anywhere, because it could not see the plan the rule brain makes for the whole map. Twenty times more practice helped only a little. At first the card was slow, like a big truck carrying one apple at a time; packed full, it worked nearly eight times faster than the computer's own chip. Then we made one to-do list that every computer in the house works through in turn, with buttons to gather the results and switch them all off. (Figs. P1 and P2.)

!html(treadcore-brain-8/form/pass1.html)

**For everyone.** treadcore's scripted brain is a tank brain written by hand; the learned net is a small neural network that reads 143 senses and scores the choices of its heads: drive, gun, lead, mortar and drone. Behavior cloning records the scripted brain in real matches, five times a second, and trains the net on calber's GTX 1080 Ti to pick what it picked. bc1 matched its teacher's drive 65.5% of the time, but in the census, whole matches scored against the defaults, it played worse than map7, the official net. The fleet then recorded twenty times the data; bc2 reached 66.6% and drew level with map7. Both clones survive and go nowhere: the drive copies a route planned over the whole map, which the senses do not show. The trainer was rewritten so the card never waits. Last, the fleet's training moved into orrery: one queue, a lane per machine, a keeper, a planner, sync and Shutdown Now. (Figs. P3 and P4.)

!html(treadcore-brain-8/form/pass2.html)

**For the engineer.** A head's agreement is a = k ÷ n, k the held-out samples where the net picks the scripted brain's label, n those where the head had a choice; its error is e = √(a × (1 − a) ÷ n), 0.0009 for the drive's 0.655 over 253,411. Training lowers L = (Σ −log p) ÷ B, over a batch of B samples and the trained heads, p the softmax's chance for the label. A sample costs M = 143 × 64 + 64 × 64 + 64 × 47 = 16,256 multiply-adds forward, about 6 × M operations with the backward pass: 0.40 GFLOP a step at B = 4,096, 62 GFLOP a second in 6.4 ms, half a percent of the card's 11 TFLOP a second. Throughput is S = N ÷ T, N samples in a settled epoch of T seconds: bc2's 47,057,911 in 18.12 s give 2.6 million a second. (Figs. P5 and P6.)

!html(treadcore-brain-8/form/pass3.html)

<!-- /form:passes -->

## 106. Behavior cloning on the GPU: the rule, before the run, 28 October

<!-- form:map1 -->

!html(treadcore-brain-8/form/map1.html)

<!-- /form:map1 -->

Paul: "Start the Burn training on calber." Then, after the probe: "Start
the behavior cloning on calber."

<!-- form:s1 -->

!html(treadcore-brain-8/form/s1.html)

<!-- /form:s1 -->

Backlog 70, upgrade 7 (AI-BRAINZ-PLAN.md section 8): behavior cloning,
then PPO, on a GPU, with Burn. The GPU is calber's GTX 1080 Ti (orrery's
`docs/cuda-node-lab-report.md`); Burn 0.22.1 and CubeCL 0.11.3 run on it
(orrery's `docs/pascal-versions-lab-report.md`: a 143-64-64-8 net trained
on the card).

<!-- form:s2 -->

!html(treadcore-brain-8/form/s2.html)

<!-- /form:s2 -->

### A. What is cloned

The scripted brain, seen through the learned tank's own senses. In real
matches (16 seats, the census's mix of personalities, respawns 3), five
times a second, for every living seat: the 143 senses that seat's
NetBrain would see (`senses::sense`), and what its scripted brain did in
that fifth of a second, translated into the net's head choices:

| Head | Label |
| --- | --- |
| Drive | the sector of the tank's next route waypoint (or goal) from its heading, 1 to 8; 9 (stop) if it is not moving and has no goal |
| Gun | the sector of a `FireDirect` in the window, else hold |
| Lead | of the gun target's position, its lead point and halfway, the one nearest where it aimed |
| Mortar | the sector of a `FireIndirect`, else hold |
| Drone | the kind launched: interceptor, recon, strike, longshot, else hold |
| Squad, Signal | not trained (their loss weight 0) |

<!-- form:s3 -->

!html(treadcore-brain-8/form/s3.html)

<!-- /form:s3 -->

The drive is labeled from the tank's state, not its commands: a scripted
tank follows a route set seconds before and need not say `Move` again.

<!-- form:g2 -->

!html(treadcore-brain-8/form/g2.html)

<!-- /form:g2 -->

### B. The net and the training

The learned tank's shape, unchanged (143 -> 64 -> 64 -> 47 scores), so
NetBrain runs the result and every existing reading judges it. Each
trained head a softmax over its choices with cross-entropy; Adam; trained
on calber's GPU with Burn (`tools/bc`, its own Cargo project so the census
machines never build Burn); written in `Net::save`'s form as `nets/bc1.bin`.
Recorded on seeds from 9,000,000; the last tenth of the seeds held out.

<!-- form:s4 -->

!html(treadcore-brain-8/form/s4.html)

<!-- /form:s4 -->

### C. The rule, written before the run

1. **It imitates:** on the held-out seeds, the drive head chooses the
   scripted brain's sector more often than a net that always says the
   commonest label does, and the gun head's fire-or-hold agrees on more
   than that baseline too. (Without this, nothing was learned.)
2. **It plays, and plays better than the last net:** a team of `bc1` in the
   census on the same machine as a team of `nets/map7.bin`, 110 seeds each,
   paired as usual: `bc1` above `map7` outside two standard errors. (The
   census read `map7` at -20.33 +/- 0.27 on saskatchewan, level with a
   random net; censuses on different machines are not compared, so both are
   read on one.)
3. Reported, without a pass mark: the gauntlet, and the match reading (first
   down, deaths, damage dealt) against the scripted ranger.

<!-- form:s5 -->

!html(treadcore-brain-8/form/s5.html)

<!-- /form:s5 -->

If 1 holds and 2 fails, cloning alone does not carry into matches, and
that is the finding; PPO from the clone is the next step either way.

<!-- form:g3 -->

!html(treadcore-brain-8/form/g3.html)

<!-- /form:g3 -->

### D. The run, and rule part 1

**Recorded** on calber (8 threads): seeds 9,000,000 to 9,000,059, 600 s
each: 2,490,248 samples in 97 s (1.46 GB, `TCBC2`); the tank moving in
63.2% of samples, a direct shot 0.26%, mortar 3.56%, a launch 5.12%. The
masks were added after a first recording showed a direct shot *possible* in
only 0.17% of samples: trained without them, the gun would learn to hold.

<!-- form:g4 -->

!html(treadcore-brain-8/form/g4.html)

<!-- /form:g4 -->

**Trained** on the GTX 1080 Ti (`tools/bc`, Burn 0.22.1, CUDA): 12 epochs,
batch 4,096, Adam 1e-3, 91 s; training loss 1.441 to 0.986; seeds 9,000,054
to 059 held out (253,411 samples). Written as `nets/bc1.bin` (65,752 bytes,
the shape of every net before it).

<!-- form:g5 -->

!html(treadcore-brain-8/form/g5.html)

<!-- /form:g5 -->

<!-- form:b1 -->

!html(treadcore-brain-8/form/b1.html)

<!-- /form:b1 -->

**Rule part 1: passed.** Agreement with the scripted brain on the held-out
matches, each head where it had a choice, against always the commonest
label:

| Head | bc1 | Always the commonest | Samples |
| --- | --- | --- | --- |
| drive | **65.5% +/- 0.1** | 36.5% (stop) | 253,411 |
| gun | **64.2% +/- 1.7** | 37.9% (hold) | 783 |
| mortar | **89.3% +/- 0.2** | 87.7% | 25,813 |
| drone | **96.7% +/- 0.0** | 94.0% | 132,613 |
| lead | 99.8% | 99.8% | 253,411: the scripted brain all but always aims where the target is |

<!-- form:s6 -->

!html(treadcore-brain-8/form/s6.html)

<!-- /form:s6 -->

**Parity check 1: passed** (`LEARNING-DESIGN.md` VII). `AGREE=` runs the
written net through Rust's own `Net::forward` on the same held-out samples:
65.5, 64.2, 99.8, 89.3, 96.7, the trainer's figures exactly, on the same
counts. The GPU-trained coefficients play in the Rust brain as they were
trained.

<!-- form:g6 -->

!html(treadcore-brain-8/form/g6.html)

<!-- /form:g6 -->

**Rule part 2** (the census, bc1 against map7, one machine): F below.

### E. Is the GPU faster? Time, measured

Paul asked for a time-based answer. `tools/bc` times each part of a run
(`3567f7f`): reading the recording, the first step (where the kernels are
compiled), building batches on the CPU, and the device's steps. The same
recording, batch 4,096, Adam 1e-3, on calber (i7-9700F, 8 threads; GTX 1080
Ti), 28 October 2026:

| | CUDA (1080 Ti) | flex (Burn's CPU backend) |
| --- | --- | --- |
| Reading the 1.46 GB recording | 1.3 s | 1.3 s |
| First step (kernels compiled, then tuned) | 3.1 s; 23.2 s on a second, colder run | 0.0 s |
| First epoch, steps | 8.1 s; 17.9 s on the colder run | 3.1 s |
| A settled epoch: batches built on the CPU + steps | 0.8 s + 3.5 s | 0.8 s + 3.1 s |
| A settled step | **6.4 ms** | **5.6 ms** |
| CPU used | 107% (one core feeding the card) | 179% (under two of eight cores) |
| 12 epochs, end to end | 64 s (`time-cuda.log`) | about 47 s (2 epochs measured: 8 s) |
| Training loss, epochs 1 and 2 | 1.4090, 1.1045 | 1.4058, 1.1020 |

<!-- form:s7 -->

!html(treadcore-brain-8/form/s7.html)

<!-- /form:s7 -->

**The GPU is not faster for this net. The CPU is, by an eighth a step,
and by much more once the GPU's warm-up is counted.** The warm-up varied
from 3 s to 23 s between two runs of the same program, and the first
epoch's steps from 8 s to 18 s: CubeCL compiles each kernel for the card
and then tunes it, and how much of that a run repeats depends on what an
earlier run left cached. A run of a minute pays it in full.

<!-- form:g7 -->

!html(treadcore-brain-8/form/g7.html)

<!-- /form:g7 -->

**Why.** The net is small: 143 x 64 + 64 x 64 + 64 x 42 = 15,936
multiply-adds a sample forward, about 96,000 floating-point operations
with the backward pass, so 0.39 GFLOP a step at 4,096. In 6.4 ms that is 61
GFLOP/s: about **half a percent** of the card's 11 TFLOP/s. *[Correction, 8 December 2026: The net's last layer has 47 scores (B: 143 -> 64 -> 64 -> 47; net.rs's seven heads are 10 + 9 + 3 + 9 + 5 + 7 + 4), so it is 64 × 47 = 3,008, not 64 × 42: 9,152 + 4,096 + 3,008 = 16,256 multiply-adds a sample, about 97,500 operations with the backward pass, 0.40 GFLOP a step at 4,096 and 62 GFLOP/s in 6.4 ms. Still about half a percent of the card.]* The card is
waiting, not computing. An estimate of where its time goes, from the
trainer's code (not measured kernel by kernel):

<!-- form:g8 -->

!html(treadcore-brain-8/form/g8.html)

<!-- /form:g8 -->

<!-- form:b2 -->

!html(treadcore-brain-8/form/b2.html)

<!-- /form:b2 -->

- **About two hundred small kernels a step,** each launched separately:
  the three layers forward and back, a masked log-softmax for each of five
  heads, and Adam's update of six tensors. A launch costs tens of
  microseconds whatever it computes.
- **Fifteen uploads a step:** the senses, then a one-hot label and a mask
  for each of seven heads, each built on the CPU (0.8 s an epoch, one
  thread).
- **A wait every step:** the loss is read back to the CPU after each step
  (`into_scalar`), so the CPU cannot queue the next step while the card
  works on this one.

<!-- form:g9 -->

!html(treadcore-brain-8/form/g9.html)

<!-- /form:g9 -->

**What would make it efficient,** in the order to try them, cheapest
first:

| | Change | What it removes | Expected |
| --- | --- | --- | --- |
| 1 | Batch 16,384 to 65,536 (the learning rate re-tuned) | four to sixteen times fewer steps; a step costs nearly the same, being launch-bound | the largest single gain on the GPU; the CPU gains little |
| 2 | Read the loss once an epoch (summed on the card) | 546 waits an epoch | the CPU queues ahead |
| 3 | Put the recording on the card once (1.3 GB of senses and the labels as integers, on an 11 GB card), and gather batches there | building batches (0.8 s an epoch) and the uploads | the epoch becomes the card's own time |
| 4 | One masked log-softmax over all heads (padded to 7 x 10), and Burn's kernel fusion | most of the launches | fewer, larger kernels |
| 5 | flex on all eight cores | flex used under two | the CPU's own number, before the GPU is judged against it |
| 6 | **Not** half precision | Pascal (GP102) runs f16 arithmetic at 1/64 the rate of f32 | f16 for storage only, if memory ever binds |

<!-- form:g10 -->

!html(treadcore-brain-8/form/g10.html)

<!-- /form:g10 -->

**When the GPU pays.** When a step has enough arithmetic to hide the
launches: larger batches; a larger net (PPO's value head, or senses of the
map as an image); many nets trained at once (an ES population evaluated as
one batched forward). For BC on this 16,000-multiply net, the CPU is the
right tool today, and the time that matters is recording and playing
matches, which are CPU work on every machine (`LEARNING-DESIGN.md` VIII).

<!-- form:g11 -->

!html(treadcore-brain-8/form/g11.html)

<!-- /form:g11 -->

<!-- form:b3 -->

!html(treadcore-brain-8/form/b3.html)

<!-- /form:b3 -->

**Toward parity check 3** (the same trainer on the CPU and the GPU): the
two runs' losses after epochs 1 and 2 are within 0.3% of each other (the
first batches differ, being drawn by each device's own random numbers),
and flex's net after 2 epochs agrees with the scripted brain on drive 64.1%
(CUDA's after 12: 65.3%). Indicative, and not the check: that needs the
same seed and epochs on both, and a stated tolerance (LR 107).

<!-- form:g12 -->

!html(treadcore-brain-8/form/g12.html)

<!-- /form:g12 -->

**The rule for the next timing, written before it:** with changes 1 to 3
(batch 32,768, the loss read once an epoch, the recording on the card), a
settled CUDA epoch takes **under 1.0 s**, and less than flex's at the same
settings on all eight cores; and the held-out drive agreement stays within
one point of 65.5%. If the CUDA epoch stays above flex's, BC stays on the
CPU and the GPU waits for PPO.

<!-- form:g13 -->

!html(treadcore-brain-8/form/g13.html)

<!-- /form:g13 -->

### F. Rule part 2: the census

On columbia (LR 105), at `742037d`, one frozen binary for both (`census-bin`
sha256 `b58bf40a...`), the settings of C: 110 seeds from 500,000, every
map, 900 s, respawns 3. *[Correction, 8 December 2026: This part's LR numbers are the book's sections: LR 106 to 113 are in this part; LR 105 is in part 7 (sections 97 to 105, 26 to 27 October), and LR 92 in part 6 (90 to 96, 26 October). LEARNING-DESIGN.md, LAB-REPORT-FLEET.md and AI-BRAINZ-PLAN.md are treadcore's other documents; docs/cuda-node-lab-report.md, docs/pascal-versions-lab-report.md and docs/fleet-train.md are orrery's.]* The two censuses ran one after the other, 27
October 18:24 and 18:34 (`build/census/20261027-182432` and `-183427`,
logs in `build/bc/`):

| Trial team | Against the defaults, 110 seeds |
| --- | --- |
| `nets/bc1.bin` | **-23.18 +/- 0.49** |
| `nets/map7.bin` | **-20.33 +/- 0.27** |
| bc1 less map7, paired by seed | **-2.85 +/- 0.44** (6.5 errors below; bc1 ahead on 29 seeds of 110) |

<!-- form:s8 -->

!html(treadcore-brain-8/form/s8.html)

<!-- /form:s8 -->

**Rule part 2: failed.** bc1 plays worse than map7, outside two errors,
not above it. map7 read exactly what it read on saskatchewan (-20.33 +/-
0.27), a second confirmation that columbia plays the census machine's
matches.

<!-- form:g14 -->

!html(treadcore-brain-8/form/g14.html)

<!-- /form:g14 -->

By map (10 seeds each), bc1 is below map7 on nine maps and above it on
two, the fortress isles: fortressisles2 -15.27 against -19.58,
fortressislesx -14.61 against -17.28. Its worst are island (-29.51 against
-21.84), generated (-29.40 against -21.62) and industry (-27.75 against
-20.83).

<!-- form:g15 -->

!html(treadcore-brain-8/form/g15.html)

<!-- /form:g15 -->

<!-- form:b4 -->

!html(treadcore-brain-8/form/b4.html)

<!-- /form:b4 -->

**What it means.** Cloning taught the net the scripted brain's choices
two times in three where the drive had a choice (D), and that is not
enough to play: a tank that does the right thing two thirds of the time
and something else the rest drives a different route from both the
teacher and a net trained for itself. This is the case C named: "if 1
holds and 2 fails, cloning alone does not carry into matches". The finding
is that the agreement a held-out sample measures, one decision at a time,
does not carry into a match, where errors compound over a route; it is
the usual weakness of behavior cloning (the learner meets states the
teacher never led it into).

<!-- form:g16 -->

!html(treadcore-brain-8/form/g16.html)

<!-- /form:g16 -->

**What follows** (LR 107, to be chosen):

1. **PPO from the clone,** as C planned either way: the clone as the
   starting point, the census's score as the reward.
2. **Fix the clone's inputs first:** 65% on the drive is a ceiling the
   senses may set; a sector label from a route the net cannot see (the
   route is planned over the whole map) may not be learnable from 143
   senses. A check: agreement on samples where the route's first leg is
   in sight, against samples where it is not.
3. **Record where the clone goes** (DAgger: the net drives, the scripted
   brain labels), so it learns from the states its own errors lead to.

<!-- form:g17 -->

!html(treadcore-brain-8/form/g17.html)

<!-- /form:g17 -->

Reported without a pass mark (C.3), still to run: the gauntlet and the
match reading of bc1.

<!-- form:g18 -->

!html(treadcore-brain-8/form/g18.html)

<!-- /form:g18 -->

## 107. Making the trainer efficient: LR 106 E's list, 28 October

<!-- form:map2 -->

!html(treadcore-brain-8/form/map2.html)

<!-- /form:map2 -->

Paul pasted LR 106 E's list back as the work to do: much bigger batches;
the loss read once an epoch; the recording loaded onto the card once; the
per-head losses combined; the CPU version on all eight cores.

<!-- form:s9 -->

!html(treadcore-brain-8/form/s9.html)

<!-- /form:s9 -->

### A. What changed in `tools/bc`

1. **The recording on the device, once.** The senses [N, 143], and each
   sample's one-hot targets and additive masks laid out for every head,
   padded to [N, 7 x 10], go to the device at the start (2.49 million
   samples, 2.8 GB). A batch is gathered there by index (`select`); a
   step uploads nothing; the epoch's shuffled order is uploaded once.
2. **One loss for every head.** The net's 47 scores are gathered into a
   padded [B, 7, 10] (each head's choices in a row of ten, unused slots
   masked), and one masked log-softmax and one product with the targets
   replace seven of each. The same loss as before: the sum over heads of
   each head's cross-entropy, divided by the batch.
3. **The loss read once an epoch.** Each step's loss is added on the device
   (detached); the one read is at the end of the epoch, so the CPU never
   waits for a step.
4. **Batch size** is the argument it was; 32,768 is tried with the
   learning rate re-tuned.
5. **The CPU on all its cores.** Not a setting: Burn's flex backend
   (0.22.1) splits a matrix product over every core only above 192^3
   operations (`PARALLEL_THRESHOLD` in its `matmul.rs`) and runs the
   element-wise work on one thread. At batch 4,096 its three products are
   above the threshold already; bigger batches give it more parallel work
   than anything else. Measured, not set.

<!-- form:s10 -->

!html(treadcore-brain-8/form/s10.html)

<!-- /form:s10 -->

Timing is now each epoch's wall time, the first apart (it compiles and
tunes on CUDA), the epoch ending at its one read of the loss.

<!-- form:g19 -->

!html(treadcore-brain-8/form/g19.html)

<!-- /form:g19 -->

### B. The rule, written before the runs

From LR 106 E, unchanged: **with changes 1 to 3 at batch 32,768, a settled
CUDA epoch takes under 1.0 s, and less than flex's at the same settings;
and the held-out drive agreement stays within one point of 65.5%.** If the
CUDA epoch stays above flex's, BC stays on the CPU and the GPU waits for
PPO.

<!-- form:s11 -->

!html(treadcore-brain-8/form/s11.html)

<!-- /form:s11 -->

And a check that the rewrite changed the speed and not the learning: at
LR 106's settings (batch 4,096, Adam 1e-3, 12 epochs) the new trainer's
held-out drive agreement is within 0.5 points of LR 106 D's (two runs of
the old trainer, differing only in their random start, gave 65.5% and
65.3%), and the other heads within two of their standard errors.

<!-- form:g20 -->

!html(treadcore-brain-8/form/g20.html)

<!-- /form:g20 -->

### C. Results

On calber (i7-9700F, 8 threads; GTX 1080 Ti), the recording of LR 106 D,
12 epochs, 28 October. Settled epoch: the mean of epochs 2 to 12, with its
standard deviation. Logs in calber's `~/bc/` (`eq-*.log`, `b32-*.log`).

| Trainer | Device | Batch | LR | Settled epoch | A step | First epoch | Drive | Gun | Mortar | Drone |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| LR 106 | CUDA | 4,096 | 1e-3 | 4.3 s (0.8 + 3.5) | 6.4 ms | 9.1 s | 65.3% | 63.6% | 89.0% | 96.7% |
| LR 106 | flex | 4,096 | 1e-3 | 3.9 s (0.8 + 3.1) | 5.6 ms | 3.9 s | 64.1% (2 epochs) | | | |
| **LR 107** | CUDA | 4,096 | 1e-3 | **0.815 +/- 0.019 s** | 1.49 ms | 14.9 s | **65.5%** | **64.2%** | 89.1% | 96.6% |
| LR 107 | flex | 4,096 | 1e-3 | 4.507 +/- 0.013 s | 8.24 ms | 4.5 s | 65.4% | 63.3% | 88.8% | 96.7% |
| LR 107 | CUDA | 32,768 | 1e-3 | 0.643 +/- 0.012 s | 9.31 ms | 18.4 s | 64.1% | 59.6% | 88.4% | 95.4% |
| LR 107 | CUDA | 32,768 | 3e-3 | 0.642 +/- 0.006 s | 9.31 ms | 7.4 s | 64.6% | 63.7% | 88.8% | 95.9% |
| **LR 107** | CUDA | 32,768 | 1e-2 | **0.643 +/- 0.010 s** | 9.32 ms | 7.7 s | **65.1%** | 63.3% | 88.8% | 96.6% |
| LR 107 | flex | 32,768 | 1e-2 | 5.035 +/- 0.025 s | 72.98 ms | 5.0 s | 64.9% | 63.3% | 88.6% | 96.5% |

<!-- form:s12 -->

!html(treadcore-brain-8/form/s12.html)

<!-- /form:s12 -->

Errors: drive +/- 0.1, gun +/- 1.7 to 1.8, mortar +/- 0.2, drone +/- 0.0
to 0.1 (held-out sampling). flex used 190% of a CPU at 4,096 and 225% at
32,768 (`/usr/bin/time`), 4.7 GB of memory; the recording on the card took
2.82 GB of its 11.

<!-- form:g21 -->

!html(treadcore-brain-8/form/g21.html)

<!-- /form:g21 -->

**The equivalence check: passed.** At LR 106's settings the new trainer
gives drive 65.5% and gun 64.2%, LR 106 D's figures to the decimal, and
mortar and drone within one error. The rewrite changed the speed, not the
learning.

<!-- form:g22 -->

!html(treadcore-brain-8/form/g22.html)

<!-- /form:g22 -->

<!-- form:b5 -->

!html(treadcore-brain-8/form/b5.html)

<!-- /form:b5 -->

**The rule: passed.** At batch 32,768 a settled CUDA epoch is 0.643 s
(under 1.0 s), 7.8 times faster than flex's 5.035 s at the same settings,
and the drive agreement is 65.1%, within one point of 65.5% (at Adam
1e-2, the best of three rates tried; 3e-3 gave 64.6%, 1e-3 64.1%, all
three timed alike).

<!-- form:g23 -->

!html(treadcore-brain-8/form/g23.html)

<!-- /form:g23 -->

### D. Discussion

**The GPU is now the faster place to train, by five to eight times.** A
settled CUDA epoch went from 4.3 s to 0.815 s at the same batch (5.3
times), and to 0.643 s at 32,768. The three changes that did it are the
ones LR 106 E blamed: nothing built on the CPU, nothing uploaded a step,
no wait a step. Most of the gain came at batch 4,096; going to 32,768
cut the epoch by only a further fifth: the card is no longer waiting on
the CPU, and at 9.3 ms a step for 3.1 GFLOP it does about 340 GFLOP/s,
three percent of its peak. Gathering 32,768 rows of 2.8 GB by index
each step is the likely bound now; not measured.

<!-- form:s13 -->

!html(treadcore-brain-8/form/s13.html)

<!-- /form:s13 -->

**The first epoch still costs 7 to 18 s on CUDA** (CubeCL compiling and
tuning), so a CUDA run of 12 epochs takes 15 to 25 s against flex's
63 s: the GPU wins any run of more than about two epochs. *[Correction, 8 December 2026: That holds for the quickest first epoch, 7.4 s at 32,768: by its second epoch CUDA has spent 7.4 + 0.643 = 8.0 s against flex's 5.0 + 5.035 = 10.0 s. After the slowest, 18.4 s, CUDA needs five: four epochs take 18.4 + 3 × 0.643 = 20.3 s against flex's 5.0 + 3 × 5.035 = 20.1 s, and five take 21.0 s against 25.1 s.]*

<!-- form:g24 -->

!html(treadcore-brain-8/form/g24.html)

<!-- /form:g24 -->

<!-- form:b6 -->

!html(treadcore-brain-8/form/b6.html)

<!-- /form:b6 -->

**The CPU is no faster for the same changes,** slightly slower (4.5 s an
epoch against 3.9): flex gathers by index on one thread, and it never
used more than 2.25 of the eight cores. Item 5 of the list has no
switch in Burn 0.22.1; using the CPU's cores would mean several
trainers at once (one a core), or a backend that threads element-wise
work.

<!-- form:g25 -->

!html(treadcore-brain-8/form/g25.html)

<!-- /form:g25 -->

**What is left, if training grows:** the first epoch's compile (a kernel
cache kept between runs); the gather (a shuffled copy of the recording
on the card each epoch, then contiguous slices); and more epochs at
32,768, now cheap: its loss after 12 epochs (1.011) is above batch
4,096's (0.986), having taken eight times fewer steps.

<!-- form:g26 -->

!html(treadcore-brain-8/form/g26.html)

<!-- /form:g26 -->

The defaults stay batch 4,096 and Adam 1e-3, the settings `bc1.bin` was
made with; 32,768 at 1e-2 is the fast setting, named in the usage line.

<!-- form:g27 -->

!html(treadcore-brain-8/form/g27.html)

<!-- /form:g27 -->

## 108. The fleet records, the card trains: twenty times the data, 28 October

<!-- form:map3 -->

!html(treadcore-brain-8/form/map3.html)

<!-- /form:map3 -->

Paul: "Deploy everywhere, even on spare CPUs. Run on CUDA. Consolidate
results. Plan collection and orchestration of batches. Increase batch
size to fill up CUDA capabilities."

<!-- form:s14 -->

!html(treadcore-brain-8/form/s14.html)

<!-- /form:s14 -->

Read as: the fleet's spare CPUs record the scripted brain (the part that
is CPU work, LR 106 A), the recordings are gathered on calber, and its
1080 Ti trains on all of them with batches as large as it can use. It also
answers one of the three questions LR 106 F left: is 65% on the drive a
ceiling set by the senses, or by the amount of data?

<!-- form:s15 -->

!html(treadcore-brain-8/form/s15.html)

<!-- /form:s15 -->

### A. The fleet, 28 October

| Machine | Threads | Load at the start | Spare | Its part |
| --- | --- | --- | --- | --- |
| saskatchewan | 24 | 23.8 (`make converge`) | none | left to the run |
| columbia | 8 | 0.0 | 8 | records |
| calber | 8, and the GTX 1080 Ti | 0.1 | 8 | records, then trains; the shards are gathered here |
| the Mac (M1) | 8 | about 2 | 5 | records, at `nice 19`; coordinates |
| nasser | not read | | | not reachable: it refuses this key (Paul to add it) |

<!-- form:s16 -->

!html(treadcore-brain-8/form/s16.html)

<!-- /form:s16 -->

### B. The rule, written before the runs

The recording: seeds 9,000,060 to 9,001,259 (1,200 matches of 600 s,
about 50 million samples, about 29 GB), in jobs of 24 seeds, each machine
on its own binary built at one commit (recorded with its hash beside
each shard). bc1's held-out seeds, 9,000,054 to 9,000,059, stay held out;
the last 120 new seeds are held out too.

<!-- form:s17 -->

!html(treadcore-brain-8/form/s17.html)

<!-- /form:s17 -->

1. **Filling the card** (reported, no pass mark): a settled epoch's time,
   samples a second, the card's busy share (`nvidia-smi dmon`) and its
   memory, at batch 32,768 and each doubling up to the largest that
   runs. The batch that fills the card is the smallest past which a
   doubling adds less than 5% to samples a second.
2. **More data:** `bc2`, trained on every recorded seed outside the
   held-out ones, agrees with the scripted brain on drive on bc1's
   held-out seeds above 65.5% by more than two errors (above 65.7%). If
   it does not, twenty times the data does not move the drive head, and
   the senses (or the net's size) set the ceiling.
3. **In the census:** a team of `bc2` against a team of `bc1`, on
   columbia, the settings of LR 106 C (110 seeds from 500,000, every map,
   900 s, respawns 3), paired by seed: bc2 above bc1 outside two errors.
   Reported beside map7's reading.

<!-- form:g28 -->

!html(treadcore-brain-8/form/g28.html)

<!-- /form:g28 -->

### C. Results: the recording, the card, and bc2's agreement

**The recording** (`scripts/fleet-record.sh`, run `rec1200`, at `65f5683`;
the pipes, the ssh and the time in LAB-REPORT-FLEET.md): 50 shards, 1,200
seeds, 49,807,225 samples, 29.2 GB, every shard's sha256 equal at source
and store; 14 minutes, 19:35:52 to 19:49:51 on 28 October. *[Correction, 8 December 2026: This was the evening of 27 October: bc2, trained on this recording, was the best in Section 110's sample queue, which ran from 21:40 until it was stopped before full-1 began at 02:17:23 on 28 October (Section 111 A). The run's folder, build/fleet/rec1200, is dated 27 October 19:52.]*

<!-- form:g29 -->

!html(treadcore-brain-8/form/g29.html)

<!-- /form:g29 -->

| Host | Jobs | Seeds | A job: recording + moving | Seeds a second |
| --- | --- | --- | --- | --- |
| calber | 24 | 576 | 24 s + 11 s | 1.01 |
| the Mac | 21 | 504 | 26 s + 13 s | 0.94 |
| columbia | 5 | 120 | 152 s + 12 s | 0.16 |
| nasser | 0 | 0 | joined during the run; its binary built in 3.4 min, after the queue was empty | |

<!-- form:s18 -->

!html(treadcore-brain-8/form/s18.html)

<!-- /form:s18 -->

The same seed recorded on three machines gives three shards, each
reproduced exactly by its own binary: deterministic per binary, as the
census is. nasser's binary is byte for byte columbia's.

<!-- form:g30 -->

!html(treadcore-brain-8/form/g30.html)

<!-- /form:g30 -->

<!-- form:b7 -->

!html(treadcore-brain-8/form/b7.html)

<!-- /form:b7 -->

**Filling the card (B.1).** The trainer's training set kept on the card
(2 shards, 1,819,592 samples), 6 epochs at each batch, the rate scaled
as the square root of the batch; `tools/bc/sweep.sh`, calber's
`~/bc/sweep*/`:

| Batch | Settled epoch | Samples a second | Card busy (dmon `sm`) | Card memory | Drive after 6 epochs |
| --- | --- | --- | --- | --- | --- |
| 4,096 | 0.812 s | 2,240,670 | 30% | 2,147 MB | 64.4% |
| 8,192 | 0.900 s | 2,022,045 | 74% | 2,141 MB | 64.6% |
| 16,384 | 0.873 s | 2,083,325 | 72% | 2,141 MB | 63.8% |
| **32,768** | **0.576 / 0.580 s** | **3,160,676 / 3,139,142** | 33 / 50% | 2,141 MB | 63.5 / 63.8% |
| 65,536 | 0.686 s | 2,650,872 | 54% | 2,143 MB | 63.0% |
| 131,072 | 0.749 s | 2,428,979 | 67% | 2,143 MB | 61.7% |
| 262,144 | 0.810 s | 2,245,291 | 60% | 3,135 MB | 60.3% |
| 524,288 | 0.787 s | 2,311,063 | 65% | 4,127 MB | 52.1% |
| 1,048,576 | 1.102 s | 1,651,750 | 72% | 6,115 MB | 42.1% |

<!-- form:g31 -->

!html(treadcore-brain-8/form/g31.html)

<!-- /form:g31 -->

**The batch that fills the card is 32,768** (measured twice): past it, a
doubling *loses* samples a second, and so does halving it. Larger batches
keep the card busier for less work: its busy share is not a measure of
use on this card (8,192 reads 74% busy and is slower than 32,768 at
50%). The jagged curve is CubeCL choosing different kernels for different
shapes, by the look of it; not measured kernel by kernel. Bigger batches
also learn less in a fixed number of epochs, as expected.

<!-- form:g32 -->

!html(treadcore-brain-8/form/g32.html)

<!-- /form:g32 -->

**Two faults on the card, found by their failures.** A [N, 143] upload is
stored with each row padded to 256 floats: two refused allocations were
exactly 1,024 bytes times the rows (7,319,076,864 for 7,147,536;
3,664,890,880 for 3,578,995). And one buffer of 3.7 GB was refused with
0.6 GB of 11 in use. The senses are now uploaded flat and reshaped on the
card (2.3 GB used where the padded layout asked for 3.7 GB in one piece),
and no upload is over 2 million samples; larger sets are streamed.

<!-- form:g33 -->

!html(treadcore-brain-8/form/g33.html)

<!-- /form:g33 -->

<!-- form:b8 -->

!html(treadcore-brain-8/form/b8.html)

<!-- /form:b8 -->

**bc2 (B.2).** `tools/bc` on all of it: 52,297,473 samples from 1,260
seeds (read in 5.3 s, 30.6 GB in memory), 47,057,911 trained on, held out
bc1's seeds (9,000,054 to 059) and the last 120 (9,001,140 to 259);
batch 32,768, Adam 1e-2, 12 epochs, streamed in uploads of 2 million.
226 s of training: a settled epoch 18.12 +/- 0.12 s, 1,459 steps, 2,597,170
samples a second (83% of the card's peak with the set on it), uploading
0.2 s and waiting on the CPU 0.0 s over all epochs; the CPU 311% busy
assembling chunks, 34 GB of memory. Training loss 0.947 (bc1's 0.986).

<!-- form:g34 -->

!html(treadcore-brain-8/form/g34.html)

<!-- /form:g34 -->

| Head | bc2 on bc1's held-out seeds | bc1 | bc2 on the 120 new held-out seeds | Always the commonest |
| --- | --- | --- | --- | --- |
| drive | **66.6% +/- 0.1** | 65.5% | 67.7% +/- 0.0 | 36.5 / 37.4% |
| gun | 62.7% +/- 1.7 | 64.2% | 65.9% +/- 0.4 | 37.9 / 40.3% |
| mortar | 89.9% +/- 0.2 | 89.3% | 89.8% | 87.7% |
| drone | 96.8% | 96.7% | 96.7% | 94.0% |
| lead | 99.8% | 99.8% | 99.8% | 99.8% |

**Rule part 2: passed.** bc2's drive agreement on bc1's held-out seeds is
66.6%, above 65.7%: twenty times the data moves the drive head by 1.1
points, about eight errors of the difference (0.1 each, 0.14 together). It is a small move for twenty times the
data: most of the drive head's ceiling is not the amount of data. The gun
on bc1's 783 held-out chances is within its error of bc1's; on 16,224 new
chances it reads 65.9%.

<!-- form:g35 -->

!html(treadcore-brain-8/form/g35.html)

<!-- /form:g35 -->

`nets/bc2.bin` (65,752 bytes, sha256 `15f7c8fb...`), on calber and columbia.

### D. In matches: the census, the gauntlet, the match reading

**The census (B.3)**, on columbia, 110 seeds from 500,000, every map,
900 s, respawns 3. bc2's census ran on the binary the fleet's worktree
had left in columbia's shared `target/` (`f1c24a77...`, the same source
as bc1's `742037d`: `git diff 742037d 65f5683 -- source/` is empty), not
on bc1's (`b58bf40a...`). So, as the rule said, bc1 was read again on
bc2's binary, and the two are paired on it:

| Trial team (columbia, 110 seeds) | Binary | Against the defaults |
| --- | --- | --- |
| `bc2` | `f1c24a77` | **-19.76 +/- 0.39** |
| `bc1`, read again | `f1c24a77` | -23.18 +/- 0.49 |
| `bc1` (LR 106 F) | `b58bf40a` | -23.18 +/- 0.49 |
| `map7` (LR 106 F) | `b58bf40a` | -20.33 +/- 0.27 |
| **bc2 less bc1, paired by seed, one binary** | | **+3.42 +/- 0.41** (8.4 errors; bc2 ahead on 87 seeds of 110) |
| bc2 less map7, paired by seed | | +0.57 +/- 0.37 (1.5 errors: inside the noise; ahead on 58 of 110) |

<!-- form:s19 -->

!html(treadcore-brain-8/form/s19.html)

<!-- /form:s19 -->

**Rule part 3: passed.** bc2 plays better than bc1, by 3.42 a seat, well
outside two errors.

<!-- form:g36 -->

!html(treadcore-brain-8/form/g36.html)

<!-- /form:g36 -->

**The two binaries play the same matches.** bc1 read on both gives the same
difference on every one of the 110 seeds: the binaries differ only in the
build path written into them (the source is the same). So bc2 can also be
paired with map7's census, and reads **level with the official net**
(+0.57 +/- 0.37), not above it. `nets/map7.bin` stays official
(LAB-REPORT-FLEET VII: above, outside two errors, is the bar).

<!-- form:g37 -->

!html(treadcore-brain-8/form/g37.html)

<!-- /form:g37 -->

<!-- form:b9 -->

!html(treadcore-brain-8/form/b9.html)

<!-- /form:b9 -->

**The gauntlet** (`make gauntlet`, `GAUNTLET_NETS=bc1,bc2`, 200 runs a
test, on the Mac; `build/bc108/`):

| Test | scripted | map7 | bc1 | bc2 |
| --- | --- | --- | --- | --- |
| G1 fire at an enemy in reach | 100.0% | 100.0% | 100.0% | **29.5%** |
| G2 an enemy behind | 100.0% | 100.0% | 100.0% | 100.0% |
| G3 a shell on a standing tank | 100.0% | 69.5% | 37.0% | 5.0% |
| G4 a strike drone coming | 95.5% | 70.0% | **99.0%** | **96.5%** |
| G5 low armor, home in sight | 100.0% | 25.5% | 0.0% | 0.5% |
| G6 a depot to take | 100.0% | 2.0% | 0.0% | 0.0% |
| G7 a pillbox from outside its ring | 88.5% | 26.0% | 0.0% | 0.0% |
| G8 out of a pillbox's ring | 0.0% | 43.0% | 23.5% | 18.5% |
| G9 a depot across the water | 100.0% | 0.0% | 0.0% | 0.0% |

<!-- form:g38 -->

!html(treadcore-brain-8/form/g38.html)

<!-- /form:g38 -->

**The match reading** (`make train CHECK=net MATCH=40`: seat 9, the first
3 minutes, 40 seeds from 8,000,000):

| Seat 9 | First down (s of 180) | Deaths | Never down | Damage dealt | Kills |
| --- | --- | --- | --- | --- | --- |
| map7 | 129 +/- 9 | 0.82 | 16 of 40 | 27 +/- 8 | 0.20 |
| bc1 | 176 +/- 4 | 0.03 | 39 of 40 | 4 +/- 2 | 0.05 |
| bc2 | 178 +/- 2 | 0.03 | 39 of 40 | 4 +/- 2 | 0.00 |
| the scripted ranger | 163 +/- 5 | 0.33 | 28 of 40 | 63 +/- 8 | 0.70 |

<!-- form:g39 -->

!html(treadcore-brain-8/form/g39.html)

<!-- /form:g39 -->

**What the clones learned.** The scripted brain's moment-to-moment
habits, and not its purposes. They survive: one death in 40 matches each,
a tenth of the scripted ranger's, and they meet a strike drone better than
it does (G4). They do not go anywhere: every test that needs a journey
(home, a depot, a pillbox, across water) is 0%, *[Correction, 8 December 2026: bc2's G5, low armor with home in sight, is 0.5%, one run in 200; the other journeys are 0% for both clones.]* and in a match they deal a
fifteenth of the scripted ranger's damage. The drive label is the sector
of a route the scripted brain planned over the whole map; the net sees
143 senses of its surroundings and not the plan, so where the route
cannot be read from the senses the safest guess is the commonest one,
and a tank that guesses "stop" lives long and does nothing. Twenty times
the data sharpened that habit (bc2 holds fire in G1 where bc1 did not) and
moved the drive head by a point.

<!-- form:g40 -->

!html(treadcore-brain-8/form/g40.html)

<!-- /form:g40 -->

That answers LR 106 F's second question: **the senses, not the amount of
data, set the clone's ceiling.** The next step for imitation is to give
the net what the scripted brain's choices depend on (its goal, as a
sense: the sector and distance of its route's next waypoint and of its
goal), or to stop imitating and train on the census's own score (PPO from
the clone), which needs no labels the net cannot see.

<!-- form:g41 -->

!html(treadcore-brain-8/form/g41.html)

<!-- /form:g41 -->

## 109. fleet-train: the process as a loop, and the Jobs view, 28 October

<!-- form:map4 -->

!html(treadcore-brain-8/form/map4.html)

<!-- /form:map4 -->

Paul: "Create a script to constantly improve, like fleet train: a feature of
orrery, on this Mac." And: "Incorporate the implementation of the Rust
program to give us the GUI to view jobs and pipe commands, like a
supercomputer cluster. Right now our first use case is training CUDA on
treadcore."

<!-- form:s20 -->

!html(treadcore-brain-8/form/s20.html)

<!-- /form:s20 -->

### A. What was built

| Piece | Where | What it does |
| --- | --- | --- |
| the loop | orrery `tools/fleet-train.sh` | rounds of a project's stages until stopped; an event a line; STOP; `status --json` |
| treadcore's stages | `scripts/fleet-train-stages.sh` | record (the fleet), train (calber's card, continuing the best), judge (a census on columbia) |
| a warm start | `tools/bc`, `START=net.bin` | the trainer begins from a saved net: 0 epochs from bc2 writes bc2 back byte for byte, with its agreement to the decimal |
| the lanes as JSON | `scripts/fleet-jobs.py` | each machine's job, state, age, and the pipe it is running |
| the Jobs view | orrery `src/jobs.rs`, `--jobs-cmd` | the museum interface's third face: the loop's rounds and stages, and every machine's lane and pipe, from that document (orrery `docs/fleet-train.md`) |

<!-- form:s21 -->

!html(treadcore-brain-8/form/s21.html)

<!-- /form:s21 -->

**Why each round continues the best instead of starting again.** Training
from scratch on each round's new matches only resamples the same data
(bc1 to bc2 showed twenty times the data moves the drive head by a point),
and calber's 62 GB holds about 1,500 seeds at once. Continuing the best on
each round's new matches lets every round add to what the net has learned
without all of it fitting in memory.

<!-- form:g42 -->

!html(treadcore-brain-8/form/g42.html)

<!-- /form:g42 -->

### B. The rule for every round, written before the first

A round's candidate (the best continued for 4 epochs at batch 32,768,
Adam 3e-3, on the round's 1,200 new matches) is read in the census on
columbia, 110 seeds from 500,000, every map, 900 s, respawns 3, and paired
by seed with the loop's best on the same binary (the best is read again
when the binary differs). **It becomes the loop's best only if it is above
it outside two standard errors.** The loop's best is never the official
net: `nets/map7.bin` changes only when Paul says (LAB-REPORT-FLEET VII).
Reported each round without a pass mark: the drive agreement on bc1's
held-out seeds.

<!-- form:s22 -->

!html(treadcore-brain-8/form/s22.html)

<!-- /form:s22 -->

What would show the loop does not improve: three rounds in a row with no
promotion. Then continuing on more of the scripted brain's matches has
stopped helping, and the next lever is the senses (LR 108 D).

<!-- form:g43 -->

!html(treadcore-brain-8/form/g43.html)

<!-- /form:g43 -->

## 110. One queue for the whole fleet: the scripted brain's weights and the net, in turn, 28 October

<!-- form:map5 -->

!html(treadcore-brain-8/form/map5.html)

<!-- /form:map5 -->

Paul: "The orrery should have a treadcore trainer in a way such that it
knows to train all the variables and rotate between them, placing items
onto the queue and keeping these systems alive, while allowing a Stop
Adding to the Queue button and a Collect Results and Stop Now button."
He chose both kinds of variable in one queue, and reward terms as the
feedback placeholders. Then: "Can we get a sample run of orrery filling
up its queue? Let's see it work."

<!-- form:s23 -->

!html(treadcore-brain-8/form/s23.html)

<!-- /form:s23 -->

### A. What was built

**The engine is orrery's, `tools/fleet-queue.py`:**
- A lane per machine claims jobs by rename, a job at a time. A job says
  what it needs (`cpu`, `gpu`, a host), which jobs come first (`after`),
  and that its host's build comes first (`after_host`).
- A remote job runs under bash in its own process group, so `stop-now`
  stops all of it.
- Files move three ways: `send` before a job, `fetch` back by tar, and
  `deliver` to the store, hashed as it streams.
- **The keeper:**
  - restarts dead lanes;
  - requeues what a dead keeper left running;
  - tops the queue up from the planner;
  - stops adding by itself after five failures in a row (the breaker).
- `stop-adding` drains, collects and ends. `stop-now` stops every job,
  collects and ends.

<!-- form:s24 -->

!html(treadcore-brain-8/form/s24.html)

<!-- /form:s24 -->

**The planner is treadcore's, `scripts/fleet-plan.py`:**
- Each host first builds the queue's commit in its own worktree.
- **Weight trials:** `suggest.py` reads the queue's own ledger. The first
  generation screens every weight at half and double; later ones follow
  the fitted curves. Each trial is a census on one machine. A trial past
  two errors, with no map past two below, is read twice more on held-out
  seeds.
- **Net rounds:** the best net is continued on calber's GPU (`START=`),
  then judged on columbia by a census of the candidate and of the best on
  one binary, paired by seed. A round's result is recorded in
  `plan/round-NNN.json`.

<!-- form:g44 -->

!html(treadcore-brain-8/form/g44.html)

<!-- /form:g44 -->

<!-- form:b10 -->

!html(treadcore-brain-8/form/b10.html)

<!-- /form:b10 -->

**orrery's Training view** shows the queue (`fleet-view.py --queue`):
- the state, and a bar of done, running and failed;
- the counts for each kind, the next job and the last finished;
- each machine's job;
- for an operator only (`--operator`, `--queue-ctl`): Stop adding /
  Resume adding, Collect results and stop now, Start the queue.

<!-- form:g45 -->

!html(treadcore-brain-8/form/g45.html)

<!-- /form:g45 -->

### B. The rules

Unchanged from the runs they come from:
- **A weight trial** passes as in converge (LR 92): past two errors above
  the defaults with no map past two errors below, then both held-out
  reads. It is then a candidate for `make families` and Paul.
- **A net candidate** replaces the queue's best only above it outside two
  errors (LR 109 B).
- Nothing becomes a default, and no net becomes official, without Paul.

<!-- form:s25 -->

!html(treadcore-brain-8/form/s25.html)

<!-- /form:s25 -->

### C. The sample run

`build/queue/sample`, 28 October, from 21:40: *[Correction, 8 December 2026: 27 October: the sample queue was stopped before full-1, whose keeper started at 02:17:23 on 28 October (Section 111 A), and the sample's own events.jsonl begins at 21:40:49 on 27 October.]*
- **Machines:** calber, columbia, nasser and the Mac. saskatchewan was
  left to its run.
- **Settings:** small censuses (4 seeds of 120 s, seeds from 16,000,000),
  one net round (24 seeds of rec2400, 1 epoch, judged on 4 seeds).

| | |
| --- | --- |
| builds | the Mac 19 s, columbia 50 s, calber 171 s (with the trainer), nasser |
| net round 1 | trained in 11 s; candidate less bc2 +0.64 +/- 0.40 over 4 seeds: the best stays |
| weight trials in the first 5 minutes after the fixes | 70, none failed: the Mac 38, columbia 16, calber 10, nasser 6; 6.4 s each on average |
| past two errors | 1 (w0082): its two held-out reads queued by the planner |

<!-- form:s26 -->

!html(treadcore-brain-8/form/s26.html)

<!-- /form:s26 -->

**Two faults, found by the sample run:**
1. **The Mac has no `nproc`.** Every trial the Mac took failed at once. The
   Mac's lane, fastest to fail, took all 57 before anything noticed. Now
   `nproc || sysctl -n hw.ncpu`.
2. **Nothing stopped the loop.** The queue had no breaker, so the keeper
   kept planning trials that failed. Now it stops adding after five
   failures in a row.

<!-- form:g46 -->

!html(treadcore-brain-8/form/g46.html)

<!-- /form:g46 -->

The 57 failed jobs are kept in `failed-before-fix/`.

## 111. The queue at full settings: what four hours played, 28 October

<!-- form:map6 -->

!html(treadcore-brain-8/form/map6.html)

<!-- /form:map6 -->

Paul: "Continue running the census on the fleet." He chose to replace the
sample (LR 110 C) with the queue at full settings. Then: "How many
computations have been run? Over a million?" and "Add a lab report about
these counts."

<!-- form:s27 -->

!html(treadcore-brain-8/form/s27.html)

<!-- /form:s27 -->

### A. The run

`build/queue/full-1`, keeper started 02:17:23 on 28 October:
- **Settings:** those of orrery's `docs/fleet-train.md`.
  - Commit 8e5df88 on every host.
  - Weight trials: 55 seeds of 900 s from 6,000,000.
  - Held-out reads: 400 seeds from 7,000,000. saskatchewan's run draws
    its trials from 2,000,000 and its held-out seeds from 3,000,000, so
    the two never share a seed.
  - Net rounds: two, each on 1,200 seeds of rec2400 (4 epochs, batch
    32,768), judged on 110 seeds.
- **Machines:** calber, columbia, nasser and the Mac. saskatchewan was
  left to `make converge` (load about 20 of 24).
- **Before it:** the sample queue was stopped with `stop-now` after
  2,175 tiny trials. Its 29 failures were all lost ssh connections
  (exit 255), none a fault of the code.
- **The Mac:** kept awake with `caffeinate -dimsu`, at Paul's word.

<!-- form:s28 -->

!html(treadcore-brain-8/form/s28.html)

<!-- /form:s28 -->

### B. The counts

`scripts/fleet-count.py build/queue/full-1` (new) counts what the queue
has fetched back, at 06:26:56, 4 h 10 min after the start:
- **A game** is one line `seed S on MAP: trial team T` in a census log.
  A seed plays three games, with the trial in each team's seat.
- **Seat-ticks, thinks and moves** are each job's own meter line.
  - A seat-tick is one tank seat advanced one game tick.
  - A think is one decision of a brain.
  - A move is one route planned.
- Jobs still running are not counted.

<!-- form:g47 -->

!html(treadcore-brain-8/form/g47.html)

<!-- /form:g47 -->

| Kind | Census logs | Games | Seat-ticks | Thinks | Moves |
| --- | ---: | ---: | ---: | ---: | ---: |
| weight trials | 1,164 | 24,585 | 6,757,079,968 | 957,738,999 | 250,016,569 |
| held-out reads | 80 | 12,000 | 3,285,884,736 | 463,260,527 | 120,723,097 |
| net judging | 32 | 1,320 | 364,327,056 | 36,308,633 | 9,769,679 |
| **all** | **1,276** | **37,905** | **10,407,291,760** | **1,457,308,159** | **380,509,345** |

**The net training on calber's GPU:**
- Round 1: 52,067,105 samples × 4 epochs = 208,268,420 sample-steps, in
  90.6 s.
- Round 2: 51,962,086 samples × 4 epochs = 207,848,344 sample-steps, in
  87.8 s.
- Each read 57 million samples (33.5 GB) of 1,380 seeds, and held 5.2
  million out.

<!-- form:g48 -->

!html(treadcore-brain-8/form/g48.html)

<!-- /form:g48 -->

<!-- form:b11 -->

!html(treadcore-brain-8/form/b11.html)

<!-- /form:b11 -->

**The machines** (seconds busy from `events.jsonl`; games from the
queue's ledger, three to a seed, which lags the logs by a census or two):

| Host | Busy | Jobs done | Games (ledger) |
| --- | ---: | --- | ---: |
| calber | 4.1 h | 61 weight, 2 net (training), 1 build | 13,710 |
| the Mac | 4.1 h | 70 weight, 1 build | 15,360 |
| columbia | 3.8 h | 21 weight, 2 net (judging), 1 build | 5,535 + 1,320 judging |
| nasser | 3.3 h | 7 weight, 1 build | 1,155 |

<!-- form:s29 -->

!html(treadcore-brain-8/form/s29.html)

<!-- /form:s29 -->

**In a sentence:** 37,905 games of 15 minutes, or 9,476 hours of play,
in 4 hours 10 minutes.
- That is about 9,100 games, 350 million thinks and 2.5 billion
  seat-ticks an hour.
- The median census ran at 18.3 µs a seat-tick.
- So: over a million in thinks (1.46 billion), seat-ticks (10.4
  billion), moves (381 million) and training sample-steps (416 million).
  Not yet in games: at this rate a million games is about 4.6 days.

<!-- form:g49 -->

!html(treadcore-brain-8/form/g49.html)

<!-- /form:g49 -->

### C. What the counts bought

**Weight trials.** 144 in the ledger at 06:26.
- **Past two errors:** 6.
- **Exactly zero:** 19, every seed +0.00 ± 0.00. The log names the
  changed weight, so it was applied; every seat scored as in the
  baseline. Among them: `advance_band` 0.675 and
  0.175, `beta` 0.15 and 0.6, `bridge_keep` 90 and 360, `bridge_soft`
  3 and 12, `c_boat` 10, `commit` 0.2. On these maps and seeds these
  weights change no score.

<!-- form:s30 -->

!html(treadcore-brain-8/form/s30.html)

<!-- /form:s30 -->

**Held-out reads, 400 seeds each:**

| Trial | Weights | Read 1 | Read 2 |
| --- | --- | --- | --- |
| w0011 | advance_band 0.675, alpha 0.513, answer_cap 2.51 | +0.56 ± 0.24 pass | −0.11 ± 0.24 |
| w0095 | castle_inside 8 | −0.02 ± 0.16 | +0.56 ± 0.21 pass |
| w0113 | base_r 8, beta 0.6, bridge_keep 360, castle_inside 8 | +0.19 ± 0.19 | +0.40 ± 0.19 pass |
| w0116 | column_gap 1 | −0.02 ± 0.17 | −0.20 ± 0.12 |
| w0117 | castle_inside 8 | running | +0.28 ± 0.21 |
| w0128 | castle_inside 8 | +0.80 ± 0.21 pass | running |

<!-- form:g50 -->

!html(treadcore-brain-8/form/g50.html)

<!-- /form:g50 -->

- **No trial has passed both reads**, so none is a candidate under the
  rule of LR 92.
- **`castle_inside` 8** alone has ten 55-seed censuses, all at or
  above zero (+0.01 to +1.18), and three of them reached held-out reads.
  Of its five reads so far, 2 pass, 3 are inside the noise, none below. *[Correction, 8 December 2026: The table above holds four finished reads of castle_inside 8 alone: w0095's −0.02 and +0.56, w0117's +0.28 and w0128's +0.80; two pass and two are inside the noise, and two more are running. None is below by two errors, so the finding stands.]* saskatchewan's run
  points the same way: its best has `castle_inside` 6.78, and
  `best-less-castle_inside` is among its candidates.
- **Correction:** the session first told Paul that three trials passed
  their re-checks. Each had passed one of two.

<!-- form:g51 -->

!html(treadcore-brain-8/form/g51.html)

<!-- /form:g51 -->

<!-- form:b12 -->

!html(treadcore-brain-8/form/b12.html)

<!-- /form:b12 -->

**Net rounds:**
- Round 1: candidate less bc2 −0.77 ± 0.36 over 110 seeds.
- Round 2: +0.18 ± 0.35.
- bc2 stays the queue's best. The clones are at their ceiling (LR 108 D).

<!-- form:g52 -->

!html(treadcore-brain-8/form/g52.html)

<!-- /form:g52 -->

### D. Decisions

- **`castle_inside` 8 waits** for its two reads still running (Paul's
  choice). It joins saskatchewan's `candidates.txt` with the verdict
  those reads give, marked as from the fleet queue at 8e5df88.
- **The queue goes on** at full settings. Nothing is promoted; no
  default changes; no net becomes official.

<!-- form:s31 -->

!html(treadcore-brain-8/form/s31.html)

<!-- /form:s31 -->

## 112. Families on the fleet: the first make target orrery takes over, 28 October

<!-- form:map7 -->

!html(treadcore-brain-8/form/map7.html)

<!-- /form:map7 -->

Paul: "What needs to be done with make families? We want orrery to take
over all make training commands. We want to use orrery to orchestrate
training as a fleet. We no longer start training from a make command.
Remove the training from make, and insert them all into orrery. Make sure
all aspects are accomplished, including collecting the data and
incorporating the updates into treadcore itself."

<!-- form:g53 -->

!html(treadcore-brain-8/form/g53.html)

<!-- /form:g53 -->

He chose:
- all 13 training and measurement targets leave the Makefile;
- a candidate that holds is prepared for treadcore and he approves it;
- families reads every candidate, newest first.

<!-- form:s32 -->

!html(treadcore-brain-8/form/s32.html)

<!-- /form:s32 -->

This section is step 1 of 6:
1. families on the fleet;
2. one ledger of every census;
3. every other kind of job;
4. starting a run from orrery;
5. promotion;
6. the Makefile and the documents.

<!-- form:s33 -->

!html(treadcore-brain-8/form/s33.html)

<!-- /form:s33 -->

### A. What `make families` was

`make families` runs `every_family_holds_its_floor`, which is a test in
the brain's test binary:
- It runs the 9 scenario families of `scenarios/families/`, 400 or 1,000
  seeds each, with `SCENARIO_SET` applied.
- It fails if any family's share falls under its floor.
- It is the check the census cannot make: a change can score better on
  average and still break one situation (CI-044, backlog 62).

<!-- form:s34 -->

!html(treadcore-brain-8/form/s34.html)

<!-- /form:s34 -->

It runs on one thread. On the Mac it took 55 s for one candidate.

<!-- form:g54 -->

!html(treadcore-brain-8/form/g54.html)

<!-- /form:g54 -->

### B. The job

`scripts/fleet-plan.py` has a third kind of job, `families`, switched
on by `plan.json`'s `families` key:

<!-- form:s35 -->

!html(treadcore-brain-8/form/s35.html)

<!-- /form:s35 -->

```json
"families": {"converge": ["build/saskatchewan/converge/20261026-181011"], "queue": true, "batch": 8}
```

**The candidates, in order:**
1. the defaults;
2. the queue's own trials that passed both held-out reads (read from the
   jobs' titles, `held-out read K of wNNNN`);
3. each converge run's `CANDIDATE` lines, newest generation first.

<!-- form:g55 -->

!html(treadcore-brain-8/form/g55.html)

<!-- /form:g55 -->

**A job takes a batch of 8 candidates** and runs them side by side, one
to a core, with the census binary each host already built at the
queue's commit. That binary is the brain's test binary, so the families
test is in it.

<!-- form:g56 -->

!html(treadcore-brain-8/form/g56.html)

<!-- /form:g56 -->

**A family under its floor is a verdict, not a failed job.** The test's
exit status is written as `holds` or `UNDER`. Otherwise the queue's
breaker would count a weak candidate as a fault.

<!-- form:g57 -->

!html(treadcore-brain-8/form/g57.html)

<!-- /form:g57 -->

<!-- form:b13 -->

!html(treadcore-brain-8/form/b13.html)

<!-- /form:b13 -->

**Reading the results:** `fleet-plan.py QDIR families` (and `collect`)
reads every result into `plan/families.json`: for each candidate, its
set, its verdict, and every family's share, error and floor.

<!-- form:g58 -->

!html(treadcore-brain-8/form/g58.html)

<!-- /form:g58 -->

**Why the queue's commit is right for saskatchewan's candidates:**
- They were found at 7d0af54, and the queue builds 8e5df88.
- The defaults the two commits dump are identical: 111 weights, *[Correction, 8 December 2026: weights.rs at 7d0af54 and at 8e5df88 lists 110 weights; the dump's 111 lines are those 110 and the caps line (full-1's defaults.toml).]* the
  same values.
- So a candidate's file of changes means the same on both. A promotion
  lands on the queue's commit or later.

<!-- form:g59 -->

!html(treadcore-brain-8/form/g59.html)

<!-- /form:g59 -->

### C. The run

28 October, 09:12 to 09:16, in `build/queue/full-1`:
- 6 jobs on the Mac and boburner;
- 42 candidates: the defaults, the queue's two trials of
  `castle_inside 8` (w0170 and w0182), and converge's 39 (its 40th line
  is the queue's own candidate, added to its list at Paul's word);
- 38 to 46 s a candidate.

<!-- form:g60 -->

!html(treadcore-brain-8/form/g60.html)

<!-- /form:g60 -->

**All 42 hold every floor.** The family lines carry each candidate's set
in brackets, so the weights were applied, and the shares differ:

| Family (floor) | Defaults | Lowest candidate | Highest |
| --- | ---: | ---: | ---: |
| a duel in the open (55%) | 76.2% | 75.2% (gen59/best-less-dodge_horizon) | 84.0% |
| a naval start by a bare islet (95%) | 100.0% | 100.0% | 100.0% |
| a raid on a guarded base (75%) | 81.5% | 81.5% | 81.5% |
| a raid on the held ground (95%) | 100.0% | 100.0% | 100.0% |
| a rolling tank under a shell (99%) | 100.0% | 99.8% | 100.0% |
| a rolling tank under two shells (99%) | 100.0% | 99.3% | 100.0% |
| a standing tank under a shell (99%) | 99.9% | 99.9% | 100.0% |
| a standing tank under two shells (99%) | 99.9% | 99.7% | 99.9% |
| a tank under a ready gun (80%) | 83.6% | 82.5% (gen53/best) | 83.6% |

<!-- form:s36 -->

!html(treadcore-brain-8/form/s36.html)

<!-- /form:s36 -->

- **The tightest family** is the ready gun: 2.5 points over its floor at
  worst. *[Correction, 8 December 2026: In points, a rolling tank under two shells is closer, 99.3% at worst against its 99% floor (0.3 points), and a standing tank under two shells 0.7; the ready gun is the tightest only as a share of its room above the floor (2.5 of 20 points).]*
- **gen64/best** is `castle_inside` 6.56, `dodge_horizon` 1.14, `kite_in`
  4.5, `longshot_every` 2.59, `w_in_range` 1.4 and `w_near` 2.
  - Census: +2.97 ± 0.71 over 55 seeds.
  - Held out: +2.40 ± 0.28 and +2.32 ± 0.28 over 400 seeds each.
  - Families: it lifts the duel from 76.2% to 84.0%.
  - This makes it the strongest candidate so far.

<!-- form:g61 -->

!html(treadcore-brain-8/form/g61.html)

<!-- /form:g61 -->

### D. `castle_inside 8` passes

Of its 14 held-out reads, none is below −0.02. Two of its trials passed
both reads:
- w0170: +0.43 ± 0.17 and +0.66 ± 0.21;
- w0182: +0.50 ± 0.17 and +0.64 ± 0.21.

<!-- form:s37 -->

!html(treadcore-brain-8/form/s37.html)

<!-- /form:s37 -->

Under LR 92's rule it is a candidate. As Paul chose (LR 111 D), it was
added to saskatchewan's `candidates.txt`, marked as from the fleet queue.

<!-- form:g62 -->

!html(treadcore-brain-8/form/g62.html)

<!-- /form:g62 -->

### E. A fault found on the way: a dead host failed the queue

At 09:07 nasser dropped off the network. Its lane then:
- failed the census it was running;
- failed ten more jobs in 31 s (ssh: "Host is down");
- tripped the breaker, so the whole queue stopped adding.

<!-- form:s38 -->

!html(treadcore-brain-8/form/s38.html)

<!-- /form:s38 -->

Removing a host from `config.json` did not help either: its lane lives
until the keeper restarts.

<!-- form:g63 -->

!html(treadcore-brain-8/form/g63.html)

<!-- /form:g63 -->

**The fix is in orrery's `tools/fleet-queue.py`:**
- **An unreachable host's lane waits** and takes nothing. It is probed
  each minute (`ssh … true`), with events `host unreachable` and
  `host back`.
- **A job that ends with ssh's own failure (255)** on a host that cannot
  then be reached goes back on the queue, its log kept. It is not
  failed, and the breaker does not count it.
- **A host removed from `config.json`** ends its lane after the job in
  hand (`lane left`).

<!-- form:g64 -->

!html(treadcore-brain-8/form/g64.html)

<!-- /form:g64 -->

<!-- form:b14 -->

!html(treadcore-brain-8/form/b14.html)

<!-- /form:b14 -->

**Tested on a throwaway queue** of a local host and nasser, still down:
- six jobs all ran on the local host, none failed, and nasser's lane said
  `unreachable`;
- removed from the config, its lane left.

<!-- form:g65 -->

!html(treadcore-brain-8/form/g65.html)

<!-- /form:g65 -->

The running keeper still has the old code, so it changes on its next
start. Until then nasser is parked: its build record is in `set-aside/`,
which stops its lane taking anything.

<!-- form:g66 -->

!html(treadcore-brain-8/form/g66.html)

<!-- /form:g66 -->

### F. Next

Step 2: one ledger. It joins saskatchewan's 1,133 censuses (copied to
`build/saskatchewan/`), the sample queue and `full-1`, each row keeping
its machine.

<!-- form:s39 -->

!html(treadcore-brain-8/form/s39.html)

<!-- /form:s39 -->

## 113. Orrery holds the orchestration: the newest commit, sync, and shutdown, 28 October

<!-- form:map8 -->

!html(treadcore-brain-8/form/map8.html)

<!-- /form:map8 -->

Paul:
> "To confirm that all training of make, make census, make family, and
> other fleet orchestration is now done, scheduled, and collected by
> orrery: we want all orchestration coded in orrery, so we don't need to
> manually collect using manual shell commands; we want a sync updater.
> We also want the fleet to be able to accept Shutdown Now commands for
> the fleet. Where we finished, report back, then shut down as they
> complete."

Then: "Yes, go ahead in that order, and make sure at each step that each of
the computers in the fleet gets the updated values for training. I'm sure
it's already done, but we need to be git pushing and git pulling and
using these numbers to always work with the newest. The computer running
orrery would be pushing."

<!-- form:s40 -->

!html(treadcore-brain-8/form/s40.html)

<!-- /form:s40 -->

The answer to "to confirm" was no. Only weight trials, net rounds and
families ran from orrery; the rest were make targets or hand commands.
This section is the second step.

<!-- form:s41 -->

!html(treadcore-brain-8/form/s41.html)

<!-- /form:s41 -->

### A. What moved

**From treadcore to orrery:**

| treadcore (removed) | orrery |
| --- | --- |
| `scripts/fleet-plan.py` | `tools/plans/treadcore.py`, the plan for treadcore |
| `scripts/fleet-view.py` | `tools/plans/treadcore-view.py`, what the Training view draws |
| `scripts/fleet-jobs.py` | `tools/plans/treadcore-jobs.py` |
| `scripts/fleet-count.py` | `tools/plans/treadcore-count.py` |

<!-- form:g67 -->

!html(treadcore-brain-8/form/g67.html)

<!-- /form:g67 -->

**treadcore keeps the work**, which orrery calls:
- `scripts/census.sh`;
- the brain's test binary (the census and the families);
- `scripts/ledger.py` and `scripts/suggest.py`;
- `tools/bc`.

<!-- form:s42 -->

!html(treadcore-brain-8/form/s42.html)

<!-- /form:s42 -->

`fleet-record.sh` and `fleet-train-stages.sh`, the recording, move with
the job kinds (step 3).

<!-- form:g68 -->

!html(treadcore-brain-8/form/g68.html)

<!-- /form:g68 -->

### B. The newest commit, on every machine

`plan.json`'s `"commit": "origin/main"` is read again, after a
`git fetch`, at every top-up.

<!-- form:s43 -->

!html(treadcore-brain-8/form/s43.html)

<!-- /form:s43 -->

**Building.** Each machine builds each commit once:
- in `~/fleet/q-NAME/c/SHORT/`, as a worktree with the census binary and
  the defaults;
- by a job `prep-HOST-SHORT`, which every later job on that machine
  waits for.

<!-- form:g69 -->

!html(treadcore-brain-8/form/g69.html)

<!-- /form:g69 -->

New jobs use the newest commit. A job already planned runs on the
build it was planned with.

<!-- form:g70 -->

!html(treadcore-brain-8/form/g70.html)

<!-- /form:g70 -->

**Pulling.** Before building, a machine fast-forwards its own checkout
(`~/code/treadcore`) to `origin/main`. It does so only when the checkout
is clean and on main; otherwise it says so and leaves it as it is.
saskatchewan's checkout went from 7d0af54 to ea336a6 ("checkout: main at
ea336a6").

<!-- form:g71 -->

!html(treadcore-brain-8/form/g71.html)

<!-- /form:g71 -->

**Pushing.** This Mac, which runs orrery, pushes. Paul asked for a commit
and push at the end of each step, so the fleet trains on the newest.

<!-- form:g72 -->

!html(treadcore-brain-8/form/g72.html)

<!-- /form:g72 -->

<!-- form:b15 -->

!html(treadcore-brain-8/form/b15.html)

<!-- /form:b15 -->

**History follows the defaults.** The fit reads the queue's own censuses,
and the fleet's history (`"history": "build/ledger/fleet.tsv"`) where a
row has:
- 55 seeds or more, 900 s, and every map;
- a commit whose `weights.rs` is today's (compared by git's blob hash,
  never a dirty "+").

<!-- form:g73 -->

!html(treadcore-brain-8/form/g73.html)

<!-- /form:g73 -->

A promotion changes `weights.rs`, so later trials are read against the
new defaults and are never mixed with the old. grove's first generation
read **1,153** history rows: saskatchewan's converge run, and the
queues. Its first `best` combined `castle_inside` 8 with converge's
`kite_in`, `longshot_every`, `w_in_range` and `w_near`.

<!-- form:g74 -->

!html(treadcore-brain-8/form/g74.html)

<!-- /form:g74 -->

### C. Sync: gathered without a hand

The keeper runs `PLANNER sync` every `sync_s` seconds (1,800), and at the
end. A sync does three things:
1. **Each machine's ledger.** `scripts/ledger.py` runs on that machine
   over ssh, so each row keeps its census binary's hash. The ledgers go
   to `build/ledger/HOST.tsv`.
2. **Each machine's converge records**, without binaries, into
   `build/fleet-sync/HOST/converge/`.
3. **Every queue's ledger.**

<!-- form:g75 -->

!html(treadcore-brain-8/form/g75.html)

<!-- /form:g75 -->

All of it is joined by `ledger.py --merge` into `build/ledger/fleet.tsv`,
with a summary in `build/ledger/sync.json`. The Mac's names
(users-iMac, users-iMac.lan, iMac.lan) become one, `mac`, by the
config's `aliases`.

<!-- form:g76 -->

!html(treadcore-brain-8/form/g76.html)

<!-- /form:g76 -->

<!-- form:b16 -->

!html(treadcore-brain-8/form/b16.html)

<!-- /form:b16 -->

The first sync took 13.7 s and joined **3,622 censuses**:

| Machine | Censuses |
| --- | ---: |
| saskatchewan | 1,139 |
| the Mac | 1,435 |
| columbia | 450 |
| calber | 438 |
| nasser | 151 |
| boburner | 9 |

<!-- form:s44 -->

!html(treadcore-brain-8/form/s44.html)

<!-- /form:s44 -->

`tools/fleet-queue.py DIR sync`, or **Sync now** in orrery, gathers at
once. This replaces the rsync and the ledger script run by hand earlier
in the day.

<!-- form:g77 -->

!html(treadcore-brain-8/form/g77.html)

<!-- /form:g77 -->

### D. Shutdown Now

`tools/fleet-queue.py DIR shutdown-now`, or **Shut the fleet down** in
orrery, which must be pressed twice.

<!-- form:s45 -->

!html(treadcore-brain-8/form/s45.html)

<!-- /form:s45 -->

1. **Nothing new starts.** The flags are STOP_ADDING and SHUTDOWN.
2. **Each lane finishes the job in hand.** Its results are fetched as
   always.
3. **It reports:** `PLANNER sync HOST` gathers that machine's ledger
   before it goes.
4. **It powers off,** by the host's `poweroff` command in `config.json`.
   - The command is run detached, after a 2 s sleep, so ssh's lost
     connection is expected.
   - A host that then answers is reported `poweroff failed`.
   - A host with no `poweroff` is `left running`.
5. **The keeper writes `shutdown.json`** when no lane is left, and ends.
   For each machine it holds the last job, its result and time, whether
   it reported, and its power state. It also lists the jobs never
   started.

<!-- form:g78 -->

!html(treadcore-brain-8/form/g78.html)

<!-- /form:g78 -->

**Tested on a scratch queue** of this Mac (no `poweroff`) and boburner
(`"poweroff": "true"`, a command that does not power off), with six 8 s
jobs and shutdown asked at 4 s:

<!-- form:g79 -->

!html(treadcore-brain-8/form/g79.html)

<!-- /form:g79 -->

```
here: t00, left running; boburner: t01, poweroff failed; 4 jobs never started
```

Both finished the job in hand and reported, and neither took another.

<!-- form:b17 -->

!html(treadcore-brain-8/form/b17.html)

<!-- /form:b17 -->

**No machine can yet power off without a password.** `sudo -n` and
`doas -n` fail on all five. orrery's `tools/fleet-poweroff-setup.sh`
writes one rule that lets `user` run only the power-off command:
- `/etc/doas.d/fleet-poweroff.conf` on the Alpine machines;
- `/etc/sudoers.d/fleet-poweroff` on the Ubuntu ones, checked by
  `visudo -c`.

<!-- form:g80 -->

!html(treadcore-brain-8/form/g80.html)

<!-- /form:g80 -->

It is copied to each machine's home folder; Paul runs it once on each.

### E. Orrery

- **`--queue DIR`.** One flag sets both what the Training view reads and
  what its buttons run:

  ```
  cargo run --release -- --gui --operator paul --fleet grove --fleet-cmd "$HOME/.local/bin/copal fleet" --queue $HOME/code/treadcore/build/queue/grove
  ```

- **Two buttons:** Sync now, and Shut the fleet down (two presses).
- **New lines under the bar:** the last sync, and the shutdown report.
- **The guide,** `docs/fleet-train.md`, is rewritten for grove.
- **Checks:** 335 tests pass, and the build is clean in the files
  changed.

<!-- form:s46 -->

!html(treadcore-brain-8/form/s46.html)

<!-- /form:s46 -->

### F. saskatchewan joins

- **Its converge run stopped at the end of generation 64**, at 09:31:21,
  as Paul asked ("Stop saskatchewan after this run").
  - Generation 65's first census had started 12 s before. Its
    `census.sh` kept launching games until it was stopped by process
    name (`pkill -x census-bin`).
  - That census is unfinished: a `RESUME` would replay it.
- **Its data:** 1,140 censuses and the converge records, copied to the
  Mac and now gathered by every sync.
- **In grove,** it is the census host (it supplies the defaults) and
  takes CPU work: 24 threads.

<!-- form:s47 -->

!html(treadcore-brain-8/form/s47.html)

<!-- /form:s47 -->

### G. The queues

- **full-1** drained: its 9 queued trials were set aside unstarted, and
  its running jobs finished.
- **grove** started at 09:35 on saskatchewan and boburner. Both built
  ea336a6 in 17 to 19 s, the build cache being shared.
- **The other machines join grove** as full-1 ends.
- **Families on ea336a6:** 40 candidates (the defaults and converge's 39),
  and **all 40 hold every floor**, as on 8e5df88.

<!-- form:s48 -->

!html(treadcore-brain-8/form/s48.html)

<!-- /form:s48 -->

### H. Also

- **The lost ethernet.** Paul unplugged a cable during the day; nasser's
  outage at 09:07 was that. With the keeper of LR 112's fix, a lost host
  now waits instead of failing jobs.
- **Next, step 3:** every other make target as a job kind of the plan:
  - a census of A against B;
  - parts, switches, roundrobin, SPSA and tune;
  - train (evolution strategies), school, gauntlet and clips;
  - the recording.

<!-- form:s49 -->

!html(treadcore-brain-8/form/s49.html)

<!-- /form:s49 -->

<!-- form:data -->

## Test Data and Simulations

Every number here is the report's. Agreement was read on held-out matches, head by head, against a net that always says the commonest label. The census played 110 seeds from 500,000 on every map, 900 s a match, respawns 3, on columbia, the two teams paired by seed on one binary. The gauntlet ran 200 runs a test on the Mac, and the match reading took seat 9's first three minutes over 40 seeds. Training was timed on calber (an i7-9700F with 8 threads, and the GTX 1080 Ti): a settled epoch is the mean of epochs 2 to 12, and the card's sweep ran 6 epochs at each batch. The queue's counts were taken 4 hours 10 minutes after full-1 began.

| Run | Reading |
|---|---|
| bc1: drive agreement, held out | 65.5% ± 0.1; always stop: 36.5% |
| bc1 less map7, 110 seeds | −2.85 ± 0.44: rule part 2 failed |
| A settled step, the first trainer | CUDA 6.4 ms; flex 5.6 ms |
| A settled epoch, batch 32,768 | CUDA 0.643 s; flex 5.035 s |
| bc2: drive on bc1's held-out seeds | 66.6% ± 0.1 |
| bc2 less bc1, one binary | +3.42 ± 0.41 |
| bc2 less map7 | +0.57 ± 0.37: level |
| full-1, 4 hours 10 minutes | 37,905 games; 10.4 billion seat-ticks |

!html(treadcore-brain-8/form/data.html)

The first chart is a replay of the measured numbers in Section 108's sweep, eight of its nine batches (524,288 left out), in millions of samples a second. The second is a simulation run forward from Section 107's table at batch 32,768: a run's time after n epochs, T(n) = T₁ + (n − 1) × t, T₁ its first epoch and t a settled one. CUDA's first epoch took 7.4 s at best and 18.4 s at worst, then 0.643 s an epoch; flex's took 5.0 s, then 5.035 s. CUDA passes flex at the second epoch from its best start and only at the fifth from its worst; at 12 epochs it takes 14.5 to 25.5 s against flex's 60.4 s.

<!-- /form:data -->

