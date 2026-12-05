# crucible

A self-learning loop that never leaves the GPU. Tanks with sensors duel in
an arena. A population of small nets is scored, sorted, kept and mutated,
and its champions are kept in a hall of fame on the card. The host only
launches kernels and reads two numbers a generation.

The grove fleet's Pascal cards run it:

| Card | Tank-steps per second |
| --- | --- |
| GTX 1080 Ti | 581 M |
| GTX 1080 | 462 M |
| GTX 1070 Ti | 419 M |

The design, the sizing for an 8 GB card, the measurements and how it
scales: `docs/LAB-REPORT-GPU.md`.

```
make                                   # CUDA 12.x, sm_61 (CUDA 13 drops Pascal)
./crucible --pop 2048 --eps 128 --gens 400 --yard 10 --out runs/a.tsv --save a.state
./crucible --pop 2048 --eps 128 --gens 400 --load a.state --save b.state      # train on
./crucible --pop 2048 --gens 4 --bench                                        # throughput only
```

Options:

| Option | What it sets | Default |
| --- | --- | --- |
| `--pop` | individuals | 8192 |
| `--eps` | duels per individual a generation, at most 256 | 256 |
| `--steps` | steps per duel | 600 (1,200 with `WORLD=1`) |
| `--sigma` | mutation size | 0.03 |
| `--elite` | individuals kept unchanged | 16 |
| `--every` | generations between champions joining the hall | 5 |
| `--cap` | size of the hall | 4096 |
| `--spar` | share of games against scripted sparring bots | 0.5 |
| `--yard` | generations between yardstick reads (4,096 duels) | 10 |
| `--export` | file for the final champion's weights | none |
| `--import` | other islands' champions, into the hall first | none |
| `--migrate` | champions put into the population itself, in its last places: parents if they rank | none |
| `--ladder` | milestones, oldest first: opponents and a harder yardstick | none |
| `--lad` | share of games against a milestone | 0.2 |
| `--exam` | file for the final champion's score against each milestone | none |
| `--exam-eps` | duels against each milestone in the exam | 2048 |
| `--draw` | a drawn duel's worth in training (win +2, loss -2) | -1 |

**The ladder.** Once an island beats the scripted yardstick nearly every
time, the yardstick measures nothing. The fleet keeps milestones instead:
champions that each beat the one before. A champion becomes the next
milestone only when its exam was against the newest one and it won by
more than two standard errors (wins less losses), without losing to the
ladder on balance. Scores are wins less losses, from -1 to 1. Wins plus
half the draws would give a net that never fights 0.5, since a duel it
hides from is a draw. The coordinator, orrery's planner, keeps every
segment's champion and its line in `lineage.tsv`.

**The world.** `make WORLD=1` plays treadcore's rules instead of the
arena's own (Paul, 3 November: "the rules of this world, can we apply them
to the simulation expand the matrix dimensions. to the crucible"). One
arena unit is a tile of 25 m. The tank goes 4 tiles a second, reached at 4
and shed at 6 a second, and its hull turns 3 radians a second, easing off
for a corner and pivoting for a turn right round as treadcore's driver
does. It has 100 of armour, 24 shells, a gun of 10 tiles at 40 tiles a
second for 45 a hit with a 4-second reload, and eyes of 10 tiles. Four
neutral pillboxes stand in the middle band. Each shoots the nearest tank it
can see within 8 tiles for 15, every 2 seconds, and two shells kill it.
Under the world a duel is 1,200 steps, two minutes. Roads, water, the
indirect gun, drones and the economy are not in the arena; the forest and
walls are, with `FOREST=1`.

| Build | Inputs | Outputs | Weights at H=32 | At H=48 |
| --- | ---: | ---: | ---: | ---: |
| `make` | 32 | 3 | 2,211 | 4,083 |
| `make HYBRID=1` | 35 | 4 | 2,340 | 4,276 |
| `make WORLD=1` | 52 | 3 | 2,851 | 5,043 |
| `make WORLD=1 HYBRID=1` | 55 | 4 | 2,980 | 5,236 |
| `make WORLD=1 HYBRID=1 FOREST=1 NAV=1` | 64 | 6 | | 5,766 |

The twenty world senses come after the old ones: a ray each for
pillboxes, the nearest pillbox's bearing, nearness, readiness, health and
whether it has the tank in its sights, and the tank's own shells and
reload. `gens.tsv` gains four columns after its twelve: the pillbox damage
the learner took a duel in hits, the pillboxes it destroyed, the shells it
fired, and the share of those that struck.

