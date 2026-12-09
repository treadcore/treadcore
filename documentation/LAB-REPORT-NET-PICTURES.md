# Lab report: the net in orrery

*Paul Richeson · Lab Report — IEEE Format · 28 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

*Pictures of orrery's Training view, why the learned tank's weight
matrices look the way they do, and what the view needs to show how
training goes. 28 October 2026. The same report as a page, with markers
on the pictures: `reports/2026-10-28-the-net-in-orrery.html`.
Companions: LAB-REPORT-BRAIN.md sections 106 to 109; LAB-REPORT-FLEET.md;
orrery's `docs/fleet-train.md`.*

<!-- form:g1 -->

!html(treadcore-net-pictures/form/g1.html)

<!-- /form:g1 -->

## Abstract: TL;DR, Question, Summary

<!-- form:front -->

!html(treadcore-net-pictures/form/seal.html)

**TL;DR.** The first weight matrix of bc2, the net orrery's Training view draws, looks washed out because one weight of 31.8 sets the color scale while the median weight is 0.07. Its pale bands are weights that never trained: 24 of the 143 senses were never non-zero, and 2 of the 7 decisions, squad and signal, were never trained.

**Question.** Why do the learned tank's three weight matrices look the way they do in orrery's Training view, and what does the view need to show how training goes?

**Summary.** orrery's Training view draws bc2, the clone of the scripted brain trained on 47 million moments of its play: a fully connected net of 143 senses in, two layers of 64 units and 47 scores out, 16,431 numbers. Measured from its file, nets/bc2.bin, and from 200,000 recorded moments: the first matrix's scale runs to ±31.83, its largest weight, on how close a drone is, while its median weight is 0.071 and 99% of its weights are under 2.32, so it looks pale. The tank's speed carries the second-largest weight, 23.1. 24 of the 143 senses were never non-zero, among them the 9 hints, whose weights keep their random start (a mean size of 0.041, within ±1/√143 = ±0.084). Squad and signal, 2 of the 7 decisions, have no recorded label, and their weights stay under the starting bound of ±0.125. The middle matrix has no shape, since hidden units have no order, but it learned: a mean weight size of 0.186, three times an untrained layer's 0.0625. 59% and 60% of the first two layers' weights are negative. To show how training goes, the view needs, first of all, a color scale that a few weights cannot wash out, progress over rounds, and what each round changed.

