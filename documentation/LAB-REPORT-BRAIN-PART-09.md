# The Brain, Part 9 of 12: Every Run on the Fleet, Promotion Made Automatic, a Second Project on the Cards, and Ore That Makes the Shells

*Paul Richeson · Lab Report — IEEE Format · 28 October to 2 November 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Part 9 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 114 to 128, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

<!-- form:g1 -->

!html(treadcore-brain-9/form/g1.html)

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

!html(treadcore-brain-9/form/seal.html)

**TL;DR.** From 28 October to 2 November every training run moved onto the fleet, and promotion became automatic: grove/w0034, census +2.49 ± 0.94 and held out +2.67 and +3.17, passed 109 tests and nine families and was confirmed on all seven machines by 16:05. Beside it, crucible trained tank nets wholly on the GPUs at up to 581 million tank-steps a second, and game 6 made every shell from mined ore.

**Question.** How does a weight the fleet finds become treadcore's default on every machine without a person waiting?

**Summary.** orrery's queue took every make target as a run (census, parts, switches, roundrobin, spsa, tune, train, record and more); a tiny run of each kind found two faults, and the Makefile lost its 13 training targets. The first promotion, r0009 of gen62/best, stopped at a test: every strong candidate shot the near tank in range, not the wounded one a teammate was on, so Paul made it a scalar, focus_blend, default 0.5, which plays as before to the character. Auto mode then closed the cycle: r0019 promoted grove/w0034 (census +2.49 ± 0.94; held out +2.67 ± 0.27 and +3.17 ± 0.20; 109 tests; nine families) as dc3df01, moving seven defaults, confirmed on 7 of 7 machines and tagged brain-r0019. A pass that failed writing its ticker, a keeper that planned only when its queue ran low, and a build folder shared by two worktrees were found and fixed. whitewolf joined with a GTX 1080. crucible, one CUDA file of 543 lines, ran 581, 462 and 419 million tank-steps a second on three cards, 22% of FP32 peak, and sparring bots lifted its yardstick wins from 8.2% to 21.9% (3.4 errors); its ladder's first exam drew 2,048 of 2,048 duels, so a draw now costs. orrery was redrawn in brushed metal as five chapters. Then came eight bot styles, physical ranges, eight personas, escort gauntlets, and game 6: ore mined and smelted into shells, 36 in a ten-minute test.