**Widening.** A state or a champion of a smaller net loads into a larger
build. Every new weight starts at zero, so the new inputs reach nothing and
the new hidden units add nothing, and the old net plays exactly as it did.
Mutation then wakes the new weights. A hybrid island's state goes on as
`make WORLD=1 HYBRID=1 H=48` with `--load`, and its generations are kept. A
larger net never loads into a smaller build. A world build saves its state
as v3, which records the shape. The other builds still save v2, which the
program before this one can read.

**The forest and walls.** `make WORLD=1 FOREST=1` adds treadcore's forest:
six groves that slow a tank, stop a flat shot and hide a tank deep in them.
It adds walls too, three bars in a training arena and up to twelve in a
gauntlet file. A wall takes the shells that stop on it, and at 90 gone (two
hits) a gap of three tiles opens where they struck. Treadcore's walls fall
the same way since its game 9: two flat shots aimed at a wall tile open a gap
two tiles wide, for a tank a tile and a half wide where crucible's is two.
A pillbox shot to rubble is taken by the tank that drives onto it. A forest
arena's fitness adds the game's score: a kill, a capture, ground held.

**The gauntlet and its tasks.** `--gauntlet DIR` plays treadcore's gauntlet
files (their words: tanks, pillboxes, terrain, brains, expectations) on the
card. Each file is played `--gauntlet-runs` times on its own dice; with two
champions the runs are paired (McNemar's count of runs only one passed).
`--tasks DIR --task-p P` gives a share P of training's warps one of those
files as a task instead of a duel, the same task for every net in a
generation, paid by passing it and by its progress toward its goal.

**The maze.** `make ... FOREST=1 NAV=1` gives the net nine more inputs and
two more outputs:

- a route sense: the bearing and length of the way to its goal, by a
  breadth-first wave over a 32 by 32 grid made only when the line of sight
  is shut, and whether the goal is walled off;
- three arcs of its own motion over 1.5 s;
- two numbers it writes and reads back at the next step.

Under `HYBRID=1` its rules run an errand along the route, as treadcore's
Commander does: round a wall to an enemy, to a pillbox's gun range to shell
it, onto rubble or a point (`ERRAND=0` builds the old script). The gauntlet
files N0 to N3 ask for the route alone (`ends_near`), and M0 to M3, B1 and
the takeovers T1 to T3 for more.

**The camp.** A gauntlet or task file may be a chain of `[[stage]]`s, each
one of three goals: reach a point, take a pillbox, or destroy one. A pillbox
marked `dormant` rises only when the stage that spawns it begins. A stage
pays its reward, twice it when done at once, falling to the reward itself
at its `quick` seconds. The camps are K1 (a beacon, then two castles), K2
(corridors with many ways, two beacons, a castle) and K3 (a corner, then a
walled castle).

**The last chance.** A camp file's `last_chance = p` gives the learner a
second life: killed before the last stage, it rises once, whole, where that
stage began, with its memory kept and the castles left as they stand, and
every stage it does from then pays `p` of what it would have. The three
camps say 0.5. A pass is still every stage done on the first life, so the
gauntlet asks the same question with or without it; the last chance is what
training learns from a fall, where before a run that died taught nothing
past the stage it died in.

**Traces.** `--trace OUT --champions C` writes duels step by step for
orrery's montage. `--trace-scen FILE` writes runs of a gauntlet file instead,
for its maze films and footage. A camp's castle is written where it will
rise, and as not risen (-999) until it does. `--trace-yardstick` sets every
traced duel against the yardstick (the same start, the same fixed foe), and a
scenario's step carries the camp's stage and pay so far (its last float), for
orrery's trial films (`tools/report/gen_trial.py`).

**The economy** (3 December 2026). A gauntlet or task file may name the
game's economy, by treadcore's numbers, and a file that names none of it plays
as before: `[[tank]] shells = N` (the gun's load at the start), `[[depot]]`
(rearms a shell a second and mends 4 armour every half second within 2 tiles,
and smelts ore brought within 3), `[[ore]] stock = N` (6 s stood on it for 4
ore, 8 carried at most), `[[pellet]]` and `[[pellets]] from to every` (paid
once each), `expand = N` (every N ore delivered raises the learner's next
dormant pillbox), `hold_pays` (its own pillboxes pay the game's hold), `vest
= S` (a capture pays only once held S seconds, once a run: 125 is the game's
even point, where holding pays at least what trading would), and the stage
goals `deliver` (ore) and `arm` (shells), which the route steers to.

**Ammo, and taking the house** (3 December 2026; Paul: "can the tanks have
some way to get resources and ammo . such that they could possibly take out the
inner pillbox, and base"). `[[ammo]] offset shells = N` is a crate (6 shells,
at most 8 crates), taken within 1.2 tiles while the gun has room for it;
`ammo_pay = P` pays P for every shell gained, from a crate or a depot, so a
full load from empty (24) pays 24P (0.72 at 0.03, under one stage's 1);
`smelt` turns the ore delivered into the learner's depot's stock, one ore a
shell, and a depot with stock rearms a second shell a second (two a second, not
one). `GUARD_FIRST` (on; `R_GUARD_FIRST=0` as before): with a pillbox for its
goal, a tank that sees a live enemy within the gun's reach in a clear line
fights it first. `ANTI_SPIN` (on; `R_ANTI_SPIN=0` as before) is the gate's
watchdog: once the tank has driven 2 tiles since it was set down, when the rules want
way made (speed past 0.3) and their own turn would not pivot (0.6 or less), but
the net's correction turns past 0.6 while the tank makes under 1 tile a second,
for 1.5 seconds (half again a turn right round at 3 rad/s), the gate is held
shut for 2 seconds and the rules drive the tank out. Without the first
condition it broke T3 (take the ground and hold it, 256 of 256 to 0): there the
nets turn on their spawn and never fire, and their own pillbox kills the raider;
held shut, the rules fired at the raider 25 tiles off and the shells, dying at
10 tiles, felled their own pillbox. A tank that has not set out is not stalled;
and armed by speed alone, a half tile's roll at the start woke it (T3's run 5).
On orrery's trial maps (twelve generations of the maze home, 8 runs each, 180 s):
on the empty gun, where most generations armed and then spun on one spot, every
generation now passes three of its four stages in every run; on the siege,
seven generations take the house in 15 runs, where one took it in two. Every
gauntlet file holds main's share (0.844 against 0.844), T3 included.

**Endless, and dropped crates** (3 December 2026; Paul: "when the pillbox is
taken down, a second appears somewhere else. infinatly ... when a tank is
killed. its resources are dropped on the map like crates"). `endless = true`
with `[[site]] offset` places and `take_pay` (2): once the camp's stages are
done, the pillbox taken stays the learner's and pays, and the next, the other
side's, rises at the next site in turn with its guard beside it, risen whole if
it fell; the run goes on to its time; the learner rises at its depot whenever
it falls, and under 40% armour mends there before the next. `drops = true`: a
tank that falls leaves a crate of its shells (and the learner's ore), taken as
the crates are. treadcore's game 13 drops crates the same way. A trace's step is
40 floats: the 22 of before, the pillboxes' places, three crates and the
endless takes. Every gauntlet file reads as before.

**Ready before the fight** (`READY`, on; `R_READY=0` as before; 3 December
2026, the empty gun's fourth stage). On orrery's P3 every generation armed,
fetched the refugees and delivered its ore, and none took the house: it left
the delivery with 40 armour, the castle's first shell (45) ended it before it
fired, and its last chance rose with the file's load, no shells, and drove
back to the gate with an empty gun. Now, going for a pillbox that stands
(a `take` or `destroy` stage, or an endless file's next one) in a file with
a depot of its own, the learner goes home first when the living guard's one
shell would end it (armour at or under 45) or it has 4 shells or fewer
(treadcore's Commander's `LOW_SHELLS`), and goes on with 90% of its armour
and a full gun. It goes out of a fight, never from one: a guard alive, in the
gun's reach, seen and in a clear line (where `GUARD_FIRST` fights it) holds
it where it is. Only the route goes home; the run's progress is still measured
to the pillbox. Two forms failed first: turning home at the castle's first
shell, it never fired back, and P4's house fell in no run (15 before); going
home from rubble it had made with 4 shells, it fell on the way (three of
P4's 15). As built, on orrery's trial maps (twelve generations of the maze
home, 8 runs each): the empty gun's house is taken in 80 runs of 96, by
eleven generations (none before); the siege's in the same 15 runs as before;
the endless siege's pillboxes 68 times (32). The house falls a life at a
time: the castle traded down, the learner mended and rearmed, the castle
not. A file with no depot of the learner's plays as before, so every
gauntlet file reads as main's to the bit.

**The route's cost** (`ROUTE_NEAR_ONLY`, on; `R_ROUTE_NEAR_ONLY=0` as before;
3 December 2026; Paul: "fix the speed"). Since crucible-pac's merge the GPU
islands' generations played 55 to 85 s, against 14 to 15 before: the hull's
route (`CLEARANCE`) asked 694 million hull tests a generation, 20.9 billion
samples, each sample against every wall, pillar and grove. The hull's test now
asks each of them only at the samples along its own stretch of the line (its
box grown by the most room any sample asks; a circle's chord), and the arena's
edge at the first and last sample only (the inside of a box along a line is one
stretch); the arcs and NEAR's whiskers ask only the walls and pillars within
their reach; the tank's own room is worked out once for the straight test and
the route; and NEAR's bend is worked out again only when its waypoint, goal or
field changes. The same samples and the same tests: every gauntlet file and
the pac-maze's traces are main's byte for byte, and one generation of the
islands' own run plays in 44% less time (boburner 194.3 s to 108.1 s;
whitewolf 160.3 s to 90.5 s). A route kept between NAV_SENSE steps was tried
and dropped: the tanks drove to a waypoint that no longer moved ahead of them,
and slowed through the pac-maze's turns (3.00 tiles a second to 1.50).

**The hull's route** (`CLEARANCE`, on; `R_CLEARANCE=0` is the old route).
The maze's waypoint is one the whole hull can drive to straight: within the
gun's reach a line of no width to the goal, as before; then the goal, the
farthest cell down the field, or the best cell in sight, each asked first
with a margin and then for the hull alone; two tiles out of a wall for a hull
that overlaps one; and else the old route exactly. A grove's core is no way.
On orrery's pac-maze the generations spent 69 s of 120 pressed on walls with
the old route and 7.7 s with this one, and every gauntlet file holds its
share (mean 0.844 against 0.840).

**The closest radius** (`R_NEAR=1`, with NAV). Seven senses after the maze's:
five whiskers over the front half and the route's next bend. Two nets of H=48
must fit 48 KB of shared memory, and 71 inputs is the most that do. A 64-input
net loads widened and plays as it did.

**One net** (orrery's `docs/one-net-plan.md`). A champion may be a `TCNET2`
file (eight bytes of magic, the spec's version, NIN, H and NOUT, then the
weights) as well as the bare weights; `--parity-net FIXTURE OUT` runs `think`
on a fixture from `treadcore-brain`'s `onenet.rs`, which computes the same net
on the CPU (equal to 2.83e-7 over 1,000 inputs).

Paul Richeson, 2026. MIT.

**The census** (orrery's *Where the Tank Looks*, M1; LR 169). Built with `R_CENSUS=1` (never a training build),
`--gauntlet DIR --champions A.bin,A.bin@rays:zero+compass:sight,... --gauntlet-seed S` plays each champion through
the gauntlet on the same runs, its senses altered by the switches after `@` (GROUP:OP[=V] joined by `+`; groups rays,
prays, body, compass, rules, slot, route, arcs, memory, near, whiskers, world, nav, or "a-b"; ops zero, hold=V,
scale=A, offset=B, noise=S, stale=K, compass:sight, rays:turn=K, rays:shuffle=SEED, rays:mirror), and writes each
against the first, paired (`PAIRED` and `PAIRED-ITEM` rows). With no switch it plays as a training build does.

**ATTEND** (orrery's *Where the Tank Looks*, A2-A6; LR 170). Built with `R_ATTEND=1` (needs NAV and NEAR), every
net is an ATTEND-plus: the 71 senses as tokens with bearings, four heads of latent attention and a cache of 8
moments, then today's tail on the 71 inputs and the heads' 32 (8,298 genes). An MLP champion, milestone, import,
migrant or state is expanded as it is read and answers exactly as before; ATTEND files are bare genes or TCNET2
spec 2 over (71, 48, 6), and an ATTEND state is kind 3. `--parity-attend FIXTURE OUT` runs orrery's
`tools/report/attend.py fixture` through the card. The heads start at temperature `ATTEND_T0` (4.0, until Paul's
range).

