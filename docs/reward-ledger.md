# The Reward Ledger: What Pays Today, Where the Two Trainers Differ, and the Small Rewards Proposed

*Paul Richeson · 17 December 2026 · the small proving ground branch*

Paul, 17 December 2026: "In fact we need a better way to measure success and rewards, at least show it on
screen. We should know what small actions give rewards. Even things like chasing an enemy can have an
incentive." And: "If the AI net is not yet confident to chase or go to the next step, we can hand-hold it.
Those hand-holds are like bumper lanes in bowling: we want to start really easy by making trails of rewards
such that quick expansion is rewarded, in addition to fighting with the direct cannon (attrition scenarios)."

This page lists every reward counted today, in both trainers. **No weight is changed by this branch.** The
proposals in sections 3 and 4 are for Paul to decide.

## 1. Treadcore's census score (one seat, one match)

`source/treadcore-brain/src/ledger.rs`: `score_terms` then `reward_terms`, summed in that order. The weights
are `ScoreWeights::default()`, which is `from_long_game(0.5)`, the census's weights (`census_weights`). The same
terms are what `REWARD_LOG` writes and what the window's rewards panel (`I`) shows.

| Term | Weight | The action that earns it |
|---|---:|---|
| win | 10 | the seat's team wins the match |
| kill | 1 | a hostile tank destroyed by the seat |
| death | -1 | the seat's tank destroyed |
| held | 2 x share | ground (live structures) held, as a share of the match's seconds |
| build | 0.5 | a thing built (wall, pillbox, works, road post) |
| road | 0.05 | a road or bridge tile laid |
| castle | 3 x share | a gun among walls held, as a share of the match |
| advance | 0.25 | a new nearest approach to an enemy base, a step at a time |
| tow | 1 | a pillbox towed forward |
| forward build | 0.5 | a build 20 or more tiles out from home |
| advance stage | 3 | a stage of the 90 s advance after a capture |
| full sortie | 0.5 | leaving a base with shells near full, after a trip that fired |
| low return | 0.5 | coming back to a base with 25% shells or fewer |
| rotation | 0.75 | coming home to a base other than the one left |
| base entry | 0.5 | a visit inside an enemy base |
| raid | 1.5 | a mine laid over the line, and home alive |
| mine hit | 1 | a hostile tank caught by the seat's mine |
| direct hit | 1.5 | the seat's direct shell hits a hostile tank |
| pillbox damage | 1.5 | a whole pillbox's health of damage to hostile pillboxes |
| neutral taken | 3 | a pillbox neutral at the start, taken |
| enemy taken | 6 | a hostile pillbox taken |
| defend | 1.5 | a kill near a pillbox of the side |
| all neutral | 15 | every neutral pillbox held at once (once a match) |
| repair | 0.25 | a pillbox or structure repaired |
| wood near | 0.2 | a load of wood felled near a base |
| pillbox life | 3 | the team's guns' mean life, as a share of the match |
| turret longest | 2 | the longest-standing gun's life, as a share |
| turret kill | 1 | a kill by a pillbox of the team |
| turret rate | 2 | the pillboxes' kills per ten pillbox-minutes |
| guns ready | 3 | the share of the base's guns ready, averaged over the match |
| *crates taken* | *0 (counted only)* | *a crate taken (new on this branch: in REWARD_LOG and Outcome, not in the score)* |

The game's own scoreboard (`rules.rs`) is separate: a kill 100, a capture 25, a held structure 2 every 10 s.

## 2. Crucible's fitness (`crucible/src/crucible.cu`)