!html(treadcore-net-pictures/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later work changed parts of this report. The same day, section 115 of *The brain: lab report and design* put the Training view in four pages, Fleet, Runs, Found and Net, under a band with the operator's buttons, among them Stop adding and Collect results and stop now; on the Net page, pointing at a cell reads its weight and what its row and column are, without enlarging. On 30 October, orrery's *Reading a Growing Game Brain* added Matrices and Senses tabs that read the layers of bc2.bin: 85% of the first layer's entries are near zero, with a stable rank of 3.4, and in the Senses tab the hints are the faintest. By December the tank's net was another: *The Net, Explained* (7 December 2026) describes a 71-48-48-6 net of 6,102 weights, bred on the fleet's graphics cards, whose 71 senses were locked as SENSES-71 on 4 December (section 168 of the brain report).

<!-- /form:update -->

**Abstract.** orrery's Training view draws the net being trained: `bc2`, the clone of
the scripted brain trained on 47 million moments of its play. It is a
fully connected net, 143 senses in, two layers of 64 units, 47 scores
out: 16,431 numbers. The pictures are explained here from measurements of
its file, `nets/bc2.bin`, and of 200,000 recorded moments.

<!-- form:g2 -->

!html(treadcore-net-pictures/form/g2.html)

<!-- /form:g2 -->

What the measurements show:

- 24 of the 143 senses are never non-zero, and their weights are still
  random.
- 2 of the 7 decisions (squad, signal) were never trained.
- Two senses carry the largest weights: how close a drone is (31.8), and
  the tank's speed (23.1).
- The first matrix's color scale is set by its largest weight, while its
  median weight is 0.07. That is why the first matrix looks washed out.

<!-- form:g3 -->

!html(treadcore-net-pictures/form/g3.html)

<!-- /form:g3 -->

<!-- form:b1 -->

!html(treadcore-net-pictures/form/b1.html)

<!-- /form:b1 -->

The view needs, first of all: a color scale that a few weights cannot
wash out, progress over rounds, and what each round changed.

<!-- form:g4 -->

!html(treadcore-net-pictures/form/g4.html)

<!-- /form:g4 -->

| | |
| --- | --- |
| numbers in the net | 16,431 |
| senses never non-zero in the sample | 24 of 143 |
| largest weight / median | 31.8 / 0.07 |
| negative weights, first two layers | 59%, 60% |

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** A tank in our game learns to play by copying another tank that follows written rules. What it learns is kept as thousands of numbers: its brain. Orrery, the program that watches the computers teach it, draws those numbers as big squares of colored dots, green where a number pushes and red where it pulls. The squares look pale. That is because one or two numbers are giant, and the picture sets its brightest color by the biggest one, so all the ordinary numbers look faint. Some stripes are pale for another reason: a few of the tank's senses were never switched on while it learned, so their numbers never moved from where they started, like dials nobody touched. And one picture is only one moment. To see a tank learning, you need to see what changes. (Figs. P1 and P2.)

!html(treadcore-net-pictures/form/pass1.html)

**For everyone.** orrery's Training view follows a round of training in three steps: the fleet records the scripted brain's matches, calber's graphics card trains a net to copy it, and columbia judges the result in the census. The net it draws is bc2: 143 senses in, two layers of 64 units, and 47 scores out, the choices of seven decisions such as drive and gun. Each of its three weight matrices is a grid, green where a weight adds and red where it takes away. Measured from the net's file and 200,000 recorded moments, the first grid is pale because its largest weight, on how close a drone is, sets the color scale; a band of hints and the friend's-call senses stay random because they were never on; and two decisions, squad and signal, were never trained. The middle grid has no shape, because hidden units have no order. The view needs a fairer scale, progress over rounds, and each round's change. (Figs. P3 and P4.)

!html(treadcore-net-pictures/form/pass2.html)

**For the engineer.** bc2 maps x, its 143 senses, to s, its 47 scores, through two layers of 64 units; the weight matrices W₁, W₂ and W₃ and their biases hold N = 9,216 + 4,160 + 3,055 = 16,431 numbers. Each layer starts uniform within ±b, where b = 1/√n and n is its number of inputs: 0.084 for W₁, and 0.125 for W₂ and W₃; such a start has a mean weight size of b/2. A weight's gradient is g = δ × x, where δ is the error at the unit it feeds and x is the sense it reads, so a sense zero in all 200,000 moments gives none: the hints keep a mean size of 0.041. W₂ learned: 0.186, three times its untrained 0.0625. The color scale runs to m = 31.83, the largest weight's size, while the median weight is 0.071 and 99% of weights lie under 2.32: a 99th-percentile scale would show them. (Figs. P5 and P6.)

!html(treadcore-net-pictures/form/pass3.html)

<!-- /form:passes -->

## I. The Training view

<!-- form:map1 -->

!html(treadcore-net-pictures/form/map1.html)

<!-- /form:map1 -->

![orrery's Training view](../reports/images/net-in-orrery/training.png)

Drawn by orrery at 1280 × 760 from the document `scripts/fleet-view.py`
printed, after the run rec2400 had ended. From the top:

1. **What is happening,** in a sentence.
2. **The round's three steps:** record, train on calber's GPU, judge in
   the census on columbia. The current one lights up.
3. **The fleet (left), a card a machine:**
   - its role;
   - CPU load against cores (and calber's GPU);
   - what it is doing now in words, with the command doing it.
4. **The three weight matrices (right),** small: inputs across, outputs
   down. Click one to enlarge it.
5. **The legend:** red takes away from a unit, green adds.
6. **The 47 scores by decision:**

   | Decision | Choices |
   | --- | --- |
   | drive | 10 |
   | gun | 9 |
   | lead | 3 |
   | mortar | 9 |
   | drone | 5 |
   | squad | 7 (untrained) |
   | signal | 4 (untrained) |

7. **Agreement with the scripted brain** on unseen matches, a bar per
   decision. The dark tick is bc1. The red tick is always choosing the
   commonest choice: a bar is only good well past its red tick.
8. **The census** against the official net map7: level.

<!-- form:s1 -->

!html(treadcore-net-pictures/form/s1.html)

<!-- /form:s1 -->

## II. Why the first matrix looks pale and striped

<!-- form:map2 -->

!html(treadcore-net-pictures/form/map2.html)

<!-- /form:map2 -->

![senses -> layer 1, enlarged](../reports/images/net-in-orrery/zoom0.png)

The 143 senses run across, the first layer's 64 units down. Each cell is
one weight: green pushes that unit up, red down.

<!-- form:s2 -->

!html(treadcore-net-pictures/form/s2.html)

<!-- /form:s2 -->

**A. Almost everything is pale because one weight sets the scale.**
- The scale runs to ±31.83, the matrix's largest weight.
- The median weight is 0.071, and 99% of weights are under 2.32.
- So a typical weight is drawn at about a twentieth of full strength.

<!-- form:g5 -->

!html(treadcore-net-pictures/form/g5.html)

<!-- /form:g5 -->

**B. The compass repeats every 11 columns** (left two thirds).
- The first 88 senses are 8 sectors × 11 channels, so a channel's pattern
  shows 8 times across.
- Channel 0, a hostile tank that way, carries the most weight of any
  channel (mean |w| 0.43). The net attends most to where the enemy is.

<!-- form:g6 -->

!html(treadcore-net-pictures/form/g6.html)

<!-- /form:g6 -->

**C. The hints are a pale band (columns 124 to 132) because they were
never on.**
- All 9 were zero in every recorded moment. A weight on a sense that is
  always zero gets no training signal, so it keeps its random starting
  value (between ±1/√143 = ±0.084).
- Measured: mean |w| 0.041, what an untouched start gives.
- The same holds for:
  - the friend's-call channel, the last column of each group of 11;
  - the six contact senses describing a call.
- Scripted matches make no calls.

<!-- form:g7 -->

!html(treadcore-net-pictures/form/g7.html)

<!-- /form:g7 -->

<!-- form:b2 -->

!html(treadcore-net-pictures/form/b2.html)

<!-- /form:b2 -->

**D. Column 92, the tank's speed, has the second-largest weight (23.1).**
Drive's commonest answer is stop, and speed tells stopped from moving.

<!-- form:g8 -->

!html(treadcore-net-pictures/form/g8.html)

<!-- /form:g8 -->

**E. Horizontal stripes are units that listen to many senses at once.**
Pale rows are units that barely listen.

<!-- form:g9 -->

!html(treadcore-net-pictures/form/g9.html)

<!-- /form:g9 -->

**F. Column 140, how close a drone is, has the largest weight in the net
(31.8).** It matches the gauntlet's G4: the clones dodge a strike drone
96 to 99% of the time, more often than the scripted brain (95.5%).

<!-- form:g10 -->

!html(treadcore-net-pictures/form/g10.html)

<!-- /form:g10 -->

<!-- form:b3 -->

!html(treadcore-net-pictures/form/b3.html)

<!-- /form:b3 -->

The orange cast is real: 59% of this matrix's weights are negative. That
is common with ReLU units, which many weights keep quiet until the right
senses are present.

<!-- form:g11 -->

!html(treadcore-net-pictures/form/g11.html)

<!-- /form:g11 -->

## III. Why the middle matrix looks like noise

<!-- form:map3 -->

!html(treadcore-net-pictures/form/map3.html)

<!-- /form:map3 -->

![layer 1 -> layer 2, enlarged](../reports/images/net-in-orrery/zoom1.png)

The hidden units have no natural order. Shuffle the 64 units, and the
matching rows and columns, and the net computes exactly the same thing.
So a hidden-to-hidden matrix has no meaningful shape: only rows or
columns that stand out mean anything.

<!-- form:s3 -->

!html(treadcore-net-pictures/form/s3.html)

<!-- /form:s3 -->

<!-- form:b4 -->

!html(treadcore-net-pictures/form/b4.html)

<!-- /form:b4 -->

It did learn: mean |w| 0.186, three times the 0.0625 of an untrained
layer of this size, and its largest weight is 6.50.

<!-- form:g12 -->

!html(treadcore-net-pictures/form/g12.html)

<!-- /form:g12 -->

## IV. Why the last matrix has quiet bands at the bottom

<!-- form:map4 -->

!html(treadcore-net-pictures/form/map4.html)

<!-- /form:map4 -->

![layer 2 -> scores, enlarged](../reports/images/net-in-orrery/zoom2.png)

**G. Drive and lead are the strongest rows** (mean |w| 0.24, 0.26).

<!-- form:s4 -->

!html(treadcore-net-pictures/form/s4.html)

<!-- /form:s4 -->

**H. Squad and signal (the bottom 11 rows) are faint, even noise:
untrained.** No label is recorded for them, so they keep their starting
weights: largest 0.12, under the starting bound of ±0.125. What the net
does with those two decisions today is random.

<!-- form:g13 -->

!html(treadcore-net-pictures/form/g13.html)

<!-- /form:g13 -->

**I. Vertical stripes are units many decisions use.** Units 18, 7, 0, 60
and 33 have the strongest outgoing weights.

<!-- form:g14 -->

!html(treadcore-net-pictures/form/g14.html)

<!-- /form:g14 -->

## V. The interface today

<!-- form:map5 -->

!html(treadcore-net-pictures/form/map5.html)

<!-- /form:map5 -->

![Lab: the fleet grove](../reports/images/net-in-orrery/lab.png)

Three views, chosen in the header or with Command-1 to 3. None of them
changes anything yet.

<!-- form:s5 -->

!html(treadcore-net-pictures/form/s5.html)

<!-- /form:s5 -->

<!-- form:b5 -->

!html(treadcore-net-pictures/form/b5.html)

<!-- /form:b5 -->

- **Lab: the real fleet, grove.** calber, columbia, nasser and
  saskatchewan, from `copal fleet state`. They say "off bus" because they
  have not been enrolled: no fleet agent runs on them.
- **Media:** the SD cards and images the machines were installed from.
- **Training:**
  - Refreshes every 5 s from one document (about 140 KB), which
    `scripts/fleet-view.py` prints in about 1.5 s: each machine over ssh,
    the newest recording run, the loop's state, the best net and its
    results.
  - Text is drawn a pixel bolder for legibility.
  - Clicking a matrix enlarges it, with labeled axes, a legend and the
    weight under the pointer.

<!-- form:g15 -->

!html(treadcore-net-pictures/form/g15.html)

<!-- /form:g15 -->

## VI. What it needs to show how training goes

<!-- form:map6 -->

!html(treadcore-net-pictures/form/map6.html)

<!-- /form:map6 -->

The view is a snapshot of one net. Analyzing training is seeing change.
In order of value:

1. **A color scale a few weights cannot wash out:** 99th-percentile
   scaling, clipped cells marked, a histogram of weight sizes.
2. **Progress over rounds:** loss per epoch, agreement per decision and
   the census with error bars, as lines, with the official net as a
   reference.
3. **What each round changed:** candidate minus best, per matrix.
4. **Which senses each decision listens to:** a 7 × 7 map of decisions by
   sense group.
5. **Where each decision goes wrong:** a confusion table per decision
   (the drive head's stop habit would be one bright column).
6. **Which inputs are alive:** a strip under the first matrix of how often
   each sense is non-zero, with dead senses and untrained decisions
   marked.
7. **Healthy units:** units never active or always active on held-out
   moments.
8. **The 110 scripted-brain weights as the trainer tunes them:** a curve
   per weight, the trials queued, the candidates waiting.
9. **The queue and its controls:** jobs by kind, machines' use over time,
   "stop adding" and "collect results and stop now" in operator posture.
10. **Names on hover:** "sector 3, hostile tank", not just "compass".
11. **Two nets side by side,** and a choice of round.
12. **Fast and slow refreshes apart:** machines every few seconds, the
    net when a round ends.

<!-- form:s6 -->

!html(treadcore-net-pictures/form/s6.html)

<!-- /form:s6 -->

## VII. Method

<!-- form:map7 -->

!html(treadcore-net-pictures/form/map7.html)

<!-- /form:map7 -->

The figures here come from three places:

- **The weights:** read from `nets/bc2.bin` (`Net::save`'s TCNET1 form:
  each layer's weights output-major, then its biases).
- **The senses:** mean, spread and share non-zero, from 200,000 samples
  of shard 9000060 of the run rec1200. The layout is from `senses.rs`
  (SECTORS × CHANNELS, BODY, NAV, CONTACTS, HINTS, SHELL, AIR).
- **The starting bounds:** Burn's default for a linear layer, ±1/√inputs.

<!-- form:s7 -->

!html(treadcore-net-pictures/form/s7.html)

<!-- /form:s7 -->

The pictures were drawn by orrery's `--frame` at ccb3ae2, with
`ORRERY_FRAME_ZOOM=N` for the enlargements.

<!-- form:g16 -->

!html(treadcore-net-pictures/form/g16.html)

<!-- /form:g16 -->

<!-- form:data -->

## Test Data and Simulations

Nothing was timed or run for this report: every figure is a reading. The weights were read from nets/bc2.bin, in Net::save's TCNET1 form, each layer's weights output-major and then its biases: for each matrix, its largest, median and 99th-percentile weights, the mean size of its weights by column, row or group, and its share of negative weights. The senses' mean, spread and share non-zero came from 200,000 samples of shard 9000060 of the run rec1200, laid out as senses.rs lays them. The starting bounds are Burn's default for a linear layer, ±1/√inputs. The pictures were drawn by orrery's --frame at ccb3ae2, with ORRERY_FRAME_ZOOM=N for the enlargements.

| Measurement | Value |
|---|---|
| numbers in the net | 16,431 |
| senses never non-zero in the sample | 24 of 143 |
| first matrix's weights | largest 31.83, median 0.071, 99% under 2.32 |
| hints' mean weight size, against a starting bound of ±0.084 | 0.041 |
| middle matrix's weights, against an untrained mean size of 0.0625 | mean size 0.186, largest 6.50 |
| squad and signal's largest weight, against a starting bound of ±0.125 | 0.12 |
| negative weights, first two layers | 59%, 60% |
| strike drone dodged in G4 | clones 96 to 99%, scripted brain 95.5% |

!html(treadcore-net-pictures/form/data.html)

Neither chart is a simulation, and the report ran no trial. Fig. T1 is a replay of the largest weights the report gives, and Fig. T2 a replay of its mean weight sizes, beside the 0.0625 of an untrained layer of the middle matrix's size. The figures computed rather than read are the starting bounds, ±1/√143 = ±0.084 for the first matrix and ±0.125 for a layer of 64 inputs, and the count of the net's numbers, 16,431, the sum of its three layers' weights and biases (Pass 3).

<!-- /form:data -->