!html(treadcore-brain-9/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later sections of the book and later reports changed much of what this part set. The first auto promotion was not whole: dc3df01 added weights.rs alone, so Tactics::default() kept the old numbers and main failed default_weights_are_todays_constants until d7e8c09 set them, and the pause was narrowed to two failures that share a failing test (*A Difficulty for Promotions*, 29 October 2026). Auto mode kept promoting, and 82 of the 87 promotions to 7 December ran unattended (*How to Use Orrery*, 7 December 2026); one, on 2 November, took focus_blend from 0.5 to 0.25, toward the near tank (458ea64, run r0133), where *Winning Scalars* (20 November 2026) found it loses both ways it is moved. By 5 November a passing promotion went first onto the line, orrery/accepted, not main (*Three Generations, Filmed*, 5 November 2026). The rotation was dormant from 30 October, holding only the transform (*The Double Report*, 1 November 2026), and was off by 13 November (*Old Decisions, Reopened*). Of r0019's seven defaults, castle_inside was set to 2 by decree on 30 October (*Too Many Shots*), w_pos_fortify fell from 6 in six steps to 0.025 (*Winning Scalars*), and dodge_clear reached r0014's 1.25 by another search on 2 December (*Read for Another Session*). The draw rule's result was never written: the draw stayed at −1, the world ladder stalled behind M0015, which drew 99.6% of its duels (*Outgrowing Yourself*, 6 November 2026), and GPU generations were then elected on the gauntlet (*One Rule, Two Machines*, 6 November 2026). The GPU arena on treadcore's rules began on the evening of 3 November as orrery's WORLD build (Section 138, 4 November, part 11). orrery's chapters grew to seven, with Fleet and Settings (*How to Use Orrery*). The wingman's five weights had names, not numbers, as defaults, which stopped a promotion until they were written as numbers (Section 149, 5 November, part 11), and named styles, the personas among them, are never adopted, carried or promoted (*A Stale Dial*, 1 November 2026). Game 6 grew the same evening into game 7's oil and workers and game 8's trade (Sections 129 and 130, part 10), and the game reached version 13 by 3 December (Section 165, part 12); halving ore_reach from 40 to 20 was the one scalar that won on 20 November, +0.43 ± 0.03 a seat (*Winning Scalars*), and was still not on main on 8 December.

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** Our robot tanks learn by playing the same games again and again on a room full of computers, and a contest says which small change made them better. In this part, every kind of practice becomes a job the computers share, and a button starts each one. When the contest finds a better tank, the computers now make it the new normal by themselves, after checks, and every computer gets the change. A test once stopped a better tank, because it shot the close enemy instead of the hurt one, so that choice became a dial. A second project trains tiny tank brains right inside the graphics cards. And in the game, shells now have to be made from ore that a squad digs up. (Figs. P1 and P2.)

!html(treadcore-brain-9/form/pass1.html)

**For everyone.** treadcore's brain is a set of weights, numbers that say how much each thing matters, and a census judges a change by playing whole matches on the fleet, the house's machines. This part moves everything onto that fleet. orrery, the console, turns every old make target into a run: a census, a search, a training job, each a queue entry that any free machine takes. Then promotion: a candidate that beats the defaults on its census and on two held-out reads, and holds every scenario family, is written into the code on a branch, tested, and pushed to main by auto mode; every machine then reports the values it built. The first, grove/w0034, became the defaults at 14:28 on 28 October and was confirmed on all seven machines. Alongside, crucible trains nets on the GPUs, the window is redrawn in brushed metal as five chapters, and game 6 makes shells from mined ore. (Figs. P3 and P4.)

!html(treadcore-brain-9/form/pass2.html)

**For the engineer.** A census reads m ± e, m the mean paired difference a seat and e its error; a candidate counts at z = m / e > 2, and is promoted only if both held-out reads of 400 seeds also clear 2 and every family holds. The focus-fire choice scores S′ = S + (2b − 1) × (T − N), with S the tactician's score, b focus_blend, T the team terms and N the near terms: at b = 0.5 nothing is added. SPSA steps in log space with gains a / (k + 1)^0.602 and c / k^0.101 at step k. crucible's 32-32-32-3 net costs 2 × (32 × 32 + 32 × 32 + 32 × 3) = 4,288 operations a tank-step: 581 million a second is 2.5 TFLOP/s. A champion becomes milestone M(n+1) only when (W − L) ÷ e > 2 against M(n), W and L its shares of wins and losses. (Figs. P5 and P6.)

!html(treadcore-brain-9/form/pass3.html)

<!-- /form:passes -->

## 114. Every make target a run of the fleet, 28 October

<!-- form:map1 -->

!html(treadcore-brain-9/form/map1.html)

<!-- /form:map1 -->

Step 3 of the move to orrery (LR 112). *[Correction, 8 December 2026: LR N is the book's Section N. This part holds Sections 114 to 128; the others it cites are in part 5 (Section 86, 24 to 26 October) and part 8 (Sections 110, 112 and 113, 28 October).]* A **run** is what a person asks
for:

    fleet-queue.py Q new KIND key=value ...      # or a button, LR 115

It is written to `Q/runs/RID.json`. orrery's plan for treadcore
(`tools/plans/treadcore.py`) turns it into jobs at the next top-up, and
keeps its state and results in `plan/runs/RID/`.

<!-- form:s1 -->

!html(treadcore-brain-9/form/s1.html)

<!-- /form:s1 -->

### A. The kinds

| Kind | Was | How it runs on the fleet |
| --- | --- | --- |
| census | `make census` | one census, trial against base (`trial=`, `base=`: a file or the text; `@best` is the search's newest best), on one machine with every core |
| parts, switches, roundrobin | `make parts`, `make switches`, `make roundrobin` | the censuses the script lists with `LIST=1` (new: name, trial, base), a job each, on whichever machine is free; a table when all are back |
| spsa | `make spsa` | `spsa.sh`'s rule (log space, a step a census of plus against minus, gains a/(k+1)^0.602 and c/k^0.101, each step capped and bounded), a step at a time |
| tune | `make tune` | `tune.sh`'s (1 + lambda) evolution strategy; a generation's children side by side, the best replacing the parent only by beating it |
| train, gauntlet, clips, school | the same make targets | the learning harness (`learn::harness::train` in the census binary), one job, on one host (`host=`); `start=`/`check=` nets are sent with it |
| record | `scripts/fleet-record.sh` | a shard a job (`RECORD=`), delivered to the store with its sha256 checked at both ends (fleet-queue's `deliver`) |
| families | `make families` | every candidate's families read again (LR 112 runs them by themselves) |
| promote | (by hand) | LR 116 |
| (standing) | `make converge`, `make ledger` | the queue's weight search (LR 110, 113) and its sync |

<!-- form:s2 -->

!html(treadcore-brain-9/form/s2.html)

<!-- /form:s2 -->

The list of what to measure stays in treadcore. `LIST=1` in `parts.sh`,
`switches.sh` and `roundrobin.sh` prints their censuses and plays none.
The rules of spsa and tune are carried over as they are, so their
results read as before.

<!-- form:g2 -->

!html(treadcore-brain-9/form/g2.html)

<!-- /form:g2 -->

<!-- form:b1 -->

!html(treadcore-brain-9/form/b1.html)

<!-- /form:b1 -->

**One difference:** tune's children now play side by side, and the best
of a generation replaces the parent. `tune.sh` played them one after
another, a better child replacing the parent at once.

<!-- form:g3 -->

!html(treadcore-brain-9/form/g3.html)

<!-- /form:g3 -->

### B. Priority, canceling

- **What a person asks for goes first.** A run's jobs carry
  `"priority": "high"`, and the keeper files them ahead of the standing
  trials.
- **A run is planned at once.** The keeper tops up when `runs/` changes,
  not only at its low-water mark.
- **Runs advance by themselves.** A run reads its finished censuses and
  writes its table whether or not a machine has built the newest commit
  yet. Only a new job waits for its machine's build.
- **`cancel RID`** takes a run's queued jobs off the queue; jobs already
  running finish.

<!-- form:s3 -->

!html(treadcore-brain-9/form/s3.html)

<!-- /form:s3 -->

### C. The test: a run of each kind, tiny

28 October, about 10:00 to 10:20, on grove. Sizes: 1 to 4 seeds of 60 to
120 s, to show the machinery, not to measure.

<!-- form:s4 -->

!html(treadcore-brain-9/form/s4.html)

<!-- /form:s4 -->

| Run | Result |
| --- | --- |
| r0001 census, `castle_inside = 8`, 4 seeds of 120 s, every map | +0.18 ± 0.12 (calber) |
| r0002 parts `-duck w_front=0`, 2 seeds of 60 s, naval | duck off −1.05 ± 0.13 (outside); w_front 0: +0.00 ± 0.00 |
| r0003 switches `cycle` | +0.00 ± 0.00 |
| r0004 spsa, 1 step of 2 seeds | step 1: d +0.01 ± 0.35; θ dodge_horizon 2.0099, dodge_margin 0.7961, dodge_clear 2.5124 |
| r0005 tune, 1 generation of 2, 1 seed | the parent read (0.00, the defaults against themselves); its two children played next |
| r0006 gauntlet, 5 runs | `gauntlet.tsv` for every milestone net |
| r0007 record, 2 shards of 1 seed of 60 s | shard 9900000: 2,812,816 bytes delivered to calber, sha256 3172c40f… checked at both ends |
| r0008 roundrobin, the defaults and castle | its two censuses queued |

Each run's table, steps or children are in `plan/runs/RID/`.

<!-- form:g4 -->

!html(treadcore-brain-9/form/g4.html)

<!-- /form:g4 -->

**Two faults, found by the test and fixed:**
1. **A run's state was saved before the keeper had its jobs.** A planner
   error later in the same top-up would leave the run marked running with
   no jobs. Run state is now written when the top-up succeeds.
2. **Runs waited for every machine's build of the newest commit,**
   because of a guard at the top of `run_jobs`. Only new jobs wait now.

<!-- form:g5 -->

!html(treadcore-brain-9/form/g5.html)

<!-- /form:g5 -->

### D. Also

- **An accidental run, stopped.** While `LIST=1` was being tested, an
  edit to `switches.sh` failed to apply, so the test loop ran the real
  `switches.sh` on the Mac. It was stopped within two minutes. Its two
  folders (one switch begun each, `forget`) were removed, and nothing was
  pooled from them.
- **Trial titles** end at a whole weight with "+N more" (`short_moved`).

<!-- form:s5 -->

!html(treadcore-brain-9/form/s5.html)

<!-- /form:s5 -->

## 115. Everything a button: the Training view's pages, and Sessions, 28 October

<!-- form:map2 -->

!html(treadcore-brain-9/form/map2.html)

<!-- /form:map2 -->

Step 4. Paul asked for several things:
- every activity available from an interface button;
- the mouse to show more detail on a matrix's cell;
- a slim bar of the newest coefficient to change;
- leaderboards of "Found Improvement", by variable and by machine;
- text subshells in a grid, resumable in tmux or screen, starting with
  copal-tm, "in a tiny font so they fit, like 8 pt."

<!-- form:s6 -->

!html(treadcore-brain-9/form/s6.html)

<!-- /form:s6 -->

On the first version he said: "The scrolling marquee is too much ...
let's try to get your text to fit. Add more screens or a dropdown ... the
progress bars, I'm a bit confused what they do: are they CPU meters?"

<!-- form:s7 -->

!html(treadcore-brain-9/form/s7.html)

<!-- /form:s7 -->

### A. The Training view, in pages

The band stays on top:
- the headline;
- the queue's bar, now with a key: jobs done, running, queued, failed;
- the last finished job;
- the last sync;
- the operator's buttons: Stop adding or Resume adding, Collect results
  and stop now, Sync now, and Shut the fleet down, which takes two
  presses.

<!-- form:s8 -->

!html(treadcore-brain-9/form/s8.html)

<!-- /form:s8 -->

Under the band is **one line: the newest change**, not a marquee. It
gives the coefficient, its new value, its offset from the default, the
census's difference, and the machine that read it. FOUND IMPROVEMENT is
lit when the census was past two errors with no map below.

<!-- form:g6 -->

!html(treadcore-brain-9/form/g6.html)

<!-- /form:g6 -->

Then four pages:

<!-- form:g7 -->

!html(treadcore-brain-9/form/g7.html)

<!-- /form:g7 -->

| Page | What it holds |
| --- | --- |
| Fleet (the default) | a row a machine, two lines: CPU (the load average against its cores, amber past 90%), GPU (the card's use), each bar labeled, and what it runs for the queue; a key line says what the bars mean |
| Runs | a button a kind of run with what it does (operator), and every run with its state; Cancel on a live run, Approve on a prepared promotion |
| Found | Found Improvement by variable (how often a variable was in an improvement), by machine (improvements found of censuses read), and the newest changes in columns |
| Net | the net's matrices, its heads, its agreement and census (as before); pointing at a cell reads its weight and what its row and column are, without enlarging |

**Where it was checked.** Review frames at 1280 × 760 (`--frame-view
training`, `ORRERY_FRAME_PAGE=N`) were read for overflow. Every page
fits.

<!-- form:g8 -->

!html(treadcore-brain-9/form/g8.html)

<!-- /form:g8 -->

**What the frames found:** this Mac's CPU read "200.6 of 8 cores busy".
That was true. The Mac's load average was 236 while orrery and treadcore
built in release beside its census; five minutes on, it was 95.

<!-- form:g9 -->

!html(treadcore-brain-9/form/g9.html)

<!-- /form:g9 -->

<!-- form:b2 -->

!html(treadcore-brain-9/form/b2.html)

<!-- /form:b2 -->

**Where the ticker comes from.** The planner writes
`plan/ticker.jsonl`, a line a finished census: each variable it moved,
the value, the offset from the default, d ± se, the machine (from the
census's `run.env`), and whether it was an improvement. Promotions and
the steps of spsa and tune write lines too. The view reads the last 40,
and counts the leaderboards from the whole file.

<!-- form:g10 -->

!html(treadcore-brain-9/form/g10.html)

<!-- /form:g10 -->

### B. Sessions (Command-4)

`src/sessions.rs`:
- **A tile a machine:** the fleet's static list and this Mac.
- **Each tile is a session named `orrery` on its machine,** in tmux, or
  in screen where there is no tmux (boburner). It is started with
  `copal-tm` where the machine has it (the three Alpine machines), and a
  login shell after.
- **The multiplexer draws, not orrery.** Every 0.9 s the worker fetches
  the screen (`tmux capture-pane -p`, or `screen ... hardcopy`), and
  sends what is typed into the focused tile (`send-keys -l`, named keys,
  Control letters). One ssh connection a machine is kept open
  (ControlMaster), so the polling is cheap.
- **A full-screen program draws correctly** (copal-tm's monitor, top, an
  editor), because tmux is the terminal emulator.
- **Tiles are resized to fit,** and Enlarge gives one tile the whole body.
- **The text is 6×10** (font.rs `F6X10`, about 8 point), from the X.Org
  misc-fixed `6x10.pcf.gz` on a Copal node, padded to the table's 20
  rows. Its ← and —, which 6×10 lacks, were drawn by hand.
- **Sessions outlive orrery.** Any terminal joins one with
  `ssh -t user@HOST tmux attach -t orrery`.

<!-- form:s9 -->

!html(treadcore-brain-9/form/s9.html)

<!-- /form:s9 -->

**Checked** by a review frame (`--frame-view sessions`, which joins the
sessions and waits): six tiles, readable. copal-tm on saskatchewan,
columbia and nasser showed the queue's census processes. calber,
boburner and the Mac showed shells.

<!-- form:g11 -->

!html(treadcore-brain-9/form/g11.html)

<!-- /form:g11 -->

### C. Also

- **`--queue DIR`** sets both what the Training view reads and what its
  buttons run.
- **`fleet-queue.py`** has the commands `new`, `runs`, `cancel`,
  `approve`, `sync` and `shutdown-now`.

<!-- form:s10 -->

!html(treadcore-brain-9/form/s10.html)

<!-- /form:s10 -->

## 116. Promotion, and the Makefile without training, 28 October

<!-- form:map3 -->

!html(treadcore-brain-9/form/map3.html)

<!-- /form:map3 -->

Steps 5 and 6. Paul chose: "Prepare, you approve."

<!-- form:s11 -->

!html(treadcore-brain-9/form/s11.html)

<!-- /form:s11 -->

### A. Promotion

1. **`scripts/set-defaults.py FILE`** (treadcore) writes a weights file's
   numbers into the `weights!` table of `weights.rs`.
   - `--check` prints the changes and writes nothing.
   - A name the table does not have is an error, and nothing is written.
2. **A `promote` run** (orrery; `candidate=NAME`, or `@strongest`)
   prepares it on this Mac, the one machine with push rights:
   1. a worktree on a new branch `promote/QUEUE-RID` from `origin/main`;
   2. the defaults written;
   3. the brain's tests run;
   4. the families run;
   5. a commit whose message carries the evidence;
   6. the branch pushed.
   
   A test or a family that fails stops it, with nothing committed. The
   run is then **prepared**.
3. **Approve** (the button on the Runs page, or `approve RID`) pushes the
   prepared commit to `origin/main` as a fast-forward. If main has moved,
   the push is refused and the promotion must be asked again. Approval
   also queues every candidate's families again. The fleet builds the
   new commit at its next top-up, and the search reads from the new
   defaults from then on (LR 113 B).

<!-- form:s12 -->

!html(treadcore-brain-9/form/s12.html)

<!-- /form:s12 -->

**Which candidate.** `@strongest` is the candidate with the best mean of
its two held-out reads among those that hold every family. `evidence`
lists all of them:

<!-- form:g12 -->

!html(treadcore-brain-9/form/g12.html)

<!-- /form:g12 -->

<!-- form:b3 -->

!html(treadcore-brain-9/form/b3.html)

<!-- /form:b3 -->

| Candidate | Held out (400 seeds each) | Families |
| --- | --- | --- |
| 20261026-181011/gen62/best | +2.55 ± 0.28, +2.53 ± 0.29 | hold |
| 20261026-181011/gen64/best | +2.40, +2.32 | hold |
| 20261026-181011/gen58/best | +2.55, +2.00 | hold |
| 20261026-181011/gen53/best | +2.20, +2.20 | hold |

The first promotion, r0009, was asked for at 10:12 and began at 10:19.
It prepares **gen62/best** (census +1.93 ± 0.81) on `promote/grove-r0009`:

<!-- form:g13 -->

!html(treadcore-brain-9/form/g13.html)

<!-- /form:g13 -->

| Weight | Default now | gen62/best |
| --- | ---: | ---: |
| w_near | 1.0 | 2.0 |
| w_in_range | 0.7 | 1.4 |
| kite_in | 9.0 | 4.5 |
| dodge_horizon | 2.0 | 1.14366 |
| castle_inside | 4.0 | 6.72675 |
| longshot_every | 5.0 | 2.5 |

Its verdict is in section D. It reaches main only with Paul's Approve.

<!-- form:g14 -->

!html(treadcore-brain-9/form/g14.html)

<!-- /form:g14 -->

### B. The Makefile

**Removed:** the 13 training and measurement targets (`census`,
`converge`, `ledger`, `spsa`, `tune`, `parts`, `switches`, `roundrobin`,
`train`, `school`, `gauntlet`, `clips`, `families`), their help lines,
and their `.PHONY` names.

<!-- form:s13 -->

!html(treadcore-brain-9/form/s13.html)

<!-- /form:s13 -->

**In their place,** one help paragraph points at orrery. `make census`
now says "No rule to make target".

<!-- form:g15 -->

!html(treadcore-brain-9/form/g15.html)

<!-- /form:g15 -->

**The scripts stay,** and their usage lines name them directly:
`scripts/census.sh` plays one census on this machine, and `make scenario`
stays as a development tool.

<!-- form:g16 -->

!html(treadcore-brain-9/form/g16.html)

<!-- /form:g16 -->

**The documents now point at orrery:**
- CENSUS.md sections 2, 4 (and its resume prompt) and 4a;
- PROCESS.md sections 7 to 9;
- CLAUDE.md.

<!-- form:g17 -->

!html(treadcore-brain-9/form/g17.html)

<!-- /form:g17 -->

### C. Next

1. Test orrery in fleet management mode (Paul).
2. The user guide (Paul's request of 28 October).

<!-- form:s14 -->

!html(treadcore-brain-9/form/s14.html)

<!-- /form:s14 -->

### D. The first promotion stopped at a test

r0009 (gen62/best) failed at the brain's tests, and nothing was committed
or pushed. That is the guard working. Two findings:

<!-- form:s15 -->

!html(treadcore-brain-9/form/s15.html)

<!-- /form:s15 -->

**1. The defaults were in two places.** `default_weights_are_todays_constants`
holds the `weights!` table to `Tactics::default()` (tactics.rs), whose
numbers are written out by hand (`kite_in` as `DIRECT_RANGE - 1.0`).
`set-defaults.py` now writes a changed weight into `Tactics::default()`
too, where a field has its name (an integer field stays an integer).

<!-- form:g18 -->

!html(treadcore-brain-9/form/g18.html)

<!-- /form:g18 -->

**2. A designed behavior changes with every strong candidate.**
`focus_fire_picks_the_wounded_tank_a_teammate_is_on` places a tank among
two enemies:
- a fresh tank 6 tiles away;
- a wounded tank (armor 40, one shot from dying) 14 tiles away, which a
  teammate is already shooting.

<!-- form:g19 -->

!html(treadcore-brain-9/form/g19.html)

<!-- /form:g19 -->

<!-- form:b4 -->

!html(treadcore-brain-9/form/b4.html)

<!-- /form:b4 -->

Today's defaults pick the wounded one, which is focus fire. Tried in a
scratch worktree:
- **gen62/best** (held out +2.54) picks the near one, p1 at 3.93: "6 out,
  1 on it, in range, a threat". Its `w_near` is 2 and its `w_in_range`
  1.4.
- **gen58/best-less-w_near** (`w_near` at its default, held out +2.08)
  picks the near one too: `w_in_range` 1.4 alone tips it.
- **All 30 candidates with `w_near` 2 or `w_in_range` 1.4** (every one
  past +2.10 held out) do the same.

<!-- form:g20 -->

!html(treadcore-brain-9/form/g20.html)

<!-- /form:g20 -->

The census says shooting the near tank in range plays better, by about
+2.5 a seat; the test says focus fire is the design. **Which is Paul's
call:**
- accept the new behavior, and change the test to the situation in
  which focus fire should still win;
- or keep focus fire as it is, and hold those two weights at their
  defaults (most of the gain goes).

<!-- form:g21 -->

!html(treadcore-brain-9/form/g21.html)

<!-- /form:g21 -->

Until he says, nothing is promoted.

<!-- form:g22 -->

!html(treadcore-brain-9/form/g22.html)

<!-- /form:g22 -->

## 117. Focus fire or the near tank: a scalar, 28 October

<!-- form:map4 -->

!html(treadcore-brain-9/form/map4.html)

<!-- /form:map4 -->

Paul's answer to LR 116 D: "Make it a scalar." That follows his rule:
either/or is a weight that blends the two, defaulting to his preference,
plus a Caps switch, and the census finds the value.

<!-- form:s16 -->

!html(treadcore-brain-9/form/s16.html)

<!-- /form:s16 -->

### A. The weight

**`focus_blend`** (weights.rs, default 0.5) chooses between:
- **0:** the near tank in range;
- **1:** the wounded one a teammate is on.

<!-- form:s17 -->

!html(treadcore-brain-9/form/s17.html)

<!-- /form:s17 -->

It is on behind the Caps switch **`FOCUS_BLEND`** (bit 21, on; off holds
the blend at 0.5).

<!-- form:g23 -->

!html(treadcore-brain-9/form/g23.html)

<!-- /form:g23 -->

**In the tactician's `rate()`** (tactics.rs), today's score is kept as it
was accumulated, and to it is added

    (2 · focus_blend − 1) · (team − near)

where:
- **team** is the wounded term, the one-shot term, and the focus and
  overkill terms (a teammate on the target);
- **near** is the distance term and the in-range term.

<!-- form:g24 -->

!html(treadcore-brain-9/form/g24.html)

<!-- /form:g24 -->

<!-- form:b5 -->

!html(treadcore-brain-9/form/b5.html)

<!-- /form:b5 -->

At 1 the team's terms count double and the near terms nothing; at 0 the
reverse. **At 0.5 the addition is skipped** (`lean == 0`), so the
default scores as before, bit for bit.

<!-- form:g25 -->

!html(treadcore-brain-9/form/g25.html)

<!-- /form:g25 -->

**`focus_fire_picks_the_wounded_tank_a_teammate_is_on`** now holds the
two ends:
- focus_blend 1 picks the wounded tank;
- focus_blend 0 picks the near one;
- both on today's weights and on the search's (`w_near` 2,
  `w_in_range` 1.4).

<!-- form:g26 -->

!html(treadcore-brain-9/form/g26.html)

<!-- /form:g26 -->

The default's choice is the census's to set.

<!-- form:g27 -->

!html(treadcore-brain-9/form/g27.html)

<!-- /form:g27 -->

### B. The rule before the run

1. At the default the brain plays as before: a census of the defaults on
   the new code matches the old code's, to the character.
2. The fleet's search reads `focus_blend` at its half and double (0.25,
   1.0) by itself, as it does every weight. A value becomes a candidate
   only by the usual rule: past two errors, both held-out reads, the
   families. A promotion is Paul's, by Approve.

<!-- form:s18 -->

!html(treadcore-brain-9/form/s18.html)

<!-- /form:s18 -->

### C. (1), and a fault found on the way

**The first comparison differed:** per-seed scores 4.29 against 5.39.
Bisecting each part of the change in a scratch worktree, every part
played identically (the table line, the field and its mapping, the Caps
line, the scoring), and so did a fresh build of the real tree:

<!-- form:s19 -->

!html(treadcore-brain-9/form/s19.html)

<!-- /form:s19 -->

    old binary twice                     identical
    the real tree, a fresh target folder identical to the old binary   <- (1) holds

**The "new" binary of the first comparison was not the real tree.**
- The scratch promotion worktree (gen62/best's defaults written in) and
  the real tree were built into one `CARGO_TARGET_DIR`.
- The test binary's file name is the same in both, so the scratch build
  overwrote it.
- Cargo, holding a separate fingerprint for each worktree, still called
  the real tree's build fresh.

<!-- form:g28 -->

!html(treadcore-brain-9/form/g28.html)

<!-- /form:g28 -->

**The same hazard is on the fleet.**
- Every census job ran `scripts/census.sh`, which rebuilds with cargo,
  in the commit's worktree, into the one `~/fleet/target` a machine
  keeps.
- On a machine that has built two commits there, a job for the older
  commit could be handed the newer commit's binary.
- **No result so far is affected:** the brain's source is the same in
  every commit the fleet has built (8e5df88 to 49f2f3b).

<!-- form:g29 -->

!html(treadcore-brain-9/form/g29.html)

<!-- /form:g29 -->

<!-- form:b6 -->

!html(treadcore-brain-9/form/b6.html)

<!-- /form:b6 -->

**Fixed:**
- **`CENSUS_BIN=`** (census.sh) copies a binary already built for the
  tree, with no cargo. orrery's census, held-out and judge jobs pass
  `$C/census-bin`, the binary the machine built for that commit at its
  prepare job. The families already used it.
- **A promotion** builds into its own worktree's `target/`.
- **Jobs planned before this commit** still rebuild. They play the old
  or the new binary, and at the defaults those play the same, by (1).

<!-- form:g30 -->

!html(treadcore-brain-9/form/g30.html)

<!-- /form:g30 -->

### D. Next

The fleet builds the commit at its next top-ups. The families of its
defaults run by themselves (`defaults@SHORT`), and the search adds
`focus_blend`'s half and double to its screen. Promotion waits for the
census.

<!-- form:s20 -->

!html(treadcore-brain-9/form/s20.html)

<!-- /form:s20 -->

## 118. Auto mode: the cycle closes itself, 28 October

<!-- form:map5 -->

!html(treadcore-brain-9/form/map5.html)

<!-- /form:map5 -->

Paul, on reading the first full-size spsa and tune runs: "Queue the
held-out reads for both. Can we have this system auto-incorporate the
results? Accept them, incorporate them, sync them ... Candidates should
self-promote, unless we are not in AUTO mode. We should be in auto
mode." And, while it was being built: "I want to see some sort of
confirmation that each confirmation candidate shows that the values
propagated to all computers in the lab, in the fleet." Before that, on the
candidate flags: "I'm going to always accept them. Just make them
visible, so I can see progress."

<!-- form:s21 -->

!html(treadcore-brain-9/form/s21.html)

<!-- /form:s21 -->

### A. The two runs (r0014, r0015)

Both asked 11:02 as tests of the full-size runs, finished 13:38 on
commit 92972b7 (the brain's source unchanged since). Neither clears two
errors.

<!-- form:s22 -->

!html(treadcore-brain-9/form/s22.html)

<!-- /form:s22 -->

**r0014, spsa** on the dodge (8 steps of 12 seeds, naval.map). Each step
is a paired difference f(+) − f(−):

<!-- form:g31 -->

!html(treadcore-brain-9/form/g31.html)

<!-- /form:g31 -->

    k   d       se     host           dodge_horizon  dodge_margin  dodge_clear
    1   +0.18   0.85   boburner       1.83           0.87          2.29
    2   -0.16   1.33   nasser         1.71           0.93          2.14
    3   +0.36   2.73   calber         1.50           1.07          2.44
    4   +0.38   2.00   saskatchewan   1.33           1.21          2.15
    5   -0.76   1.14   mac            1.67           0.96          1.71
    6   -1.04   1.30   saskatchewan   1.25           0.72          2.29
    7   -1.43   2.34   mac            1.00           0.49          1.58
    8   -3.84   2.51   mac            1.65           0.82          1.25

From the defaults (2.0, 0.8, 2.5) to 1.65, 0.82, 1.25. `dodge_clear`
stopped at its bound, half its start. The largest step is 1.5 errors.
A hint that the dodge runs too far, not a finding.

<!-- form:g32 -->

!html(treadcore-brain-9/form/g32.html)

<!-- /form:g32 -->

<!-- form:b7 -->

!html(treadcore-brain-9/form/b7.html)

<!-- /form:b7 -->

**r0015, tune** on fifteen target, odds and stand weights (5
generations of 4 children, 2 seeds each). The best: +2.52 ± 2.47 over
the defaults, 1.0 error, picked as the best of noisy reads. It moves the
way every strong candidate has (LR 116 D): `w_near` 1.0 → 1.35,
`w_in_range` 0.7 → 1.16, `w_focus` 0.5 → 0.38, `w_overkill` 0.6 → 0.98,
`w_threat` 0.6 → 0.40, `press_odds` 2.0 → 1.64, `c_boat` 5.0 → 2.64.

<!-- form:g33 -->

!html(treadcore-brain-9/form/g33.html)

<!-- /form:g33 -->

By ROADMAP goal 4 each must beat the defaults on seeds the search never
used. Both are now adopted (B) for exactly that.

<!-- form:g34 -->

!html(treadcore-brain-9/form/g34.html)

<!-- /form:g34 -->

### B. The cycle (orrery `tools/plans/treadcore.py`)

1. **Adopt.** A finished spsa or tune run's result (`theta.weights`,
   `best.weights`) becomes a trial of the queue: its census and its two
   held-out reads queued together, not one after the other (a search
   already chose it). By hand: `treadcore.py Q adopt FILE WHAT`.
2. **Current.** Every census records its `COMMIT` (`run.env`). A
   candidate is *current* when its census and both reads ran on commits
   whose defaults are today's (`same_defaults`, number by number).
3. **Auto promotion.** The strongest current candidate whose families
   hold is asked as a promotion run (`by: auto`):
   - one at a time;
   - each candidate tried once;
   - two failures in a row pause auto mode with a flag.
4. **Auto approval.** A promotion whose tests and full families pass on
   its branch is pushed to main by the planner (a fast-forward). The
   commit is read again, so the same pass asks every machine to build it.
5. **Propagation.** Every machine's build now brings back the defaults it
   compiled (`defaults.toml`, before only the census host's). Each
   approved promotion is checked machine by machine against the values
   it changed:
   - `confirmed at SHORT`;
   - `building SHORT`;
   - `differs at SHORT: names`;
   - `build failed`.

   Confirmed on all, it is a progress record. A difference or failure is
   a flag.
6. **Again.** Every candidate's families are read again on the new
   defaults. The search's history counts only censuses on them.

<!-- form:s23 -->

!html(treadcore-brain-9/form/s23.html)

<!-- /form:s23 -->

**Auto mode** is `"auto"` in the queue's `config.json`, on unless
`false`:
- `fleet-queue.py Q auto on|off`;
- a button on the Candidates page.

<!-- form:g35 -->

!html(treadcore-brain-9/form/g35.html)

<!-- /form:g35 -->

With it off, promotion waits for a person, and so does Approve.

<!-- form:g36 -->

!html(treadcore-brain-9/form/g36.html)

<!-- /form:g36 -->

<!-- form:b8 -->

!html(treadcore-brain-9/form/b8.html)

<!-- /form:b8 -->

**Flags and progress.** A candidate, a run finished, a promotion asked,
approved or confirmed is *progress*. Progress needs no answer and is
not brought to the agent's hook. A *flag* asks a person:
- a run failed;
- a family under its floor;
- a machine lost;
- the breaker;
- push refused;
- auto mode paused;
- a machine whose build differs.

<!-- form:g37 -->

!html(treadcore-brain-9/form/g37.html)

<!-- /form:g37 -->

**The window.** The Candidates tab counts candidates. Its page shows:
- auto mode and its switch;
- the last three promotions, each with every machine's state (`ok`,
  `..`, `!!`);
- every candidate with its two held-out reads.

<!-- form:g38 -->

!html(treadcore-brain-9/form/g38.html)

<!-- /form:g38 -->

### C. What happens when Orrery closes

The keeper is its own process: its parent is launchd, and it was started
apart from the window. Closing Orrery stops none of it:
- the jobs;
- a sync every 30 minutes;
- the plans and auto mode.

<!-- form:s24 -->

!html(treadcore-brain-9/form/s24.html)

<!-- /form:s24 -->

The window only reads `status` and sends its buttons' commands.

<!-- form:g39 -->

!html(treadcore-brain-9/form/g39.html)

<!-- /form:g39 -->

### D. The first pass

At 14:14 the planner, on this code, asked **r0019** to promote
**grove/w0034**:
- census +2.49 ± 0.94;
- held out +2.67 ± 0.27 and +3.17 ± 0.20;
- families hold.

<!-- form:s25 -->

!html(treadcore-brain-9/form/s25.html)

<!-- /form:s25 -->

It moves seven defaults: `w_near` 1.0 → 2.0, `w_in_range` 0.7 → 1.4,
`kite_in` 9.0 → 4.5, `w_pos_fortify` 3.0 → 6.0, `dodge_horizon` 2.0 →
1.08, `castle_inside` 4 → 8, `longshot_every` 5.0 → 2.5.

<!-- form:g40 -->

!html(treadcore-brain-9/form/g40.html)

<!-- /form:g40 -->

<!-- form:b9 -->

!html(treadcore-brain-9/form/b9.html)

<!-- /form:b9 -->

Its tests and families run on a branch on the Mac. Every machine has
the newest commit's build queued (9c9abc1). r0014 and r0015 are adopted
at the pass after the census host's build of it brings back today's
defaults.

<!-- form:g41 -->

!html(treadcore-brain-9/form/g41.html)

<!-- /form:g41 -->

### E. Next

- The promotion's tests (the focus-fire test, LR 117, holds both ends on
  the search's weights) and families decide r0019.
- Then the propagation check reads each machine's build.

<!-- form:s26 -->

!html(treadcore-brain-9/form/s26.html)

<!-- /form:s26 -->

## 119. The first auto promotion, the rotation, and a pass that failed, 28 October

<!-- form:map6 -->

!html(treadcore-brain-9/form/map6.html)

<!-- /form:map6 -->

<!-- form:s27 -->

!html(treadcore-brain-9/form/s27.html)

<!-- /form:s27 -->

### A. grove/w0034 is the defaults (r0019)

The promotion asked by auto mode at 14:14 ran on the Mac in 66 s.
- **The brain's tests:** 109 passed, 0 failed. That includes the
  focus-fire test, which since LR 117 holds both ends of `focus_blend`.
  It stopped r0009, and w0034 moves `w_near` and `w_in_range` to double.
- **Every family held** (`every_family_holds_its_floor`):

      a-duel-in-the-open               83.5% +/- 1.9%   floor 55%
      a-naval-start-by-a-bare-islet   100.0%            floor 95%
      a-raid-on-a-guarded-base         81.5% +/- 1.9%   floor 75%
      a-raid-on-the-held-ground       100.0%            floor 95%
      a-rolling-tank-under-a-shell     99.8% +/- 0.1%   floor 99%
      a-rolling-tank-under-two-shells  99.3% +/- 0.3%   floor 99%
      a-standing-tank-under-a-shell   100.0%            floor 99%
      a-standing-tank-under-two-shells 99.7% +/- 0.2%   floor 99%
      a-tank-under-a-ready-gun         82.4% +/- 1.2%   floor 80%

<!-- form:s28 -->

!html(treadcore-brain-9/form/s28.html)

<!-- /form:s28 -->

Auto mode pushed it to main as **dc3df01**. The new defaults:

| Weight | Was | Now |
| --- | --- | --- |
| `w_near` | 1.0 | 2.0 |
| `w_in_range` | 0.7 | 1.4 |
| `kite_in` | 9 | 4.5 |
| `w_pos_fortify` | 3 | 6 |
| `dodge_horizon` | 2.0 | 1.083 |
| `castle_inside` | 4 | 8 |
| `longshot_every` | 5 | 2.5 |

Its evidence: census +2.49 ± 0.94; held out +2.67 ± 0.27 and
+3.17 ± 0.20 (400 seeds each). Every machine has a build of dc3df01
queued, and the propagation check (LR 118 B 5) reads each one's
defaults when it is done.

<!-- form:g42 -->

!html(treadcore-brain-9/form/g42.html)

<!-- /form:g42 -->

### B. A pass that failed, and what it left

The pass that approved r0019 pushed, then failed writing the ticker
line. It read set-defaults.py's echo line `Tactics::default() kite_in:
DIRECT_RANGE - 1.0 -> 4.5` as a number, which it is not.
- **Unsaved state.** The planner never saved its state, so r0019 still
  read "running".
- **Two rotation runs.** The pass had already written two (r0020,
  r0021). A second pass failed the same way and wrote nothing more: the
  rotation saw its lanes taken.
- **No harm to main:** the push is a fast-forward, and pushing the same
  commit again does nothing.

<!-- form:s29 -->

!html(treadcore-brain-9/form/s29.html)

<!-- /form:s29 -->

Fixed in orrery (cf242d0):
- `changed_vars()` reads only `name old -> new` lines. That serves the
  ticker, and the propagation check too, which would have read
  `Tactics::default()` as a weight every machine lacked.
- New run files are written by `keep()`, with the state, so a failed
  pass leaves no run behind.
- The rotation's counters were set by hand to match r0020 and r0021.

<!-- form:g43 -->

!html(treadcore-brain-9/form/g43.html)

<!-- /form:g43 -->

<!-- form:b10 -->

!html(treadcore-brain-9/form/b10.html)

<!-- /form:b10 -->

The next pass marked r0019 approved.

<!-- form:g44 -->

!html(treadcore-brain-9/form/g44.html)

<!-- /form:g44 -->

### C. The rotation

Paul: "Is there a 'do one of each, on rotation' method that is the default
choice? Can we have that?" Auto mode now asks one run of each kind in
turn, with one run active in each of two lanes:

<!-- form:s30 -->

!html(treadcore-brain-9/form/s30.html)

<!-- /form:s30 -->

| Lane | Kinds, in turn |
| --- | --- |
| brain | spsa, tune, census of `@best`, parts, switches, roundrobin, record |
| net | gauntlet, train, school |

How it runs:
- **Fresh seeds.** tune replayed seeds from 0 every run and spsa from
  1000. Both now take `seed0`, from 500,000,000 a million a turn. record
  takes the next 48 seeds.
- **Measurements once per set of defaults:** parts, switches, roundrobin
  and gauntlet.
- **Adoption:** a search's result is adopted, and so is a passing census
  of `@best`.
- **Priority:** rotation runs share the fleet with the standing search;
  a run asked by hand goes first.

<!-- form:g45 -->

!html(treadcore-brain-9/form/g45.html)

<!-- /form:g45 -->

<!-- form:b11 -->

!html(treadcore-brain-9/form/b11.html)

<!-- /form:b11 -->

`fleet-queue.py Q rotation on|off` turns it on or off, and so does a
button on the Runs page. The first two rotation runs are r0020 (spsa)
and r0021 (train).

<!-- form:g46 -->

!html(treadcore-brain-9/form/g46.html)

<!-- /form:g46 -->

**The Runs page,** for the cycle:
- each button says what it does now: searches adopted, measurements
  once per set of defaults, families automatic after a promotion,
  promote now;
- the runs list marks the rotation's runs (r) and auto mode's (a).

<!-- form:g47 -->

!html(treadcore-brain-9/form/g47.html)

<!-- /form:g47 -->

### D. The keeper's gap

A keeper plans when its queue runs low or `runs/` changes. A prepared
promotion therefore waited behind a full queue: r0019 was approved only
when a file in `runs/` was made and removed by hand.
- **Now:** every sync (30 min) ends by doing the same, so a finished run
  or prepared promotion waits at most one sync.
- **From the next keeper start:** a keeper also plans every 5 minutes.
- **Not restarted now:** restarting the keeper would requeue its six
  running jobs.

<!-- form:s31 -->

!html(treadcore-brain-9/form/s31.html)

<!-- /form:s31 -->

### E. Next

- Each machine's build of dc3df01, and its confirmation (the Candidates
  page).
- The search goes on from the new defaults. Every candidate before it
  is now on older defaults, so none promotes itself until it is read
  again.
- r0014 and r0015 are adopted when the census host's build brings back
  today's defaults. They are now read against w0034's defaults.

<!-- form:s32 -->

!html(treadcore-brain-9/form/s32.html)

<!-- /form:s32 -->

## 120. The Machines view, and whitewolf joins, 28 October

<!-- form:map7 -->

!html(treadcore-brain-9/form/map7.html)

<!-- /form:map7 -->

Paul: "These steps should be made into the process of orrery ... which
the Orrery then applies as scripts, and allows idempotent running of the
config scripts. Make them difficult to press (with a confirm with
details); we don't want to run the wrong scripts." His choices:
- root is typed by him, in a Sessions tile;
- commands run as the user (root only in a tile);
- the Machines page first.

<!-- form:s33 -->

!html(treadcore-brain-9/form/s33.html)

<!-- /form:s33 -->

### A. The view (orrery 4a06d8f, c5d09e9)

**Machines** (Cmd-3, after Media) takes a machine from a fresh install
(Ubuntu 24.04 with OpenSSH and `ssh-copy-id`) to a fleet node.
- **Probe** reads it over ssh as the user: system, CPU, memory, disk,
  addresses, NVIDIA card, driver, CUDA, Rust, treadcore, tmux, copal-tm,
  the login banner, and the power-off rule. This Mac is read locally.
- **Recipes** are orrery's four setup scripts (`fleet-node`,
  `cuda-node`, `fleet-login`, `poweroff`). Each shows applied or not,
  read from what it leaves behind.
- **Apply…** opens a screen with:
  - the machine and its system;
  - what the recipe does;
  - each file and its sha256;
  - the command.

  Its button lights only when the machine's name is typed. The files
  are copied and their sums checked on the machine. The command is
  typed into the machine's Sessions tile, in a window of its own, where
  Paul types the password. orrery holds no password.
- **Join…** adds the machine to the queue (caps from what it has) and
  to the nodes list, after the same kind of confirmation.

<!-- form:s34 -->

!html(treadcore-brain-9/form/s34.html)

<!-- /form:s34 -->

`tools/machines.py` does the work. The first read showed what was still
open across the fleet:
- calber and boburner: no power-off rule;
- boburner: no tmux;
- the three Alpine machines: no power-off rule.

<!-- form:g48 -->

!html(treadcore-brain-9/form/g48.html)

<!-- /form:g48 -->

### B. whitewolf

whitewolf: an i7-6700K (8 threads), 62 GB, a **GTX 1080**, Ubuntu
24.04.5, two network ports (.124 used).
- **Setup.** `tools/fleet-node.sh` (one run: build tools, Rust,
  treadcore, `cuda-node.sh`, topnotch, the power-off rule) left every
  recipe applied.
- **The CUDA check:** compute 6.1, 20 SMs, 7.9 GB, a million-float add
  correct.
- **Joined:** caps cpu and gpu, power-off `sudo -n /usr/bin/systemctl
  poweroff`.
- **First build** of c1e00c0: started 15:10. The census binary was built
  (`c4c9d0361ea7abe7`), then the trainer.

<!-- form:s35 -->

!html(treadcore-brain-9/form/s35.html)

<!-- /form:s35 -->

### C. Found on the way

- **`cuda-node.sh`** stopped at its first check on a machine whose
  driver was not yet loaded, before tmux and copal-tm. It now tries the
  module, and says to reboot if the card is held.
- **`join`** would have written `sudo -n poweroff`, which whitewolf's
  rule (`/usr/bin/systemctl poweroff`) refuses. The probe now records
  the command exactly as the rule allows it.
- **The Command-digit shortcuts moved:** Training is Cmd-4, Sessions
  Cmd-5.

<!-- form:s36 -->

!html(treadcore-brain-9/form/s36.html)

<!-- /form:s36 -->

### D. Next

- Commands by OS: one machine, all, or Alpine / Ubuntu 24.04, as the
  user, with the same confirmation.
- Then Media: the Ubuntu install stick and its checklist.

<!-- form:s37 -->

!html(treadcore-brain-9/form/s37.html)

<!-- /form:s37 -->

## 121. Training inside the GPU: crucible, a second project for the cards, 28 October

<!-- form:map8 -->

!html(treadcore-brain-9/form/map8.html)

<!-- /form:map8 -->

Paul: "We want to create a second project to run in CUDA. Perhaps we can
size something for the 8 GB cards we have. Is there a neural net that we
can train and retrain to keep its generations within itself? We need
sensor data and a self-contained loop ... How much of this simulation
can be run fully in CUDA itself? If we can do that, can we write a lab
report about general-purpose training and scaling up?" The same prompt
asks for a redesign of orrery's interface in treadcore's brushed metal.
That is the next step: its story needs the second project to exist,
with its numbers. The full report is crucible's
`docs/LAB-REPORT-GPU.md`.

<!-- form:s38 -->

!html(treadcore-brain-9/form/s38.html)

<!-- /form:s38 -->

### A. Since section 120 (orrery)

Steps taken after LR 120, not recorded until now:

| Commit | Change |
| --- | --- |
| 579375d | Sessions: typing in order and at once; no beep on every key |
| 083e6d1 | Mac window: Quit, Minimize, Close Window |
| 0a977d7 | The menu bar: every view, page, button and document (`src/commands.rs`) |
| e281681 | A recipe window gets a name of its own |
| ee54a64 | A recipe window is shown until screen says it is gone |
| be8e117 | A click on a tile focuses it |
| 02c22a0 | Orrery.app goes in /Applications |
| 2e32c7b | Propagation: a machine is confirmed by any finished build since the promotion (it read 2 of 7, now 7 of 7) |
| 67b289a | Candidates marked: current, on older defaults (with the commit), or promoted (with the run) |

grove's marks at 67b289a: 1 promoted, 0 current, 36 on older defaults.

<!-- form:s39 -->

!html(treadcore-brain-9/form/s39.html)

<!-- /form:s39 -->

### B. crucible

`~/code/crucible`, one CUDA file of 543 lines. Everything is on the
card:
- **the arena:** 64 × 64, six pillars, two tanks, a shell each;
- **the sensors:** twelve rays, bearing, own state;
- **the nets:** 32-32-32-3, one per individual;
- **the play:** one block per individual, one thread per duel, both
  nets in shared memory;
- **selection and mutation:** a sort, the elite kept, the top quarter
  bred with Gaussian noise;
- **the hall of fame:** 4,096 past champions, the learner's opponents.

<!-- form:s40 -->

!html(treadcore-brain-9/form/s40.html)

<!-- /form:s40 -->

The host reads back two numbers a generation. `--save` and `--load`
carry the population and the hall, so training resumes.

<!-- form:g49 -->

!html(treadcore-brain-9/form/g49.html)

<!-- /form:g49 -->

### C. Results

| Card | Machine | Tank-steps per second | Net arithmetic |
| --- | --- | --- | --- |
| GTX 1080 Ti | calber | 581 M | 2.5 TFLOP/s |
| GTX 1080 | whitewolf | 462 M | 2.0 TFLOP/s |
| GTX 1070 Ti | boburner | 419 M | 1.8 TFLOP/s |

<!-- form:s41 -->

!html(treadcore-brain-9/form/s41.html)

<!-- /form:s41 -->

All three are at 22 % of FP32 peak in the net alone.
- **Registers.** Limiting each thread to 128 registers doubled the
  speed (190 registers: 236 M on the 1080). 80 and 64 registers spill
  and are slower.
- **Width.** H = 48 fits; H = 64 does not: two nets need 51.7 KB of
  shared memory, against 48 KB.
- **Memory.** A run at population 2,048 uses 313 MB. Population is
  limited by time, not by 8 GB.
- **Power.** 55 % (1080) and 66 % (1080 Ti) of the cards' limits:
  headroom remains (the report's VII.B).

<!-- form:g50 -->

!html(treadcore-brain-9/form/g50.html)

<!-- /form:g50 -->

<!-- form:b12 -->

!html(treadcore-brain-9/form/b12.html)

<!-- /form:b12 -->

**Learning,** against a scripted yardstick tank, last five reads of
4,096 duels:

<!-- form:g51 -->

!html(treadcore-brain-9/form/g51.html)

<!-- /form:g51 -->

| Run | Yardstick wins | Verdict |
| --- | --- | --- |
| self-play against the hall only, 300 generations | 8.2 % ± 2.7 % | |
| half the games against sparring bots of drawn skill, whitewolf, 400 generations | 21.9 % ± 3.0 % | 3.4 se: confirms the rule written before the run |
| the replicate, calber, seed 8 | 14.3 % ± 2.1 % | 1.8 se: short of the bar |

### D. treadcore's simulation in CUDA

**Fits:**
- the combat core: movement, shells, rays and tile collisions;
- the learned net.

<!-- form:s42 -->

!html(treadcore-brain-9/form/s42.html)

<!-- /form:s42 -->

**Fits poorly:**
- the lists, events and diplomacy (8,437 lines of `treadcore-sim`);
- the scripted brain's branches.

<!-- form:g52 -->

!html(treadcore-brain-9/form/g52.html)

<!-- /form:g52 -->

<!-- form:b13 -->

!html(treadcore-brain-9/form/b13.html)

<!-- /form:b13 -->

So the census stays on the CPU fleet. A GPU arena made from
treadcore's combat rules could pretrain the net by the billion steps,
with the census still the judge.

<!-- form:g53 -->

!html(treadcore-brain-9/form/g53.html)

<!-- /form:g53 -->

### E. Found on the way

- `-DH=32` on the command line broke Thrust's headers. The macro is
  `HID`.
- A zsh `$h:c` in an rsync target is a modifier. It made three local
  folders instead of copying. They were removed, and the targets are
  now written `${h}`.

<!-- form:s43 -->

!html(treadcore-brain-9/form/s43.html)

<!-- /form:s43 -->

### F. Next

1. orrery's interface in treadcore's brushed metal: every tab and
   page, the story from a new machine to a promoted result, and
   projects (treadcore, crucible) in the orchestration.
2. crucible as a run kind on `gpu` hosts, the three cards as islands
   passing champions.
3. Then commands by OS, and Media's Ubuntu stick (from LR 120).

<!-- form:s44 -->

!html(treadcore-brain-9/form/s44.html)

<!-- /form:s44 -->

## 122. orrery in treadcore's brushed metal, 28 October

<!-- form:map9 -->

!html(treadcore-brain-9/form/map9.html)

<!-- /form:map9 -->

Paul: "We need to consider the interface from treadcore: the styling,
the rows and columns of brushed metal. Can we redesign all tabs, all
subtabs, and rethink about the interface progression? Tell a story." Later,
mid-step: "And incorporate orrery and crucible into its second job. We
want to complement and use our fleet to run to improve the candidates, and
allow fleet processing of the queue in the grove."

<!-- form:s45 -->

!html(treadcore-brain-9/form/s45.html)

<!-- /form:s45 -->

This step is the look. The story (the order of the views) and crucible
as grove's second job are the next.

<!-- form:g54 -->

!html(treadcore-brain-9/form/g54.html)

<!-- /form:g54 -->

### A. The look (orrery f82f471)

orrery draws every pixel itself, in software. treadcore's brushed metal
is a Bevy texture (`treadcore-client/src/metal.rs`). The same recipe is
now in orrery's canvas (`draw.rs`), drawn at the size asked rather than
sliced:
- a gradient;
- horizontal streaks wavering along each row;
- a rim light on the lit edge;
- a dark outline;
- a breath of blue.

<!-- form:s46 -->

!html(treadcore-brain-9/form/s46.html)

<!-- /form:s46 -->

| Finish | Used for |
| --- | --- |
| Plate | the frame and columns |
| Button | buttons |
| Pressed | the key that is down |

The content sits in black readout wells, rounded and shaded under the
steel, as treadcore's HUD does.

<!-- form:g55 -->

!html(treadcore-brain-9/form/g55.html)

<!-- /form:g55 -->

| Part | Now |
| --- | --- |
| Header | one for all five views (`nav::header`): the name cut into the steel; the views as metal keys, each with a lamp (green for the one shown) and its Command digit; the status in a black strip |
| Training's pages | metal keys; the lamp is green for candidates, red for flags |
| Buttons | metal capsules, pressed in while held |
| Lab's rail and bar | the steel column itself |
| Rows | dark readouts with light text and colored lamps |

**The theme** is `METAL`, and it is the default (features on by
default). `--light` and `--dark` keep the flat palettes.

<!-- form:g56 -->

!html(treadcore-brain-9/form/g56.html)

<!-- /form:g56 -->

<!-- form:b14 -->

!html(treadcore-brain-9/form/b14.html)

<!-- /form:b14 -->

**Cost.** A finish is cached by kind and size, bounded at 12 M pixels.
Orrery.app held 389 MB across 40 s, against 368 MB before.

<!-- form:g57 -->

!html(treadcore-brain-9/form/g57.html)

<!-- /form:g57 -->

### B. Checks

- 344 tests pass, including the strip under 500 pixels in metal.
- Frames of all five views were rendered and looked at
  (`reports/images/orrery-metal-training.png` and `-sessions.png`).
- Installed in /Applications and relaunched.

<!-- form:s47 -->

!html(treadcore-brain-9/form/s47.html)

<!-- /form:s47 -->

### C. Next

1. **The story:** the views in the order the work goes, from a new
   machine to a promoted result. Projects, treadcore and crucible, become
   a view of their own.
2. **crucible as grove's second job:** a run kind for `gpu` hosts in
   the same queue, the cards as islands, so the GPUs work while the CPUs
   run treadcore's candidates.
3. **The path to the candidates themselves:** a GPU arena from
   treadcore's combat rules (LR 121 D).

<!-- form:s48 -->

!html(treadcore-brain-9/form/s48.html)

<!-- /form:s48 -->

## 123. orrery's story: five chapters, and a Projects view, 28 October

<!-- form:map10 -->

!html(treadcore-brain-9/form/map10.html)

<!-- /form:map10 -->

Paul chose the order "Build, Run, Result" from three (the others: a
project switch first, or today's five views plus a sixth). The prompt:
"Rethink about the interface progression. Tell a story, help us
orchestrate, and add computers to configure in the orchestration."

<!-- form:s49 -->

!html(treadcore-brain-9/form/s49.html)

<!-- /form:s49 -->

### A. The chapters (orrery f0823ec)

The strip holds five keys, Command-1 to 5, in the order the work goes.
Each chapter's pages are keys in a steel column on the left, and the
chapter's sentence is cut into the foot of the column.

<!-- form:s50 -->

!html(treadcore-brain-9/form/s50.html)

<!-- /form:s50 -->

| # | Chapter | Its pages | The story |
| --- | --- | --- | --- |
| 1 | Machines | Machines, Media | add a computer: probe it, set it up, join it |
| 2 | Projects | Projects (new) | give it work: treadcore on the CPUs, crucible on the GPUs |
| 3 | Queue | Fleet, Runs | the work runs: each machine's job, and the runs asked for |
| 4 | Results | Candidates, Found, Net, Flags | what it found: candidates promote themselves |
| 5 | Watch | Lab, Sessions | look in: the room, and every terminal |

The window opens on the Queue.

<!-- form:g58 -->

!html(treadcore-brain-9/form/g58.html)

<!-- /form:g58 -->

**Training is split in two:**
- **Queue** keeps the band and its controls: stop, sync, shut down.
- **Results** opens with what the fleet found, as of this step: 37
  candidates (0 on today's defaults), 717 improvements, auto mode on.
  Its Candidates key is lit green with the count; Flags is lit red
  while any are unacknowledged.

<!-- form:g59 -->

!html(treadcore-brain-9/form/g59.html)

<!-- /form:g59 -->

<!-- form:b15 -->

!html(treadcore-brain-9/form/b15.html)

<!-- /form:b15 -->

The menu bar follows the chapters. A test holds every view to exactly
one chapter, and every chapter's sentence to its column.

<!-- form:g60 -->

!html(treadcore-brain-9/form/g60.html)

<!-- /form:g60 -->

### B. Projects

A card for each project:
- **treadcore,** from the queue's status: queued, running, done and
  failed; auto and rotation; candidates.
- **crucible,** from its own run files (`~/code/crucible/runs/*.tsv`,
  read every 15 s): each run's generations and last yardstick read,
  and the fastest rate.

<!-- form:s51 -->

!html(treadcore-brain-9/form/s51.html)

<!-- /form:s51 -->

Then a row per machine (cores, card), with what each project has on it:
- **treadcore:** the machine's lane in the queue, lamp lit while it
  runs.
- **crucible:** "ready, not queued" on the three GPU machines. That is
  the truth until crucible is a run kind, the next step.

<!-- form:g61 -->

!html(treadcore-brain-9/form/g61.html)

<!-- /form:g61 -->

### C. Found on the way

The steel showed a step at half height down each side. treadcore's
rim switches from light to shade at half height; on a plate the height
of a window that reads as a seam. The rim is now blended down the
sides.

<!-- form:s52 -->

!html(treadcore-brain-9/form/s52.html)

<!-- /form:s52 -->

### D. Checks

- 348 tests pass.
- Frames of every chapter were looked at
  (`reports/images/orrery-story-projects.png`, `-results.png`).
- Installed and relaunched: 398 MB.

<!-- form:s53 -->

!html(treadcore-brain-9/form/s53.html)

<!-- /form:s53 -->

### E. Next

crucible as grove's second job:
- a run kind for `gpu` hosts;
- islands passing champions;
- the GPU lanes sharing the cards with treadcore's net runs (train,
  school), which already use them.

<!-- form:s54 -->

!html(treadcore-brain-9/form/s54.html)

<!-- /form:s54 -->

## 124. Census to commit: the loop drawn, micro versions, Do it now, re-reads, crucible's islands, 28 October

<!-- form:map11 -->

!html(treadcore-brain-9/form/map11.html)

<!-- /form:map11 -->

Paul: "Create a learning loop and describe how the coefficients get
committed back to treadcore, so that it picks it up in the AI ... show me
commit versions and timestamps ... show me how the brainz and the net
data are stored, show me the matrix for the AI ... essentially creating
micro versions of this git submission ... it has a 'do it now' button to
sync and push the values." Also: "I want to see a button to add more GPU
CUDA to the mix; add crucible"; "Describe the results tab. Why do we have
failed tasks in family? Why are some older, when it says promoted ...
perhaps add a scrollbar and a filter by type"; and on the Net page, "Show
each variable with a bar ... expand this for all values. Provide more
details on the hover."

<!-- form:s55 -->

!html(treadcore-brain-9/form/s55.html)

<!-- /form:s55 -->

The lab report, with its diagrams, is `reports/census-to-commit/`
(shared page https://claude.ai/artifact/Q3UkM5y7rhpw8AyWse6KrD).

<!-- form:g62 -->

!html(treadcore-brain-9/form/g62.html)

<!-- /form:g62 -->

### A. What was built

| What | Where | Commit |
| --- | --- | --- |
| crucible as grove's second job: a `NAME-cuda` lane per GPU machine, each an island (500 generations a segment, six queued ahead, chained), champions exchanged | `treadcore.py` `crucible_jobs`; crucible `--export`, `--import` (6878a26) | 7ead828, 0a9ae4b |
| The button: Projects, "Add the GPUs to crucible" (two presses); `machines.py cuda-lanes add / remove / list` | `projects.rs`, `machines.py` | 7ead828 |
| Do it now: sync, then promote the strongest current candidate, or re-read the strongest older ones (Results, two presses; Fleet menu, armed) | `treadcore.py now`, `fleet-queue.py now` | d959a10 |
| Older candidates re-read on today's defaults when none is current (three a set of defaults; never one already promoted) | `reread_older` | d959a10, 0a9ae4b |
| Micro versions: an approved promotion tagged `brain-RID`, annotated with what changed and the evidence, pushed (never v*) | `micro_tag`; `tag RID` | 3f9d773 |
| A failed promotion names the step that failed, read from its log | `promote_failure`; `why RID` | a0f854e |
| Candidates page: a filter (all, promoted, current, older), a scroll bar, an old failure marked superseded | `training.rs`, `ui.rs` `scroll_list` | d959a10 |
| Net page: a bar for every sense (143) and score (47); hover names it, says how it is transformed, marks its column or row on its matrix | `training.rs` `sense_name`, `score_name` | d959a10 |

<!-- form:s56 -->

!html(treadcore-brain-9/form/s56.html)

<!-- /form:s56 -->

### B. The answers

- **Older beside promoted.** A census measures a trial against the
  defaults of its day. When w0034 became the defaults (dc3df01), the
  other 36 candidates' evidence described a brain the game no longer
  has. Auto mode promotes only a current one, and until this step
  nothing made an older one current: the loop stood at "0 current".
  The re-reads fix that. The first round, at 19:11, re-read w0045 and
  w0003, and w0034, which is the defaults (a control; promoted ones are
  now left out).
- **Failed tasks in family.** No family failed: 85 of 85 reads hold. The
  queue's one failed job is the promotion r0009 (10:12), which failed
  `default_weights_are_todays_constants`: the table changed and
  `Tactics::default()` did not. LR 119 fixed the step, and r0019 passed. *[Correction, 8 December 2026: The fix for this failure is told in Section 116 D: set-defaults.py writes a changed weight into Tactics::default() as well as the weights! table. Section 119 records r0019 passing (109 tests, 0 failed) and fixes a different fault, the planner's reading of set-defaults.py's echo line.]*
  The page now shows r0009 gray, superseded by r0019.

<!-- form:s57 -->

!html(treadcore-brain-9/form/s57.html)

<!-- /form:s57 -->

### C. One promotion, timed

| Time | What happened |
| --- | --- |
| 13:38 | w0034 a candidate |
| 14:14:02 | r0019 asked by auto mode |
| 14:20:54 | dc3df01 on its branch, tests and families passed |
| 14:28:08 | pushed to main |
| 16:05:21 | confirmed on 7 of 7 machines |
| 19:09:33 | `brain-r0019` tagged (retroactively; signed tag c066c65) |

<!-- form:s58 -->

!html(treadcore-brain-9/form/s58.html)

<!-- /form:s58 -->

`git describe --tags --match 'brain-*' origin/main` reads
`brain-r0019-5-g19638a5`.

<!-- form:g63 -->

!html(treadcore-brain-9/form/g63.html)

<!-- /form:g63 -->

### D. Found on the way

- The keeper running since 12:28 plans only when its queue is low or a
  run changes. Restarting it would have put whitewolf's three-hour
  school run back on the queue, so the islands queue six segments ahead
  instead.
- The first crucible segments (50 generations, 21 s) left the cards idle
  between plans. They are now 500 generations
  (plan.json `"crucible"`).
- macOS has no `timeout`: one sync silently did not run.

<!-- form:s59 -->

!html(treadcore-brain-9/form/s59.html)

<!-- /form:s59 -->

### E. Next

- Read the re-reads: does w0045 or w0003 still beat the new defaults?
- A GPU arena from treadcore's combat rules, so the cards can serve
  treadcore's candidates (LR 121 D), if Paul wants it.

<!-- form:s60 -->

!html(treadcore-brain-9/form/s60.html)

<!-- /form:s60 -->

## 125. crucible's ladder, Paul Accepts or the promotion self-modifies, and the CPU lanes fed again, 28 October

<!-- form:map12 -->

!html(treadcore-brain-9/form/map12.html)

<!-- /form:map12 -->

Paul, on seeing the GPUs at 100%: "Islands' own past champions, then
build the treadcore arena. I love this. Keep everything in rotation.
Improve orrery. Improve the process of Census to Commit. The process
needs to be scripted without intervention. There are mentions to wait
till promoted by Paul; reword them to say Paul Accepts when auto promote
is on and SSH credentials allow. Else they self-modify, and have a flag
for 'please resolve this by committing the weights and nets.' The cards,
when they find good values at the same time: how do we keep consistent
generations while keeping data? Also, battling known milestones in the
past is a good idea."

<!-- form:s61 -->

!html(treadcore-brain-9/form/s61.html)

<!-- /form:s61 -->

Why: calber and whitewolf won 98% and 96% of their yardstick duels and
had not moved in 400 generations (boburner was still climbing, 72% to
78%). The cards were busy and the measure had saturated.

<!-- form:s62 -->

!html(treadcore-brain-9/form/s62.html)

<!-- /form:s62 -->

### A. The ladder (crucible bfe74b2, cbf76fa; orrery 8f14f0f, edc6a45)

- **Milestones.** `--ladder` loads past champions, oldest first. In
  training they are opponents (`--lad`, 20% of duels), so an island keeps
  beating the fleet's whole past, not only its hall's last few thousand.
  Every `--yard` generations the champion's score against them is
  written beside the yardstick's; `--exam` writes the final champion's
  score against each, 2,048 duels apiece.
- **The score is wins less losses** (-1 to 1). Wins plus half the draws
  would give a net that never fights 0.5: in the first test a
  20-generation net drew 87% and 100% of its duels with two champions.
- **Keeping data.** Every segment's champion is kept
  (`crucible/champions/`, one line each in `crucible/lineage.tsv`: job,
  island, generation, yardstick, the milestone examined against, wins,
  draws, losses, margin in standard errors, ladder mean, and what became
  of it).
- **Consistent generations: the milestone rule, written before the
  run.** A champion becomes milestone M(n+1) only when its exam was
  against M(n), the newest, it beat M(n) by more than two standard errors
  (wins less losses), and it does not lose to the ladder on balance.
  When two islands qualify in one pass, the larger margin becomes
  M(n+1); the other is kept and meets M(n+1) in its next segment. An
  exam against an older milestone (a segment queued before the newest
  was made) makes nothing. So the milestones are one line, each beating
  the one before, whichever card found it, and nothing a card found is
  lost.
- **Sent at dispatch.** The ladder (at most 8: the newest four and four
  spread over the older) and the other islands' newest champions are slot
  files the keeper reads when it dispatches a segment, so a segment
  queued six ahead meets the ladder as it is then.
- **Tested** on made-up exams: two islands past M1 at once (the larger
  margin, 16.2 se, became M2; the other, 6.5 se, was kept); a stale exam
  (kept); a net drawing everything (0 se, kept).
- **Projects** draws the chain of milestones (those a segment meets
  outlined) and the lineage, newest first; each island's card shows its
  ladder score against all milestones and the newest.

<!-- form:s63 -->

!html(treadcore-brain-9/form/s63.html)

<!-- /form:s63 -->

### B. Paul Accepts, or the promotion self-modifies (orrery 8f14f0f)

A prepared promotion (its tests and families passed on a branch):
- **Paul Accepts**: auto mode on and this coordinator can push. It is
  pushed to main and tagged `brain-RID`, as before; the record says
  "Paul Accepts (auto mode)".
- **Self-modifies**: otherwise (no push permission, or auto mode off).
  It goes onto the local line `orrery/accepted`, main with the
  promotions not on it. The fleet builds the local line: each build is
  sent `plan/accepted.bundle`, the line's own commits, and fetches it
  before its worktree. A `resolve` flag stays up: "please resolve this
  by committing the weights and nets", naming the promotions, the line's
  commit, and the nets not committed (files under `nets/` git does not
  track, and the net rounds' best). `fleet-queue.py $Q resolve`, or the
  Runs page's **To main**, pushes the line. When main holds the line it
  ends; when main moves on without it, the line is replayed on main; in
  auto mode, when the credentials come back, it is pushed by itself.
- Nothing waits for a person. Before, a promotion without push
  permission failed at once, and with auto mode off one waited for
  Approve. A failed accept (main's brain source moved under it) now
  self-modifies instead of failing.
- **Tested** in a scratch repository with a bare remote: self-modified
  (no permission), main moved under it (replayed, its parent main),
  permission back (pushed, resolved, tagged).
- The words: the Runs page's push line, its **Accept** and **To main**
  buttons, the Candidates page's auto mode line, `fleet-train.md` and
  `CENSUS.md` say Paul Accepts or self-modifies; none says "waiting for
  Paul".

<!-- form:s64 -->

!html(treadcore-brain-9/form/s64.html)

<!-- /form:s64 -->

The nets in this checkout today: `nets/bc1.bin` and `nets/bc2.bin` are
not tracked; `nets/map7.bin` is the official net. The flag will name
them until they are committed or ignored.

<!-- form:g64 -->

!html(treadcore-brain-9/form/g64.html)

<!-- /form:g64 -->

### C. Found on the way: three CPU lanes idle

At 20:40 calber, boburner and the Mac had no treadcore work: weights
queue 0. The planner counted crucible's segments, queued six ahead,
against the share it gives treadcore, and the keeper running since 12:28
plans only when its queue is low (it never was: 15 crucible segments and
5 builds waiting behind whitewolf's school run) or at its half-hourly
sync. Fixed: the GPU lanes' jobs take none of treadcore's share, and the
share is three queued jobs a CPU machine whatever the keeper asks (a
census is 15 minutes, a sync 30). At 20:42 every lane was running. This
was LR 124's fault: the islands came with it.

<!-- form:s65 -->

!html(treadcore-brain-9/form/s65.html)

<!-- /form:s65 -->

### D. The first exam, and the draw

The keeper planned at 20:30 while A was being written, and made the
first finished segment, whitewolf's at generation 7050, milestone M0001
(by order, not by evidence: its line says "yardstick 0.000", written
before segments without an exam fell back to their last yardstick read).
The first exam, calber's champion at generation 11,550 against M0001:
yardstick 99.5% won; against M0001, **2,048 draws of 2,048**. The
champions learned to wait for an attacker: the scripted yardstick
charges in and is shot, two waiters time out. The rule made no
milestone, rightly, and the ladder would have stood still.

<!-- form:s66 -->

!html(treadcore-brain-9/form/s66.html)

<!-- /form:s66 -->

<!-- form:b16 -->

!html(treadcore-brain-9/form/b16.html)

<!-- /form:b16 -->

Fix (either/or is a scalar): `--draw`, a drawn duel's worth in training,
default -1 (a win is +2 and a loss -2, besides damage); 0 is the old
behavior. The rule before the run: within four segments an island, the
exams' draws against the newest milestone fall below 50%.

<!-- form:g65 -->

!html(treadcore-brain-9/form/g65.html)

<!-- /form:g65 -->

RESULT_DRAW *[Correction, 8 December 2026: RESULT_DRAW is a placeholder that was never filled in: the rule's result is not written here, nor in the book's later sections. The update above says what became of the draws.]*

### E. Next

- The treadcore arena on the GPU, the next step Paul asked for.
- whitewolf's school run (r0022) ends; then the keeper can be restarted
  on its newer code (plans every five minutes).

<!-- form:s67 -->

!html(treadcore-brain-9/form/s67.html)

<!-- /form:s67 -->

## 126. Bot styles, a transform the game reads, and the bridge from crucible, 1 November

<!-- form:map13 -->

!html(treadcore-brain-9/form/map13.html)

<!-- /form:map13 -->

Paul: "Can you implement 'The game reads a transform' ... bridge crucible into treadcore ... We want Bot 0-7 Styles. And naming." `styles.rs` holds eight named brains of four kinds, each ending in the same `Command`. `patch::slot` no longer stops a game for want of a file. A hybrid champion plays as an override with its own gate, on senses built from an Observation: an adapter, where `brains.md` planned a clone, because a hybrid champion is already an override. No default moved; `bot_style` is not searched. The design, the census of each style and what is left: orrery's `docs/bot-styles-lab-report.md`.

<!-- form:s68 -->

!html(treadcore-brain-9/form/s68.html)

<!-- /form:s68 -->

## 127. Physical ranges, the wingman's numbers as weights, eight personas, and the escort gauntlets, 2 November

<!-- form:map14 -->

!html(treadcore-brain-9/form/map14.html)

<!-- /form:map14 -->

Paul: "We are on max fix mode ... we start this process by locking physical constraints into a range of values ... I want a wingman trained, such that the wingman follows my moves, like an escort mission ... use the topography of local maxima to differentiate different named personas." The week's reason came first: `base_r` walked 16, 32, 8, 6.15 in a day and `coming_r` reached 221 tiles on a 128-tile map, numbers with a meaning in the world searched as preferences. `RANGES` now holds every distance, time and count of the brain to limits the simulator sets (the gun's reach, the map, a reload, the bay, the squad), the shares to 0 to 1, and `bio_period` as a decree at 60 by Paul's word of 1 November; every default lies inside, so nothing plays differently and the search stays in. The wingman's five constants (`ESCORT_DISTANCE`, `WING_LEASH`, `WING_GREED`, `WING_THREAT`, `WING_AHEAD`) became weights with those defaults, so a person's two wingmen can be pulled in or let roam from the U page, a persona can say, and the census can read them. Eight personas, slots 8 to 15 of the roster, each a short weights file over today's defaults named after a culture for the strength it plays (Rome the builder hill of the terrain at `w_pos_economy` 2.1 and `posts_max` 12, +2.56 +/- 0.66; Mongolia the Raider with the bold hill's `w_duck` 0.25; Venice the steady economist's hill; China, Shoshone, Polynesia and Assyria on styles and profiles; Japan a hypothesis), each certified by its own census and none yet read. Three escort gauntlets (G10 to G12) with a `station` expectation and reward, the share of a run a seat spends within a distance of another: the scripted wingman reads 29 of 30 covering the leader and 30 of 30 coming back after a shell, and holds eight tiles for 57 to 59% of a keep-station run, 0 of 30 at the seven-tenths bar first written, so the bar is a half and 57% is what a trained wingman must beat. `rules::physical()` gives the constants in real units at 25 m a tile and a tempo of six (a tank 60 km/h, a recon 75, an FPV 97, a full-range shell 36 s), with a test. The whole account, the goals rewritten, the lessons, the register of 380 open entries and the plan's other chapters (the scale system, the transform's shape, the zero-sum economy and the logistics of a base, play with bots and every feature an element, the testing plan, 106 references in IEEE form): `reports/2026-11-02-the-plan/`, from orrery's `docs/book/`.

<!-- form:s69 -->

!html(treadcore-brain-9/form/s69.html)

<!-- /form:s69 -->

**The trainer's depth, proved the same evening.** `tools/bc` took `DEPTH` beside `WIDTH` in the afternoon (`f0497ad`: the hidden layers a list, two of 64 as ever; the net written carries whatever shape it was given), and orrery's shape watch trains `64x3` beside 32, 64 and 128. Its Burn lock wants rustc 1.95 and this Mac had 1.93, so 1.95.0 was installed beside it and the road walked here on Burn's CPU backend (`BC_DEVICE=flex`), on a recording of four seeds of 120 s (36,743 samples; seed 9,000,003 held out). `WIDTH=64 DEPTH=3` wrote a `TCNET1` of sizes 143, 64, 64, 64, 47 (82,396 bytes), `DEPTH=2` one of 143, 64, 64, 47. Parity check 1 again (`AGREE=` and `CHECK=`, Rust's `Net::forward` on the same held-out samples): the trainer's figures to the decimal on every head, for both, 64×3 drive 71.1, lead 100.0, mortar 76.5, drone 96.6, and 64×2 72.1, 100.0, 77.2, 96.5. The gauntlet played both from `nets/` beside the milestones (`GAUNTLET_NETS=w64x3,w64x2`, 20 runs): 64×3 passes G3 18 of 20 and G7 11 of 20 and loses G2, where 64×2 keeps 20 of 20; nets of 36,000 samples, so the road is proved and the shape is not read. One thing to know for the watch: at three epochs the deeper net had not left the floor (drive 46.6%, the commonest label's share, against 56.2% for two layers); at twelve, the watch's count, the two stand a point apart. The card's run on the fleet's shards and the read against 64 are the first shape-watch job's.

<!-- form:g66 -->

!html(treadcore-brain-9/form/g66.html)

<!-- /form:g66 -->

## 128. Game 6: ore, the smelter and the harvester, 2 November

<!-- form:map15 -->

!html(treadcore-brain-9/form/map15.html)

<!-- /form:map15 -->

Paul: "Continue. Implement the economy." The plan's chapter 13 named four stages and built the first (game 5); this is the second, the large one: a map object, a works kind, the depot's rule, and the brain that runs it.

<!-- form:s70 -->

!html(treadcore-brain-9/form/s70.html)

<!-- /form:s70 -->

**The rule.** A map holds *deposits* of ore (`Deposit { pos, stock }`, `deposit x y [stock]` in a file; `Map::seed_deposits` gives a map that places none, one for every second start, six tenths of the way from that start to the center, on open ground, `DEPOSIT_STOCK` 120 each: between two bases rather than at either, and fewer than there are sides). On an ore map (`World::ore_game`, on unless the scenario says `ore = false`; `treadcore-server --no-ore`) `DepotStock::make_from(true)` passes over shells and the refinery's stop gives fuel alone: a shell exists only because a squad mined ore and a smelter made it. The squad mines a deposit with the same order it fells a tree (`PillboyTask::Harvest` on the deposit's tile: `ORE_TICKS` six seconds, `ORE_HARVEST` four, `PILLBOY_ORE_MAX` eight aboard); `Event::Mined` says what is left. A tank within `SMELTER_RANGE` three of a working smelter of its side unloads all it carries (`Event::OreUnloaded`); every `SMELTER_MAKES_EVERY` second a smelter with ore puts one shell into the nearest depot of its side within `SMELTER_REACH` thirty that has room (`Event::Smelted`), and the pillboxes draw on the depot as game 5 made them. The smelter and the harvester are `StructureKind`s that stand *at their resource* (`at_resource`): on open ground within `SMELTER_SITE` three of a deposit or `HARVESTER_SITE` three of forest, not on a pad, and on their own crew, not the grid (`needs_power` false); `works_site_refused` names the refusal. A harvest within `HARVESTER_RANGE` eight of a working harvester of the side yields `HARVESTER_MATERIAL` six and the tree returns in `HARVESTER_REGROW_TICKS` sixty seconds. Four tests in the simulator (the mine, unload and smelt chain against a depot that made nothing; the works' siting and the harvester's yield and regrowth; the map's read, write and seeding; game 5 under `ore: false`), 64 in all.

<!-- form:g67 -->

!html(treadcore-brain-9/form/g67.html)

<!-- /form:g67 -->

<!-- form:b17 -->

!html(treadcore-brain-9/form/b17.html)

<!-- /form:b17 -->

**The brain.** Two weights inside RANGES: `ore_low` 10 (0 to 20, the depot's stock) and `ore_reach` 40 tiles (0 to 128). The *ore run* (`Commander::ore_run`, `Act::OreRun`): a tank that is quiet, idle, aboard and not in its base cycle, when the side's nearest depot holds fewer shells than `ore_low` and a working smelter of the side stands within its reach of the base, drives to the nearest deposit within `ore_reach`, sends the squad to mine, drives to within the smelter's range and unloads; with no smelter yet, the side's nearest tank to the ore with the material builds one beside it first (`Cycle::smelter_site`, the open tile by the deposit nearest the base). Who runs: the base's guard (`DefendBase`) whenever the depot is short, which is the logistics of a base; every other tank once after each fill-up, as the base cycle is once. The cycle's improvement offers the smelter too, at `w_works`. A tank standing at a depot with nothing to give, its armor whole, leaves after `FILL_PATIENCE` ten seconds and does not come home for shells for `DRY_FOR` a minute (`needs_home` takes the tick): without this a side without ore parked at its depot for the match. The census counts ore mined and shells smelted a seat (`ledger::Outcome`, the composition line) and a scenario's `reward` may name `ore` and `smelted`.

<!-- form:g68 -->

!html(treadcore-brain-9/form/g68.html)

<!-- /form:g68 -->

**Read.** `the_bots_build_a_smelter_mine_and_smelt`: nine seats in three teams on the naval map for ten minutes, the fleet's own team brains: 5 smelters built, 40 ore mined, 9 unloads, 36 shells smelted, the longest wait at a dry depot 8 s. A two-seed census of 300 s on the generated island: teams mined and smelted 12 and 20; the team that did neither scored between them, so the economy is not yet the score, which is the floor the trade guard will want (`ore`, `smelted` in the composition line, read by orrery from now). An old fault came out under the new rule: the hunter had always lobbed one blind shell at a neutral pillbox its squad was about to take (`shell_boxes`, LR 86), and the depot's free shell replaced it before `a_commander_takes_a_neutral_pillbox_without_a_shot` looked; game 6 replaces nothing, so the test failed and the lob is gone: a live target keeps the gun (`gun_reserved = p.alive()`).

<!-- form:g69 -->

!html(treadcore-brain-9/form/g69.html)

<!-- /form:g69 -->

<!-- form:b18 -->

!html(treadcore-brain-9/form/b18.html)

<!-- /form:b18 -->

**What this is not yet.** Workers as stock in transit, the city's four shapes and the quartermaster (stage 3); oil and the refinery's source; trade (stage 4). The deposits are seeded by a rule rather than drawn by a map's author; `maps/*.map` carry none of their own. The window shows the heap, the smelter, the harvester, the ORE lamps and the smelter's ring, and says what was mined on the wire; it has no page for the side's stocks. `GAME_VERSION` is 6: every read before this is of the old game.

<!-- form:g70 -->

!html(treadcore-brain-9/form/g70.html)

<!-- /form:g70 -->

<!-- form:data -->

## Test Data and Simulations

The measurements here are the queue's own: censuses on fresh seeds (a candidate's census, then two held-out reads of 400 seeds each), the brain's tests and the nine scenario families against their floors, each machine's build read back for its defaults, and the queue's timestamps. crucible's rates were timed on the three cards, and its learning read against a scripted yardstick tank over the last five reads of 4,096 duels. Game 6's chain was read in a test of nine seats in three teams for ten minutes on the naval map.

| Measurement | Reading |
|---|---|
| grove/w0034's census (r0019) | +2.49 ± 0.94 |
| Its two held-out reads, 400 seeds each | +2.67 ± 0.27 and +3.17 ± 0.20 |
| Asked by auto mode to confirmed on 7 of 7 machines | 14:14:02 to 16:05:21 |
| r0014, spsa on the dodge, its largest step | 1.5 errors |
| crucible on calber's GTX 1080 Ti | 581 million tank-steps a second, 2.5 TFLOP/s |
| crucible's yardstick wins, sparring against self-play | 21.9% ± 3.0% against 8.2% ± 2.7% (3.4 se) |
| crucible's first exam against M0001 | 2,048 draws of 2,048 |
| Game 6's test, ten minutes | 5 smelters, 40 ore mined, 36 shells smelted |

!html(treadcore-brain-9/form/data.html)

The first chart is a replay of the measured numbers in Section 121 C's learning table: the yardstick wins of three crucible runs. The second is a simulation: Section 114's spsa rule, gains a / (k + 1)^0.602 and c / k^0.101, computed at each step k from 1 to 9 as a share of a and of c. The step size falls from 0.66 of a at step 1 to 0.27 at step 8 and 0.25 at step 9, while the probe's width falls only from c to 0.81 of c at step 8, so a later step moves less on the same difference. Checked against r0014's table: each step's move in log space, over its difference, follows these gains to within a few percent for steps 1 to 7 (a constant of about 0.76), and step 8's, on a difference of −3.84, was cut short by the cap.

<!-- /form:data -->