| Term | Duel weight | Task weight | The action that earns it |
|---|---:|---:|---|
| dealt | +1 a hit | +1 a direct hit | the learner's direct hits, plus lobbed damage in hits (45 armor = 1) |
| taken | -1 a hit | -1 a hit | armor lost, in hits |
| pillbox fire taken | (in *taken*) | -0.33 a hit | a pillbox's shell on the learner |
| win / loss | +2 / -2 | | the other tank dead / the learner dead |
| draw | `--draw` (-1) | | neither dead at the end, or a stall |
| aim | 0.5 x share | | facing the enemy within its reach, a share of the steps |
| kill (`SCORE_KILL_W`) | +1 | +1 | the other tank destroyed (forest builds) |
| capture (`SCORE_CAPTURE_W`) | +0.25 | +0.25 | a pillbox taken (vested, with `vest`) |
| hold (`SCORE_HOLD_W`) | +0.02 / 10 s | +0.02 / 10 s | a pillbox of the learner's standing |
| pass | | +3 (`TASK_PASS`) | the task's goal met |
| progress | | up to +1 | the share of the route to the goal closed (along the route, not the crow's line) |
| camp stages | | `reward` each, doubled if quick | a stage of the camp done (task file) |
| pellets, ore, ammo | | 0.05, 0.25, 0 | the task's economy (task file) |
| endless take | | +2 (`take_pay`) | an endless task's target taken |

## 3. Where the two differ

1. **A hit is worth 1.5 in the census and 1 in crucible, but crucible also takes 1 off for each hit taken;**
   the census charges nothing for armor lost short of a death (-1). A net trained in crucible trades hits
   evenly; the census rewards trading hits as long as the tank lives.
2. **A pillbox taken is 3 (neutral) or 6 (hostile) in the census and 0.25 in crucible,** 12 to 24 times
   less. Crucible pays the game's scoreboard (25 of 100); the census pays its own.
3. **The win is 10 in the census and 2 in crucible;** crucible pays a kill twice (+2 win, +1 kill).
4. **Expansion pays only in the census:** advance, tow, forward build, stages, sorties, rotations, entries.
   Crucible's duels have no base to leave; its tasks pay progress to one goal. On the proving ground's first
   game (section 6), expansion was the larger part of every team's score.
5. **Building, roads, repairs, wood, guns' life pay only in the census;** crucible's tank does not build.
6. **Aim (facing the enemy) and the draw's -1 pay only in crucible.**
7. **Crates pay in neither:** a crate taken refills the gun and the squad, which may pay later, but is not
   itself counted (it is counted now, at weight 0).

## 4. Proposed small-action rewards (for Paul: none is built into a score)

Each is a count the Tally could keep, with a suggested weight (a kill is 1) and the way a net could farm it.

| Reward | Suggested | What earns it | How it could be gamed | The guard |
|---|---:|---|---|---|
| chase | 0.02 a tile | closing distance on a hostile tank that is moving away, within 2 x direct reach | two tanks oscillating near each other | pay only while the target's own speed is away, and only up to the tile it was first seen at; at most 2 a minute |
| crate taken | 0.1 + 0.02 a shell | a crate's contents taken into an empty load | tanks dropping crates for each other | pay only for map crates and enemy crates (not the side's own `from`) |
| breach | 0.5 | a wall tile broken that opens a route to a crate, pillbox or base not reachable before | breaking every wall | pay only when `map.route` to a target was empty before and not after |
| cache opened | 1 | a walled crate taken | none beyond the breach's | once a crate |
| hold the road | 0.01 / s | standing on a road tile within 10 tiles of a contested crate or bridge, alive | parking | half-life: pays 10 s, then nothing until the tank leaves and returns |
| hits avoided | 0.1 | a hostile shell that lands within 2 tiles and misses, while moving | standing in fire on purpose | pay only while armor is above half and the tank is moving; capped at the hits taken by the team's mean |
| first contact | 0.3 | the first sighting of each hostile tank by the team | none | once a hostile a life |
| depot touched | 0.5 | first visit to a neutral depot | none | once a depot a match |
| ore delivered | 0.1 an ore | ore brought to the side's smelter | ore ping-pong between tanks | count at the smelter only |

## 4a. The fortress (counted on this branch; not in the score)

Paul, 17 December 2026: "A major reward for a complete fortress (a depot with walls and roads and 4 pillboxes in
a shape); it should provide a per-second (very small) trickle reward for keeping them." And: "The reward trickle
is proportional to the road."

**What counts** (`ledger.rs fortress_at`, the rules' capped castle of four with a tolerance): a depot of the team
with 4 live pillboxes of the team within 7 tiles, all round it (no gap between their bearings over 180 degrees;
the castle's widest is 148); 8 or more wall or concrete tiles 3.5 to 6.5 tiles out (the castle's curtain is about
11); 3 or more road or bridge tiles within 8 tiles. The tally checks once a second and records "complete" when
it first holds and "lost" when it stops (`Tally::fort_events`).

**The road's worth** (`fortress_link`): 1, plus 1 for each other site of the team (a depot, a structure, a
pillbox outside the fortress's guns) within 2 tiles of the road network joined to the fortress's road, at most 8
more. A blob of paving joins nothing and pays nothing; a long road pays only when it reaches somewhere.

| Reward (proposed) | Weight | Count |
|---|---:|---|
| fortress complete | 5 (half a win) | each time a team's fortress first holds (every seat of the team) |
| fortress kept | 0.005 | each second kept, times the road's worth (alone: 3 over ten minutes; linked to three sites: 12) |

Both are in `Outcome` (`fortresses`, `fortress_s`, `fortress_link_s`, `fortress_first_s`) and in REWARD_LOG's last
two columns; neither is in the census score, whose lines are unchanged.

## 5. Bumpers: the hand-holds, how they fade, and the curriculum

The bumpers are shaped rewards that lead a net to the next real reward before it would find it alone.
Shaping by a potential (Ng, Harada and Russell) keeps the best policy unchanged; trails of crates are a
potential laid on the ground: they are worth taking only on the way to something.

**The hand-holds.**

1. **Trails** (`scripts/proving64.py --level 3..0`): small crates (a shell and an ore) every 3, 5 or 8 tiles from
   each base to its nearest neutral depot, pillbox, walled cache and the meeting ground. The checked-in
   `maps/proving64.map` is level 2 (44 trail crates; level 1 has 32, level 3 has 82, level 0 none). The four caches
   and ten prize crates stay at every level.
2. **Chase** (section 4): 0.02 a tile closed on a retreating hostile.
3. **Expansion steps:** the census's advance (0.25), base entry (0.5), forward build (0.5), and the proposed
   depot touched (0.5).

**How each fades.** A bumper's weight is multiplied by `1 - c`, where `c` is the net's confidence on that step:
the share of the last 32 matches (or crucible episodes) in which the seat reached the step's real reward
without the bumper's help, or, for a net with a gate output, the gate's mean on that kind of decision.

- Trails: drop a level when `c` passes 0.6 for the step the trail leads to (level 3 -> 2 -> 1 -> 0); raise a level
  when the census's pass rate on it falls below 0.3 for two reads. The ground is otherwise identical at every
  level, so the census reads the same map.
- Chase: fade to 0 once the net's kills per chase-start pass the rules bot's (the bumper is no longer needed
  to start a chase).
- Expansion steps: these are already in the score; a curriculum would hold them at full weight and fade only the
  proposed depot touched.

**The order of the curriculum.**

1. **Expand:** level 3 trails, start to neutral depot and ore; the step passes when the seat reaches the depot
   within 60 s in 80% of matches.
2. **Take a pillbox:** level 3 trail to the nearest neutral pillbox; passes at a capture in 60% of matches.
3. **Chase:** chase bumper on; passes when the seat's direct hits a match reach the rules bot's.
4. **The fortress:** after expansion and the first pillbox, before attrition: it needs the depot taken and four
   pillboxes, which steps 1 and 2 teach, and a fortress held is the safe home that attrition fights out from (a
   tank that loses a duel near it is covered by four guns). Its trickle, scaled by the road, is the bumper that
   says "build and link", for the net as for the rules.
5. **Attrition:** the meeting ground by the centre bridge, trails at level 0, chase off; the census score alone.
6. **The cache:** a walled crate; the breach is the step (proposed breach and cache opened).

**For the net.** The net has no build outputs today: the rules build. To take over building it would need, as
senses, the fortress's state (guns round the depot, walls, the road's worth), the nearest unfinished fort slot and
the squad's material; and, as outputs, a build choice (wall, pillbox, road) and a place relative to the depot (one
of the castle's slots). The fortress trickle is then what tells the net what it tells the rules.

## 6. Measuring it: the score over time

- `REWARD_LOG=FILE` (and `REWARD_LOG_EVERY`, 5 game seconds) makes `brain_census` write every seat's terms over
  the match; `scripts/reward_chart.py FILE OUT.png` draws a panel a team: the score a seat and its four parts
  (fight, expand, hold, build), and the team's crates, kills and deaths.
- On screen, `I` shows the same terms for the window's seat and its team, the feed of each change, and the line of
  the score over the match.

The first game on the proving ground (seed 0x7eadc0de, 600 s, 16 seats, level 2) scored 41.7, 27.5 and 49.2 a seat
for the three teams; 86 kills (the aggro seat's one included); 202 crates taken. Expansion was the largest part of every team's score; the fight
terms (direct hits, kills less deaths) stayed near zero, which is the attrition step's work to change.

## References

[1] A. Y. Ng, D. Harada and S. Russell, "Policy invariance under reward transformations: theory and application
to reward shaping," in *Proc. 16th Int. Conf. Machine Learning (ICML)*, 1999, pp. 278-287.

[2] Y. Bengio, J. Louradour, R. Collobert and J. Weston, "Curriculum learning," in *Proc. 26th Int. Conf.
Machine Learning (ICML)*, 2009, pp. 41-48.
