# The Brain, Part 1 of 12: The Old Brain Reviewed, a Weighted Design, and a Prototype Measured Fairly

*Paul Richeson · Lab Report — IEEE Format · 17 to 18 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Part 1 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 1 to 23, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

<!-- form:g1 -->

!html(treadcore-brain-1/form/g1.html)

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

!html(treadcore-brain-1/form/seal.html)

**TL;DR.** treadcore's bot brain of 17 October, ladders with 22 tunable weights, was reviewed against 24 sources and rebuilt in a day as one weighted design with every part behind a switch. The census that judges it was found biased by about six points a seat and made fair; measured fairly, no new part was outside the noise, so only the capped castle became the default, by Paul's choice.

**Question.** What was wrong with treadcore's bot brain on 17 October, what was it rebuilt to, and could a fair census show any of the new parts helping?

**Summary.** On 17 October the brain was 8,458 lines in eight files: a stack of first-match ladders, each tank deciding alone, 20 times a second, on its own full copy of the world, with 22 tunable weights, all in combat (findings L1 to L8). Reviewed against 24 sources read in full, from utility systems and Killzone 3 to Spring's AIs and Lanchester's square law, it was redesigned as one scoring pattern on shared team memory: a team board at 1 Hz, a small mind per tank, every number a named weight and every part a switch. It was built the same day as step 12, each part off by default; by the evening the brain was 12,566 lines in 17 files, with 76 weights and 17 switches. A null run showed the trial seat itself worth about six points a seat (12.66 against 6.44), so the census was made fair, every team taking the trial seat once a seed. Measured fairly, the capped castle (+0.72 a seat), smoothing (−1.92), bridge jobs (−0.70) and the duck (−0.51) were all inside the noise; the capped castle became the default by Paul's choice, and the rest stayed off. A dodge of direct fire was shown impossible: a shell is in the air 0.25 s, and a turning tank strays about 0.4 tiles, inside the 0.8-tile hit radius. So the duck denies the shot instead. The status became codes, and 74 comparisons in the brain that would panic on a NaN, and 19 more in the window and the simulation, became total_cmp.

!html(treadcore-brain-1/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later sections of the book changed much of what this part set. On 19 October the (1 + lambda) tuner of Section 8 was found to select noise, and SPSA was recommended in its place (Section 40, part 2). On 20 October the switch smooth was retired for a weight, w_smooth, 0.05 by default (Section 46, part 3), later split into four choices of its own (Section 157, part 12, 13 November); and under Section 54's new rule that a part lands on, Section 55 turned on the eleven parts this part left off, from the team board and the base cycle to the escort, bridge jobs, the duck and the posture: every switch on by default (part 3). On 24 October team_rotate went off again (Section 76) and the front read's weights went to 0 (Section 75, both part 4). On 2 November the wingman's five constants became weights (Section 127, part 9), answering part of finding L1. On 2 December the capped castle's road pillboxes moved to where the placement planner puts them, with no measurable effect over 55 seeds (Section 161, part 12). And the scripted brain no longer plays alone: a small learned net drives beside it, and on 4 December the book locked the net M0083 and its 71 senses as the anchor (Section 168, part 12), as orrery's *The Net, Explained* (7 December 2026) tells.

<!-- /form:update -->

**Abstract.** A lab report on the bot AI (`treadcore-brain`) as it stood on 18
October 2026, the research it was reviewed against, and the design it
is being rebuilt to: one weighted, tunable decision pattern on shared
team memory, memory and compute first. The same report, with its two
diagrams drawn, is the shared document
[Treadcore: Status Update & Brain AI Lab Report](https://claude.ai/code/artifact/97f399bf-9abe-4094-a060-6a9666f273bd);
this file is the copy that lives with the code. The work it plans is
step 12 of `ROADMAP.md`.

<!-- form:g2 -->

!html(treadcore-brain-1/form/g2.html)

<!-- /form:g2 -->

**How to read it now.** Sections 1 to 10 are the review and the design
of 17 and 18 October. Section 2, the brain as it stood then, is
**archived in place**: it is the baseline every later number is
measured against, and the improved prototype has replaced it. Sections
11 to 19 are the record of building the design, a step and a census
at a time. Section 20 is the brain as it stands now. Which old methods
were archived, and which still run with an improved challenger
switched off, is the register `archive/BRAIN-METHODS.md`.

<!-- form:g3 -->

!html(treadcore-brain-1/form/g3.html)

<!-- /form:g3 -->

<!-- form:b1 -->

!html(treadcore-brain-1/form/b1.html)

<!-- /form:b1 -->

Five conclusions, numbered so the rest can cite them:

- **C1.** The brain is a stack of first-match ladders with 22 tunable
  weights, all in combat; each tank decides alone, on a full copy of
  the world, twenty times a second (section 2, findings L1 to L8).
- **C2.** Step one is memory: static map facts, one shared team board
  per team at 1 Hz, a small fixed mind per tank; parameters as one
  flat `Weights` array and `Caps` bits; thinks staggered by layer
  (section 5). Nothing else lands before this and a measured
  baseline.
- **C3.** One scoring pattern for every decision: features, response
  curves, weighted products, a confirming selector, a held intent.
  Behaviors plug in as components that can be switched off and
  tuned (section 4), after the utility, Killzone 3 and Spring designs
  of section 3.
- **C4.** The behaviors asked for are components (sections 6, 7, 9):
  fill up, give the base one item and one improvement, road out, and
  escort pillboxes home along the road; a small island is a bad base
  and a priced crossing picks boat or bridge (6 tiles or fewer
  preferred, 20 at most); column on a bridge; desire vectors that need
  several thinks of confirmation, except retreat and dodge; forts,
  fronts and rotation across the team.
- **C5.** Every match records each tank's weights, capabilities and
  seed beside its result; ratings and an offline evolution strategy
  find better weights, and fair fleet roles, by measurement (section 8).

<!-- form:g4 -->

!html(treadcore-brain-1/form/g4.html)

<!-- /form:g4 -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** Our tank game has robot tanks, and each one has a brain: a program that decides what it does. On 17 October we opened that brain and read it. It was a long list of rules, and a tank did the first rule that fit, twenty times a second, each tank working everything out on its own. So we drew a new brain: every choice gets a score, the best score wins, and a tank keeps doing what it chose until something clearly better comes along. Every number in it became a slider. Then robot teams played to test each new piece. First we found the test was unfair: one seat was luckier than the others. We fixed it so every team plays from every seat. No new piece was clearly better yet, so most stayed switched off. (Figs. P1 and P2.)

!html(treadcore-brain-1/form/pass1.html)

**For everyone.** treadcore-brain is the program that drives every bot tank. On 17 October it was a stack of ladders: a fleet commander mustering its fleet every 30 seconds, a Commander in each tank trying about 17 branches in order 20 times a second and taking the first that fit, an inner doctrine aiming the guns 4 times a second, and a tactician scoring targets with 22 weights. The review found eight faults, L1 to L8, among them a full copy of the world for every bot every tick and no shared team memory. Paul's rule turned every either-or into a weight. Step 12 built the new parts the same day, each behind a switch and off: a meter, memory, weights, smoothing, a team board, behaviors and a ledger. The census plays whole matches and scores each team; a part becomes the default only by a fair census or by Paul's choice. (Figs. P3 and P4.)

!html(treadcore-brain-1/form/pass2.html)

**For the engineer.** Each unit think, 4 times a second, scores every action a as U(a) = W[a] × cap[a] × P × G × (1 + m), where W[a] is its slider, 0 to 2, cap[a] its capability bit, P the posture's multiplier, G the geometric mean of its n response curves C₁ to Cₙ, the n-th root of their product, and m = 0.1 the bonus for the action held. A challenger b replaces the held a only when U(b) > U(a) × (1 + h), h = 0.15, two thinks in a row. The advance averages the odds x, from −1 to +1: A becomes (1 − β) × A + β × x, β = 0.3, and the tank presses above 0.35. In a direct shell's flight, t = 0.25 s, a tank at v = 4 tiles a second turning at ω = 3 radians a second strays d = v × ω × t² / 2 ≈ 0.4 tiles, inside the 0.8-tile hit radius. (Figs. P5 and P6.)

!html(treadcore-brain-1/form/pass3.html)

<!-- /form:passes -->

## 1. Method

<!-- form:map1 -->

!html(treadcore-brain-1/form/map1.html)

<!-- /form:map1 -->

Read: `source/treadcore-brain/src` (8,458 lines on 18 October:
commander.rs 2,966, lib.rs 2,150, hop.rs 766, fleet.rs 719, tactics.rs
562, fortify.rs 538, crew.rs 486, rotation.rs 271) and the sim's
`observe` and routing. The key claims were checked against the source.
Nothing was run for the report: every number in sections 2 and 6 to 9
is a code constant or a starting guess, never a measurement. The
measurement is step 12a.

<!-- form:s1 -->

!html(treadcore-brain-1/form/s1.html)

<!-- /form:s1 -->

## 2. The brain as it stood on 17 October (archived)

<!-- form:map2 -->

!html(treadcore-brain-1/form/map2.html)

<!-- /form:map2 -->

> **Archived 18 October 2026: the baseline.** This is the brain step 12
> started from, kept as the development record and as the baseline the
> census measures against. The brain now is section 20; what replaced
> each method here, and what is still current, is
> `archive/BRAIN-METHODS.md`. Findings L1 to L8 keep their numbers,
> since the rest of the report cites them.

<!-- form:s2 -->

!html(treadcore-brain-1/form/s2.html)

<!-- /form:s2 -->

### Who runs, how often

| Level | Code | Rate | Output |
| --- | --- | --- | --- |
| Fleet commander | `crew::FleetCommand` in the Leader's or Builder's Commander | 20 Hz; musters every 30 s | `Request{Muster, Build, Fetch, Haul}` events, pings |
| Commander, one per tank | `commander.rs` `think_map` | 20 Hz | `Vec<Command>` |
| Auto ladder | `auto()`: DefendBase > Fortify > Turrets > Hunt > Expand > Guard | 20 Hz | a goal |
| Wingman | `fly_wing`: Defend > Ahead > Pillbox > Depot > Help > Regroup | 20 Hz, 3 s commit | a Move to a task or wedge slot |
| Doctrine, the inner RuleBot | `lib.rs` `think_map` | 4 Hz (rookies 2 Hz) | drones, bubble, gun; its Moves dropped by `keep_inner` |
| Tactician | `tactics.rs` | each doctrine think | target score, Lanchester odds (ours squared over theirs squared), Mass/Engage/Press, kite |
| Hop | `hop.rs` | each doctrine think | bridge (at most `BRIDGE_MAX` 20 water tiles), boat, landfall |
| Plan, Rotation, Crew | `fortify.rs`, `rotation.rs`, `crew.rs` | 20 Hz | next build item, push and defense points, the job |
| Sim router | `Map::route_by`, A* on 128 x 128 | per Move | a route kept until arrival or Stop |

<!-- form:s3 -->

!html(treadcore-brain-1/form/s3.html)

<!-- /form:s3 -->

```
Fleet commander (Leader or Builder)
   |  one-tick events: Request, Pinged                        (L5)
   v
Commander, each tank, 20 Hz, ~17 branches, first match wins   (L1)
   |  <-- observation: a full world copy per bot per tick --   (L2)
   |  --> commands --> sim router, A* per Move
   +-- Auto ladder (6 rungs)
   +-- Wingman (3 s commit)                                   (L7)
   +-- Crew job (Build / Fetch / Haul)
   +-- Rotation, fortify plan
   +-- Doctrine, 4 Hz (its Moves dropped)
          +-- Tactician (22 weights)
          +-- Hop (bridge <= 20, failures not cached)         (L4)
          +-- Dodge (indirect shells only)
```

<!-- form:g5 -->

!html(treadcore-brain-1/form/g5.html)

<!-- /form:g5 -->

The Commander's branches, in order, first return wins: downed, dodge,
revive, bridge help, shore gather, afloat, chain help, pings and
rally, fleet, crew job, leader takeover, scoot, `needs_home`, goal
dispatch, doctrine guns and drones, alliances.

<!-- form:g6 -->

!html(treadcore-brain-1/form/g6.html)

<!-- /form:g6 -->

### Findings

- **L1. Decisions are first-match ladders.** Weights exist only in
  `Tactics` (22 coefficients); the Auto ladder and the wingman's
  priorities are fixed orders with on/off rungs.
- **L2. Every bot gets a fresh copy of the world every tick.**
  `World::observe` clones every depot, pillbox, structure, player name
  and visible tank (route `Vec` and all) per bot, 20 times a second,
  and runs two 41 x 41 terrain scans with sorts; RuleBot and Defender
  think at 4 Hz.
- **L3. Repeated work.** `auto()` cloned the whole `Plan` and ran
  `add_turrets` on the copy every tick for two yes/no answers;
  `Tactician` built a `Vec<String>` of reasons per candidate; six
  `why` strings and a `doing` string were formatted every tick.
- **L4. A failed bridge search was never cached.** `Map::crossing` is
  a Dijkstra with no heuristic over 65,536 states and 768 KB of
  buffers per call, rerun at 4 Hz while a crossing is over 20 tiles or
  impossible.
- **L5. No shared team memory.** Push points, odds and assignments are
  recomputed per tank; coordination rides on one-tick events, and a
  missed event is a missed job.
- **L6. Lists that never forget.** `given_up`, `depots_given_up`,
  `revive_failed`, Hop's `bad_*` and `no_bridge`, the fleet's `fails`,
  the Defender's `*_tries` grow for the match and are searched
  linearly; what they hold is never retried.
- **L7. Uneven commitment.** `go()` re-issues a Move only on a 1-tile
  shift, 4 s or a stop, but targets that follow a moving thing (wedge
  slots, rallies, kite step-ins, chain help) re-route nearly every
  tick; hysteresis exists in patches (`WING_COMMIT` 3 s, `w_stick`
  0.4, landfall 6 points over 2 s, `ALARM_HOLD` 6 s) with no common
  rule.
- **L8. The economy is reactive.** Trees are felled only when a build
  is short, the squad holds 8; nothing fills up ahead of need, so a
  starved plan turns Fortify off. Rotation balances one tank (refill
  to 90%, at most 25 s), never the team.

<!-- form:s4 -->

!html(treadcore-brain-1/form/s4.html)

<!-- /form:s4 -->

<!-- form:g7 -->

!html(treadcore-brain-1/form/g7.html)

<!-- /form:g7 -->

Also: two resupply latches that disagree (doctrine under 6 shells,
Commander at 4 shells or 35 armor) and the doctrine's can take an
Auto tank over through `hop.send`; direct fire is never dodged before
it lands; a Hunt target given up after 12 bearings is given up for
good; `partial_cmp().unwrap()` would panic on a NaN.

<!-- form:g8 -->

!html(treadcore-brain-1/form/g8.html)

<!-- /form:g8 -->

## 3. Research review

<!-- form:map3 -->

!html(treadcore-brain-1/form/map3.html)

<!-- /form:map3 -->

Every source here was opened and read (the page, the paper or the
source code); what could not be confirmed is marked unverified.

<!-- form:s5 -->

!html(treadcore-brain-1/form/s5.html)

<!-- /form:s5 -->

| Source | Takeaway | For us |
| --- | --- | --- |
| [Baritone ActionCosts](https://raw.githubusercontent.com/cabaletta/baritone/master/src/api/java/baritone/api/pathing/movement/ActionCosts.java), [Settings](https://raw.githubusercontent.com/cabaletta/baritone/master/src/api/java/baritone/api/Settings.java) | Costs in ticks; placing a block costs `blockPlacementPenalty` 20 (about 4 blocks of walking); re-used path costs half, so routes don't flip-flop | bridge or detour as one priced search (6.2); discount the old path (7) |
| [mineflayer-pathfinder](https://github.com/PrismarineJS/mineflayer-pathfinder) | `remainingBlocks` in each search node; a place-move impossible at 0; pluggable cost adders; 40 ms per tick | carry material in the crossing search |
| [Voyager](https://voyager.minedojo.org/) (2023) | LLM-written skills, curriculum, skill library | too heavy at runtime; the curriculum suits offline tuning |
| [Terraria Fighter AI](https://terraria.wiki.gg/wiki/Fighter_AI) | ~132 hand-written styles, no planning; stuck means back up and retry | only a stuck detector, which route refusals give us |
| [Robertson & Watson, A Review of RTS Game AI](https://www.cs.auckland.ac.nz/research/gameai/publications/Robertson_Watson_AIMag14.pdf) (2014) | multi-scale control is the open problem; fixes are a blackboard and a commander-manager-unit chain | the TeamBoard and one arbiter for trees (L5) |
| [Straatman et al., Killzone 3 multiplayer bots](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter29_Hierarchical_AI_for_Multiplayer_Bots_in_Killzone_3.pdf) | commander, squad, individual over an area graph; a plan replaced only by a higher one; influence smoothed in space and time | the template for fleets; islands as areas (9) |
| [Lewis, Choosing Effective Utility-Based Considerations](http://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter13_Choosing_Effective_Utility-Based_Considerations.pdf) | the Infinite Axis Utility System: normalized inputs, curves, multiplied, early exit on zero; commitment bonus, runtime and cooldown against oscillation | the core of section 4 |
| [utilityworlds](https://uintel-ecs.utilityworlds.com/Documentation/TipsAndTricks/Decisions/) | nine considerations at 0.9 multiply to 0.39, so compensate; momentum 1.1 to 1.25 (exact compensation formula unverified) | the geometric mean in 4; m in 7 |
| [Graham, Introduction to Utility Theory](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter09_An_Introduction_to_Utility_Theory.pdf) | curve families; priority buckets | survival above combat above economy |
| [Humphreys, Exploring HTN Planners](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter12_Exploring_HTN_Planners_through_Example.pdf) | compound tasks; re-plan only for a higher method | multi-step jobs (6.1) |
| [Orkin, Three States and a Plan](https://www.gamedevs.org/uploads/three-states-plan-ai-of-fear.pdf) (2006) | costed actions, A* planning; squads re-clustered by nearness | re-cluster fleets; full GOAP is more than we need |
| [Hagelbäck & Johansson, Multi-agent Potential Fields](https://aamas.csc.liv.ac.uk/Proceedings/aamas08/proceedings/pdf/paper/AAMAS08_0269.pdf) (2008) | tank battles; a field peaks at the attacker's maximum shooting distance; own units repel | local stand-off points, as our kite ring |
| [E323AI](https://github.com/Error323/E323AI) (Spring) | income and use as EMAs; stall under 10% of storage, request under 50%, exceed over 90%; toggles at 30/70; build spot = distance + 1000 x threat; threat per domain | trees as a flow; 30/70 bands; land and water threat apart |
| [FAF Supreme Commander AI](https://github.com/FAForever/fa) | base and platoon templates; builders with priority and conditions, re-checked every 13 s | a mission launches when its platoon is full |
| [Shard](https://shard.tomjn.com/behaviours/) | each behavior reports a priority, the highest wins | the component pattern |
| [Pottinger, Coordinated Unit Movement](https://www.gamedeveloper.com/programming/coordinated-unit-movement), [Implementing](https://www.gamedeveloper.com/programming/implementing-coordinated-movement) (1999) | unit priorities, the lower yields; break, pass and re-form past an obstacle | column on a bridge (6.3); the explicit column is game practice, not named there |
| [Emerson, Flow Field Tiles](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter23_Crowd_Pathfinding_and_Steering_Using_Flow_Field_Tiles.pdf) | A* over sector portals, a flow field per sector | sector A* for the strategy layer; flow fields not needed at 16 tanks |
| [Churchill, Saffidine & Buro](https://cdn.aaai.org/ojs/12527/12527-52-16049-1-2-20201228.pdf) (2012) | NOK-AV focus fire; LTD2 = sum of sqrt(hp) x dpf | focus fire; spread damage is worth more, the case for team rotation (9) |
| [Uriarte & Ontañón, Combat Models](https://arxiv.org/pdf/1605.05305) | Lanchester's square law as a cheap evaluation | confirms our odds |
| [UAlbertaBot Squad.cpp](https://raw.githubusercontent.com/davechurchill/ualbertabot/master/UAlbertaBot/Source/Squad.cpp) | simulate, retreat if losing, 100 frames before re-attacking | confirmation for the squad (7) |
| [Liu, Louis & Ballinger, Evolving Effective Micro](https://www.cse.unr.edu/~simingl/papers/publish/CIG2014IMPFMicro.pdf) (2014) | 14 parameters, GA population 20 over 30 generations beat UAlbertaBot at kiting | a small weight vector evolves within a census budget (8) |
| [Avery & Louis, Coevolving Team Tactics](https://www.cse.unr.edu/~sushil/pubs/newestPapers/2010/cec/PID1296853.pdf) (2010) | naval capture-the-flag on islands; the team as one chromosome | fleet role sets as one genome |
| [Lucas et al., Planet Wars tuning](https://arxiv.org/abs/1901.00723) | win/loss tuning is very noisy | fixed seed sets, many matches |
| [TrueSkill](https://www.microsoft.com/en-us/research/project/trueskill-ranking-system/) | mu 25, sigma 25/3, rank by mu - 3 sigma | rate genomes in leagues |

Not opened: the Ontañón et al. 2013 survey (blocked, so its time-scale
split is unverified), the Spring wiki AI pages, KAIK, BA AI, the
Killzone 2 GDC paper, CLOP, MineRL.

<!-- form:g9 -->

!html(treadcore-brain-1/form/g9.html)

<!-- /form:g9 -->

## 4. Design: a weighted decision graph of components

<!-- form:map4 -->

!html(treadcore-brain-1/form/map4.html)

<!-- /form:map4 -->

One scoring pattern at the team and unit levels:

```
Team brain, 1 Hz (posture, jobs, defence points)       Weights and Caps
        | posture, threat                              (sliders, bits)
        v                                                    |
Features, per tank --> Considerations --> Action scores, 4 Hz <-+
(32 values, 0..1)      (curves C(x))      U = W x prod C, masked by Caps
                                                 |
                       Intent (held)  <------ Selector (beat by 15%
                             |                 for 2 thinks)
                             v
Survival bypass ====> Reflex, 20 Hz -------> Commands to the sim
(dodge, retreat)      (desire vectors,              | match result
                       fire gate)                   v
                                              Ledger and tuner --> better weights
```

<!-- form:g10 -->

!html(treadcore-brain-1/form/g10.html)

<!-- /form:g10 -->

The score of an action a:

```
U(a) = W[a] * cap[a] * P[posture][a] * (prod_i C_i(x_i))^(1/n) * (1 + m * [a is current])
```

<!-- form:g11 -->

!html(treadcore-brain-1/form/g11.html)

<!-- /form:g11 -->

W[a] is the action's slider (0 to 2, default 1); cap[a] is 0 or 1
from `Caps`; P is the team posture's multiplier for the action's
component (section 9); the geometric mean keeps a five-consideration
action comparable with a two-consideration one (compensation in its
simplest form); m is the commitment bonus of section 7. A curve C(x)
is linear, quadratic or logistic with four parameters, and those are
sliders too, so one flat `Weights` array holds every number a tuner
may touch.

<!-- form:s6 -->

!html(treadcore-brain-1/form/s6.html)

<!-- /form:s6 -->

<!-- form:b2 -->

!html(treadcore-brain-1/form/b2.html)

<!-- /form:b2 -->

A component is a trait object that does not allocate:

```rust
trait Component {
    const CAP: Cap;
    fn actions(&self, f: &Features, board: &TeamBoard, out: &mut ArrayVec<Action, 16>);
    fn score(&self, a: &Action, f: &Features, w: &Weights) -> f32;
    fn emit(&self, a: &Action, mind: &mut TankMind, out: &mut Vec<Command>);
}
```

<!-- form:g12 -->

!html(treadcore-brain-1/form/g12.html)

<!-- /form:g12 -->

| Component | Caps bit | Actions | Main considerations | From |
| --- | --- | --- | --- | --- |
| Combat | `KITE`, `FOCUS` | attack, kite, mass, press | odds, target score, range, shells | `Tactics`, its 22 weights as they are |
| Survival | always | dodge, retreat, revive | eta, armor, shells | `Dodge`, `needs_home` |
| Economy | `FILL` | fill, give item, give improvement | material, plan gap, forest near | `Plan::next`, fell |
| Roads and crossings | `ROADS`, `BRIDGES`, `BOATS` | lay road, bridge, boat | priced crossing (6.2), supply distance | `hop.rs` |
| Fortify | `FORTIFY`, `TURRETS` | castle item, turret slot, yard | plan state, quiet | `fortify.rs` |
| Haul | `HAULS` | fetch, tow, escort | road to pillbox, crews free | `crew.rs`, `help_chain` |
| Formation | `WING` | wedge slot, column, wing task | leader distance, bridge ahead | `fly_wing` |
| Rotation | `ROTATE` | push point, defense point, swap | team armor spread, point threat | `rotation.rs` |

The team level uses the same pattern with postures for actions. The
reflex layer is not scored: fixed rules at 20 Hz are cheaper, and
survival should not hang on a slider.

<!-- form:g13 -->

!html(treadcore-brain-1/form/g13.html)

<!-- /form:g13 -->

## 5. Step one: memory, parameters, compute

<!-- form:map5 -->

!html(treadcore-brain-1/form/map5.html)

<!-- /form:map5 -->

Work each fact out once per team per think, keep it in a fixed-size
board, and lend it to every tank by reference.

<!-- form:s7 -->

!html(treadcore-brain-1/form/s7.html)

<!-- /form:s7 -->

| Memory | Lives | Holds | Size |
| --- | --- | --- | --- |
| `MapFacts` | the match; updated when a tile changes | island id per tile (`u16`); the island table (area, forest, shore, pads); the crossing cache `(from, to) -> Option<tiles>`, failures included (L4) | ~40 KB |
| `TeamBoard` | per team, rebuilt at 1 Hz | 16 x 16 sector grids of 8 x 8 tiles (threat, strength, territory, forest left); the job board (persistent jobs, L5); the defense-point roster; the road graph | ~8 KB |
| `TankMind` | per tank | the intent and its score, desire vectors, confirmation counters, recent memories with expiry ticks (L6) | under 1 KB |

Parameters: `Weights([f32; N])` named by a `W` enum and lent as
`&Weights`; `Caps(u64)`, one bit per capability, a capability off is
never scored and costs nothing; `Features([f32; 32])` per tank per
think, read by pure scorers `fn(&Features, &Weights) -> f32`. The
Observation stops being a per-bot copy of the world: one fog-filtered
snapshot per team per tick, or a borrowed view with a vision mask.

<!-- form:g14 -->

!html(treadcore-brain-1/form/g14.html)

<!-- /form:g14 -->

Scratch: each bot reuses its buffers (A*, crossing); status strings
become codes formatted only when the HUD asks; the plan answers
`turret_slot` and `yard_left` without a clone (L3).

<!-- form:g15 -->

!html(treadcore-brain-1/form/g15.html)

<!-- /form:g15 -->

<!-- form:b3 -->

!html(treadcore-brain-1/form/b3.html)

<!-- /form:b3 -->

| Layer | Rate | Staggered by | Work |
| --- | --- | --- | --- |
| Reflex | 20 Hz | none | dodge, retreat trigger, fire gate, desire vectors, hold the command |
| Unit | 4 Hz | `tick % 5 == seat % 5` | score ~12 actions, choose the intent, at most one Move |
| Team | 1 Hz | `tick % 20 == team * 6 % 20` | rebuild the board, post jobs, assign roles and points, pick a posture |
| Strategy | 0.2 Hz | one team a second | sites, road plans, the front, crossings (cached) |

Measure first: per-layer timers and counters in the census runs
(thinks, Moves, A* calls, crossing calls, allocations), reported as
microseconds per bot per tick, before and after each change.

<!-- form:g16 -->

!html(treadcore-brain-1/form/g16.html)

<!-- /form:g16 -->

## 6. Behaviors to add

<!-- form:map6 -->

!html(treadcore-brain-1/form/map6.html)

<!-- /form:map6 -->

<!-- form:s8 -->

!html(treadcore-brain-1/form/s8.html)

<!-- /form:s8 -->

### 6.1 The base cycle (L8)

1. **Fill.** Shells and armor at the depot; the squad to its 8
   material from the forest nearest the base, from the board's forest
   grid.
2. **Give one item.** One plan item at the base, chosen by utility,
   so the plan never starves while the fleet is out.
3. **Give one improvement.** Mend the worst pillbox, a mine on the
   moat, works on a pad; 11g's upgrades fill this slot when decided.
4. **Connect.** Road toward the nearest established friendly base or
   pillbox not yet joined to ours, planned once by the strategy layer
   (grass 1, forest 1 and a fell, water a bridge's price), kept on the
   board as road jobs any tank can lay.
5. **Mission.** When a road reaches an outlying pillbox, an escort job:
   two haulers on the `Tow` chain, the rest in column screening the
   threat side; the pillbox comes home along the road and is set in
   the castle while it has fewer than its two inside and one on the
   road, else at a post along a road between bases, never at a
   junction (section 10, the castle rule).

<!-- form:s9 -->

!html(treadcore-brain-1/form/s9.html)

<!-- /form:s9 -->

Weights `w_fill`, `w_give_item`, `w_give_upgrade`, `w_connect`,
`w_escort`. A threat at base skips the cycle, as today.

<!-- form:g17 -->

!html(treadcore-brain-1/form/g17.html)

<!-- /form:g17 -->

### 6.2 Islands, boats and bridges

A base site's score:

```
S = w_forest * min(1, F_island / F_need) + w_pads * P + w_choke * K
    - w_small * max(0, 1 - A_island / A_min)
```

<!-- form:g18 -->

!html(treadcore-brain-1/form/g18.html)

<!-- /form:g18 -->

F_need is what the plan will ask for (castle, turrets, yard, roads
out) in trees at 4 material each; A_min a tunable area. A small island
with few trees scores low.

<!-- form:g19 -->

!html(treadcore-brain-1/form/g19.html)

<!-- /form:g19 -->

<!-- form:b4 -->

!html(treadcore-brain-1/form/b4.html)

<!-- /form:b4 -->

A crossing is priced both ways, with scarcity s = F_need / (F_reachable + 1):

```
C_bridge(L) = L * (1 + s) + k_long * max(0, L - 6)^2
C_boat      = c_boat * (1 + s) + t_launch
```

<!-- form:g20 -->

!html(treadcore-brain-1/form/g20.html)

<!-- /form:g20 -->

Up to 6 tiles the long term is zero and a short bridge wins; from 7 to
20 the square grows fast, and a long bridge wins only for a road the
network will use; `BRIDGE_MAX` stays 20. On a small island the high s
makes the boat (`BOAT_COST` 5) beat a long bridge. Starting guesses,
for the tuner: k_long 0.5, c_boat 5, t_launch 3. *[Correction, 8 December 2026: With these guesses a short bridge does not win at 6 tiles at every scarcity: a 6-tile bridge costs 6 × (1 + s) and a boat 5 × (1 + s) + 3, so they tie at s = 2 and the boat is cheaper above it. Only up to 5 tiles, 5 × (1 + s) against 5 × (1 + s) + 3, does the bridge win at every s.]*

<!-- form:s10 -->

!html(treadcore-brain-1/form/s10.html)

<!-- /form:s10 -->

A part-laid bridge is a job on the board, picked up by the next tank
with material, dropped only when the strategy layer drops the crossing.

<!-- form:g21 -->

!html(treadcore-brain-1/form/g21.html)

<!-- /form:g21 -->

### 6.3 Column on a bridge

When the leader is on a bridge or narrow tile, or its next 3 route
tiles are: the leader drives straight at full speed (no gathering, no
formation); slot k is k x 2 tiles behind along the bridge axis, no side
offsets; wingmen still on land wait at the bridge head in slot order;
the wedge returns when the last tank is 2 tiles past the far end.

<!-- form:s11 -->

!html(treadcore-brain-1/form/s11.html)

<!-- /form:s11 -->

## 7. Decision smoothing

<!-- form:map7 -->

!html(treadcore-brain-1/form/map7.html)

<!-- /form:map7 -->

A tank keeps doing its last command until a new one is confirmed over
several thoughts; only the two survival reflexes break in at once.

<!-- form:s12 -->

!html(treadcore-brain-1/form/s12.html)

<!-- /form:s12 -->

1. **Hold the last command.** The reflex layer replays the intent
   every tick between thinks; a think that finds nothing better emits
   nothing; a new Move only when the intent changes or its target moves
   more than a tile.
2. **Desire vectors.** D = (1 - alpha) D + alpha d, A = (1 - beta) A +
   beta a, with alpha 0.4, beta 0.3 at 4 Hz: a full swing in 3 or 4
   thinks.
3. **Confirmation with hysteresis.** A challenger b replaces a when
   U(b) > U(a) (1 + h) for n thinks in a row, with U(a) raised by
   (1 + m) while held: h 0.15, n 2 (3 for a turret target), m 0.1.
   Advance above A = +0.35, fall back below -0.35, hold between. The
   aim point is led, then smoothed (EMA 0.5).
4. **Survival bypass.** Dodge (a shell with eta 4 s or less landing
   within 3.3 tiles) and retreat (one threshold pair,
   `retreat_armor` and `retreat_shells`) skip smoothing and
   confirmation at full speed; the old intent comes back after, unchanged.
5. **Brain power per system.** The cadences of section 5 decide how
   often a system thinks; the weights decide how much it counts; both
   tunable, both measured by section 8.

<!-- form:g22 -->

!html(treadcore-brain-1/form/g22.html)

<!-- /form:g22 -->

## 8. Weight seeds and the ledger

<!-- form:map8 -->

!html(treadcore-brain-1/form/map8.html)

<!-- /form:map8 -->

One record per seat per match, JSON lines in `reports/ledger/`:

| Field | Note |
| --- | --- |
| `genome` | a hash of the fields below, the key |
| `weights` | every slider: posture, actions, the Tactics 22, the smoothing constants |
| `caps` | the components that were on |
| `seed` | the per-seat seed |
| `role` | Leader, Guard, Ranger, Wing, Builder |
| `parent` | lineage |
| result | won, kills, deaths, revives, territory-seconds, plan items built, road tiles, bridges finished and started, pillboxes hauled, time to first castle, starved-seconds |

```
score = 10 win + k_kill kills - k_death deaths + k_terr territory_s / T
        + k_build items + k_road tiles - k_starve starved_s
```

<!-- form:g23 -->

!html(treadcore-brain-1/form/g23.html)

<!-- /form:g23 -->

Offline only, on the ignored census tests, headless at 4x: a hall of
fame of 16 per role ranked by a rating (Elo or TrueSkill, mu - 3
sigma); a regression of score on each weight's offset, to show which
sliders matter; a (1 + lambda) evolution strategy, CMA-ES past about
20 weights, on fixed seed sets; a genome becomes the default only by
beating the default over a fixed census with a confidence interval
clear of zero. Role sets are genomes too, so the fair fleet start is
measured.

<!-- form:s13 -->

!html(treadcore-brain-1/form/s13.html)

<!-- /form:s13 -->

## 9. Territory, fronts, logistics, forts, rotation

<!-- form:map9 -->

!html(treadcore-brain-1/form/map9.html)

<!-- /form:map9 -->

| Map (16 x 16 sectors, 1 Hz) | Built from | Used for |
| --- | --- | --- |
| Influence = ours - theirs | pillbox coverage and tank worth, decayed per sector | the front where it crosses zero; territory where positive |
| Supply distance | road distance to a friendly depot | logistics cost |
| Forest left | trees per sector | felling; site scarcity |
| Favorites | forest, pads, chokes, distance to the front | where forts go |

<!-- form:s14 -->

!html(treadcore-brain-1/form/s14.html)

<!-- /form:s14 -->

Forts are the castle plan and the yard on a favorite site; a second
fort when the front passes a sector beyond the first's guns. Roads
between forts are the attack lines. Defense points are the chokes of
the road network (bridge heads, gates, junctions near the front), two
to four of them.

<!-- form:g24 -->

!html(treadcore-brain-1/form/g24.html)

<!-- /form:g24 -->

<!-- form:b5 -->

!html(treadcore-brain-1/form/b5.html)

<!-- /form:b5 -->

Rotation across the team: each second rank the points by threat and
the tanks by readiness (armor x shells, time to supply); swap when a
tank at a hot point is more than 0.3 below one at a cold point,
confirmed over two team thinks; each tank keeps `DWELL` 6 s and the
90% refill as a floor.

<!-- form:g25 -->

!html(treadcore-brain-1/form/g25.html)

<!-- /form:g25 -->

| Posture | When it scores high |
| --- | --- |
| Economy | low material, a starved plan, no threat near |
| Fortify | an unfinished fort on a favorite site |
| Connect | road gaps between forts or to pillboxes |
| Expand / Assault | front odds at least `press_odds` 1.5 and an attack line |
| Defend / Rotate | threat in our territory, or a wide armor spread |

## 10. The plan

<!-- form:map10 -->

!html(treadcore-brain-1/form/map10.html)

<!-- /form:map10 -->

Step 12 of `ROADMAP.md`, in this order, each part behind a `Caps` bit
so the brain of 17 October stays the baseline, each judged by a census
before it is the default: 12a measure, 12b memory, 12c weights and
caps, 12d intent and smoothing, 12e the team board and team brain, 12f
behaviors, 12g ledger and tuner.

<!-- form:s15 -->

!html(treadcore-brain-1/form/s15.html)

<!-- /form:s15 -->

Paul's answers, 18 October: every either/or is a scalar ("Should it x
or y? We choose a scalar of how much x and how much y are weighted.").
Each question became a weight whose default is his answer and whose
best value the ledger and the tuner find (ROADMAP 12h):

<!-- form:g26 -->

!html(treadcore-brain-1/form/g26.html)

<!-- /form:g26 -->

| Question | Answer | Weights |
| --- | --- | --- |
| The improvement slot before 11g | mend, mines and works by weight; upgrades take a share once 11g exists | `w_mend` 1, `w_mine` 0.5, `w_works` 0.5, `upgrade_vs_mend` 0.5 |
| Sliders for players or the host | the host's file is every bot's default; a player's sliders move only their own team | (not a blend) |
| A hauled pillbox: castle or junction | the castle until it holds 2 inside and 1 outside on its road; then posts along the roads between bases and castles, beside the road, never at a junction | `castle_inside` 2, `castle_road` 1, `post_spacing` 10, `posts_max` 4, `junction_clear` 3, capability `castle_cap` |
| Road out to what | bases and castles before lone pillboxes | `connect_bases` 0.75 |
| The score | halfway between elimination and holding ground | `long_game` 0.5 |
| The same roles for every team | a person's team keeps its builder for now | `assist` 1 (0 deals it as a bots' team) |

Upgrades and the ways to buy them, which 11g left open, are designed in
ROADMAP goal 5: in-match, for supply earned from what a side holds,
installed by the squad at the base; twelve base upgrades and four for
the tank; bought at a depot from the coordination screen, or by a
fleet commander's bot through the improvement slot, its team's posture
leaning the choice.

<!-- form:g27 -->

!html(treadcore-brain-1/form/g27.html)

<!-- /form:g27 -->

## 11. Implementation and first measurement, 18 October

<!-- form:map11 -->

!html(treadcore-brain-1/form/map11.html)

<!-- /form:map11 -->

Built the same day, in `treadcore-brain`, each part behind its bit of
`Caps` and off by default (ROADMAP goal 4, the status list):

| Part | Module | Bit | Proof |
| --- | --- | --- | --- |
| 12a measure | `meter.rs` | always | `the_meter_counts_and_resets`; the census line |
| 12b memory | `facts.rs`, `memory.rs`, `fortify.rs` `turret_preview`, `tactics.rs` `value` | `forget` for expiry; the rest always | `the_islands_are_counted`, `a_memory_runs_out_unless_kept_for_ever` |
| 12c weights | `weights.rs` | the existing parts' bits on | `default_weights_are_todays_constants`, `a_weights_file_round_trips_and_names_its_mistakes`, `the_geometric_mean_compensates_and_vetoes` |
| 12d smoothing | `intent.rs`, `commander.rs` `go`, `tactics.rs` `pick` | `smooth` | `a_challenger_needs_two_thinks`, `a_dodge_skips_confirmation`, `the_advance_holds_between_its_bands` |
| 12e the board | `board.rs`, `crew.rs` `adopt`, `fleet.rs` `board_for` | `board`, `team_rotate` | `the_front_is_where_influence_crosses_zero`, `a_hurt_tank_swaps_out`, `a_missed_job_is_still_on_the_board` |
| 12f behaviors | `cycle.rs`, `facts.rs` prices, `hop.rs`, `commander.rs` `slot_point` | `cycle`, `priced_crossing`, `island_site`, `column` | `a_full_tank_gives_the_base_an_item`, `a_small_island_takes_a_boat`, `a_fleet_crosses_a_bridge_in_file` |
| 12g ledger | `ledger.rs`, `fleet.rs` `brain_census`, `scripts/tune.sh` | n/a | `a_ledger_line_round_trips_and_rates` |

Two departures from the design above. The ledger's "territory-seconds"
is `held_s`, the pillboxes and depots a team held, summed each second:
the board's territory needs the board on, and the census compares teams
with it off. And the turret's confirmation needs three picks by the
margin, the move's desire vector applies only to shifts under `jitter`
(3 tiles), and the commitment bonus is in `utility` for the components
still to be ported.

<!-- form:s16 -->

!html(treadcore-brain-1/form/s16.html)

<!-- /form:s16 -->

<!-- form:b6 -->

!html(treadcore-brain-1/form/b6.html)

<!-- /form:b6 -->

The first census, naval.map, three seeds of 900 s, respawns 3:

| Trial | Trial team, mean score a seat | Baseline teams | Crossings searched / cached | Plan copies | Cost |
| --- | --- | --- | --- | --- | --- |
| the baseline itself | 13.95 | 8.93 | 213 / 956 | 10 | 28.0 us a seat-tick |
| every new bit on | 10.29 | 11.53 | 207 / 1,368 | 11 | 28.6 us a seat-tick |

The baseline against itself differs by five points a seat, so three
seeds measure the dice, not the parts: nothing is promoted. Over the
same matches the trial team spent 0 to 44 seat-seconds a match in the
base cycle and 2 to 36 relieving a teammate, and laid fewer bridge
tiles, 4.7 a match against the baseline teams' 9.3 (0 to 22), which is
what the crossing price asks, though not yet more than the dice allow.

<!-- form:g28 -->

!html(treadcore-brain-1/form/g28.html)

<!-- /form:g28 -->

<!-- form:b7 -->

!html(treadcore-brain-1/form/b7.html)

<!-- /form:b7 -->

Later the same day, Paul's answers (section 10) went in as step 12h:
twelve more weights (68 in all) and the `castle_cap` bit (14 bits). The capped castle draws
`castle_inside` pillboxes inside its wall and, once it stands, puts
`castle_road` slots beside its road where the bastions were; past that,
the Commander adds road posts every `post_spacing` tiles on the line to
each other depot of the side, beside the road and `junction_clear`
tiles from any junction, and the turrets rung carries outlying
pillboxes out to them. In a match alone with three outlying pillboxes
and a second depot, the castle stood with two inside, and the road
slot and the first post were filled by 371 s
(`a_capped_castle_fills_then_lines_the_road`). Brain tests: 55 passed,
8 ignored.

<!-- form:g29 -->

!html(treadcore-brain-1/form/g29.html)

<!-- /form:g29 -->

## 12. The capped castle made the default, 18 October

<!-- form:map12 -->

!html(treadcore-brain-1/form/map12.html)

<!-- /form:map12 -->

Paul made `castle_cap` the default the same evening ("Make castle_cap
the default."). The bit's default turned on in `weights.rs`, so every
Commander, a fleet's or a person's autopilot, draws the castle of 12h:
two pillboxes inside, one outside beside its road, then road posts.
The castle of 11b and 11h (three towers, two bastions) stays one bit
away: `caps = baseline, -castle_cap` in a weights file, or
`CENSUS_CAPS=-castle_cap` in the census. The two proofs written for it,
`a_commander_fortifies_its_depot` and `a_commander_climbs_the_ladder`,
now set that bit off and prove the old castle still works;
`a_capped_castle_fills_then_lines_the_road` proves the default, and
`default_weights_are_todays_constants` says the cap is on. Brain tests:
55 passed, 8 ignored.

<!-- form:s17 -->

!html(treadcore-brain-1/form/s17.html)

<!-- /form:s17 -->

### The measurement, and what it showed about the census

Naval.map, six seeds of 900 s, respawns 3, the trial team rotated over
the three starts:

| Run | Trial team | Baseline teams | Trial a seat, by seed |
| --- | --- | --- | --- |
| the default against itself (the null run) | 12.66 | 6.44 | 6.39, 13.35, 12.51, 21.01, 11.54, 11.15 |
| the old castle (`-castle_cap`) against the default | 11.70 | 7.67 | 6.96, 11.84, 10.48, 14.87, 21.58, 4.45 |

The null run plays the same settings on every team, yet its trial team
scored six points more a seat than the rest: with the seeds fixed, the
seat the trial team draws on each seed is a good one more often than
not. So the census's trial-against-baseline figure is biased, and the
only fair reading is paired, the trial run against the null run on the
same seeds. Read that way, the old castle scored 0.96 a seat less than
the capped one, inside the spread of either (4.45 to 21.58). The capped
castle costs nothing measurable, and is the default by Paul's choice,
not by the census. The first seed's castles were not finished in 900 s
under either rule, and that seed's numbers barely moved.

<!-- form:s18 -->

!html(treadcore-brain-1/form/s18.html)

<!-- /form:s18 -->

<!-- form:b8 -->

!html(treadcore-brain-1/form/b8.html)

<!-- /form:b8 -->

What this changes in the method (ROADMAP goal 4): a part is judged
against a null run on the same seeds, not against the baseline teams of
its own matches; the tuner's fitness (trial less baseline, over fixed
seeds) still ranks children fairly against one another, since every
child meets the same bias.

<!-- form:g30 -->

!html(treadcore-brain-1/form/g30.html)

<!-- /form:g30 -->

## 13. The upgrades proposal, 18 October

<!-- form:map13 -->

!html(treadcore-brain-1/form/map13.html)

<!-- /form:map13 -->

Paul asked for the proposal the same evening, and it is
`PROPOSAL-UPGRADES.md`. It is in GOVERNANCE.md's form, because it
changes the rules and the wire: Change, Why, Must not change, Proof,
the questions left for discussion, and the traces it needs before it
can be accepted. In short:

<!-- form:s19 -->

!html(treadcore-brain-1/form/s19.html)

<!-- /form:s19 -->

- **Supply.** A side earns a second count from what it holds: 1 every
  10 s a pillbox, 2 a depot, 1 every 20 s a powered structure, 10 a
  kill, 5 a capture. Over the naval censuses (section 12) that is about
  12 to 50 a minute.
- **The upgrades.** Twelve for a base or the whole side, and four for
  the tank, each with its levels, supply price, material and how it is
  installed. They are hardened walls, pillbox caliber and plating, a
  watchtower (11j's flag), a radar mast, a gatehouse, depot stores, a
  yard workshop, a minefield, a dock, bridge works and a supply road;
  and for the tank, plating, bay, squad and hopper.
- **Buying.**
    - The world checks every purchase made with `Command::Buy`.
    - Upgrades that need building are installed by the squad
      (`PillboyTask::Install`).
    - A works tab on the coordination screen lists them.
    - A fleet commander's bot buys through the base cycle's
      improvement slot, by `upgrade_vs_mend`, with its team's posture
      leaning the choice and a `w_up_<name>` weight for each upgrade.
    - Allies can hand each other supply (11e).
- **Must not change.** The world stays deterministic and hashed. Old
  replays check under `Scenario::upgrades` false. A match where nobody
  buys plays as today. Nothing is carried between matches.

<!-- form:g31 -->

!html(treadcore-brain-1/form/g31.html)

<!-- /form:g31 -->

<!-- form:b9 -->

!html(treadcore-brain-1/form/b9.html)

<!-- /form:b9 -->

For this report, the proposal ties the brain to the game's economy.
The improvement slot of 12h, and the weight `upgrade_vs_mend` that
Paul's answer created, are where the bots will spend supply. The
team's posture (12e) chooses what they buy. Each upgrade's worth is a
weight in the flat array (12c), so the tuner (12g) can learn the bots'
buying as it learns their fighting. Until the sim step lands,
`upgrade_vs_mend` has nothing to weigh, and the brain buys nothing.

<!-- form:g32 -->

!html(treadcore-brain-1/form/g32.html)

<!-- /form:g32 -->

## 14. The fair census, 18 October

<!-- form:map14 -->

!html(treadcore-brain-1/form/map14.html)

<!-- /form:map14 -->

Section 12 found the census biased: the trial team's seat on each fixed
seed is a good one more often than not. The cure, backlog item 16, is
in `brain_census`: each seed is played three times, every team in the
trial seat once (`CENSUS_FAIR`, on by default; `CENSUS_FAIR=0` keeps
the old rotation, a third of the matches). With every team the same,
the three matches of a seed are the same match, so a null run reads
exactly even; one seed of 120 s read 13.93 against 13.93.

<!-- form:s20 -->

!html(treadcore-brain-1/form/s20.html)

<!-- /form:s20 -->

The capped castle measured again, fairly, on naval.map, three seeds of
900 s, nine matches:

| Run | Old castle (trial) | Capped castle (baseline) | Difference a seat |
| --- | --- | --- | --- |
| paired against a null run, six seeds (section 12) | 11.70 | 12.66 | -0.96 |
| fair, three seeds | 8.36 | 9.08 | -0.72 |

The two methods agree: the old castle is a little behind and inside the
noise, and the capped castle stays the default. A fair census costs
three times the matches, so `make tune` now defaults to two seeds (six
matches a child).

<!-- form:g33 -->

!html(treadcore-brain-1/form/g33.html)

<!-- /form:g33 -->

## 15. Smoothing finished: the ladder and the advance, 18 October

<!-- form:map15 -->

!html(treadcore-brain-1/form/map15.html)

<!-- /form:map15 -->

The rest of 12d, under `smooth`:

- **The Auto ladder confirms a change of rung.** A new rung must win
  `confirm` thinks in a row while the old one still holds; a think is
  a quarter second. A threat to the base (DefendBase), or the old rung
  failing its own condition, changes the rung at once
  (`Commander::rung_challenger`).
- **The decision to close is an averaged advance scalar.** The odds are
  read as -1 (at `engage_odds` or under) to +1 (at `press_odds` or
  over). The reading is averaged once a think by `beta` and held
  between thinks. The tank presses only above `advance_band` (0.35, a
  new weight), falls back to mass only below minus it, and engages in
  between (`Tactician::smooth`). Proof: in
  `the_square_law`, one think of two-to-one odds is not yet a press,
  and two are.

<!-- form:s21 -->

!html(treadcore-brain-1/form/s21.html)

<!-- /form:s21 -->

The fair census, naval.map, two seeds of 900 s, six matches:

| Trial | Trial team | Baseline teams | Moves a match, all seats |
| --- | --- | --- | --- |
| `smooth` | 7.55 | 9.47 | 4,661 |

Smoothing cost 1.9 a seat over six matches; the spread of a team's
score across them was 3.28 to 14.29. It did not cut the Moves asked of
the world either (the old castle's nine matches asked 4,391 a match).
So `smooth` stays off. The likely reasons to look at next: holding a
rung for half a second delays leaving a rung whose work is done, and a
smoothed stance arrives at a fight a think or two late. Its weights
(`confirm`, `beta`, `advance_band`, `margin`) are the tuner's to try
before the bit is judged again.

<!-- form:g34 -->

!html(treadcore-brain-1/form/g34.html)

<!-- /form:g34 -->

## 16. The escort, 18 October

<!-- form:map16 -->

!html(treadcore-brain-1/form/map16.html)

<!-- /form:map16 -->

Paul's first message asked that the tanks "go out on a mission with the
team to start moving the pillbox along the newly created road leading
back to the base." The pieces existed: the turrets rung fetches an
outlying pillbox, the wingmen fly the leader's wedge, and the world's
router already prefers road (a road tile costs 0.6 against grass's
1.0), so a pillbox carried home comes along the road where there is
one. What was missing was the leaving together. Under the new bit
`escort`, a fleet leader at its base whose fetch trip runs farther than
`fetch_gather` (20 tiles, a new weight) gathers its wingmen first, with
the same gathering the hunt and the expand use. The fleet then goes out
in its wedge and screens the carry home. Proof:
`a_far_fetch_gathers_the_fleet`. With the wingman 45 tiles off and the
pillboxes 26 and 30 out, the leader gathered for the fetch and its
squad lifted the first pillbox by 324 s. Brain tests: 56 passed.

<!-- form:s22 -->

!html(treadcore-brain-1/form/s22.html)

<!-- /form:s22 -->

The fair census (two naval seeds, six matches of 900 s) read 7.70
against 7.70 exactly. No team reached a far fetch in 900 s, so the bit
never acted and the matches were the null run's. `escort` stays off
until a longer census (goal 5's longer matches) can see it work.

<!-- form:g35 -->

!html(treadcore-brain-1/form/g35.html)

<!-- /form:g35 -->

## 17. The sliders, 18 October

<!-- form:map17 -->

!html(treadcore-brain-1/form/map17.html)

<!-- /form:map17 -->

Paul's first message asked for "a slider for each coefficient
weight." The weights page is the coordination screen's second page:
`U` opens it (a new rebindable action, `tune`). It has a row for each
of the 15 capabilities, a switch, and a row for each of the 70
weights, a slider (`client::tune`).
- Up and down pick a row; left and right move it one step.
- Delete puts the row back to its default; Enter saves; `U` or Esc goes
  back to the ladder.
- Each row shows its value and a bar from nothing to twice the default,
  the default at the middle. A `*` marks a row that differs from the
  default. Under the rows is the doc line of the picked row, with its
  default and its step.

<!-- form:s23 -->

!html(treadcore-brain-1/form/s23.html)

<!-- /form:s23 -->

A step is one for a rounded weight (the doc says "(rounded)"; five docs
gained the word: `focus_cap`, `answer_cap`, `kite`, `confirm`,
`confirm_turret`). Otherwise it is a tenth of the default, taken to
1, 2 or 5 of its power of ten: `alpha` 0.05, `near_scale` 2,
`forget_for` 10 (`W::step`). `Settings::nudge` never goes under nothing
and keeps four places, so three steps up and three down is the number
it was.

<!-- form:g36 -->

!html(treadcore-brain-1/form/g36.html)

<!-- /form:g36 -->

<!-- form:b10 -->

!html(treadcore-brain-1/form/b10.html)

<!-- /form:b10 -->

Whose bots, the table of section 10 decided: the host's `--weights`
file stays every bot's, and a player's sliders are their own team's.
The page gives its settings to the tank under the goal at once, and,
when the window hosts, to the bots of the player's side, again at each
new match (`Brain::set_settings`, new, a no-op for a brain without
weights). A remote player's page reaches only their own tank, and it
says so. Enter keeps the team's settings in
`~/.config/treadcore/weights`, beside the keys file, and the next start
reads them for the team only. Without that file the page starts from
`--weights` or the defaults.

<!-- form:g37 -->

!html(treadcore-brain-1/form/g37.html)

<!-- /form:g37 -->

Two changes in the brain made a mid-match change safe:
- `Commander::set_settings` updates the tactician in place, keeping
  its target and the team's calls.
- The four switches it used to turn off for good (dodge, pings, rotate,
  bridges) now put away the role's own setting when turned off and give
  it back when turned on again (`CapHeld`).

<!-- form:g38 -->

!html(treadcore-brain-1/form/g38.html)

<!-- /form:g38 -->

Before this, no settings ever reached the window's pilot. It now has
the page's, so `--weights` or the team file steer the person's own
tank on auto too.

<!-- form:g39 -->

!html(treadcore-brain-1/form/g39.html)

<!-- /form:g39 -->

Some switches are read only when a match is dealt: `board` gives a team
its board in `fleet::equip`. Set on the page, such a switch takes hold
at the next match.

<!-- form:g40 -->

!html(treadcore-brain-1/form/g40.html)

<!-- /form:g40 -->

Proof:
- `a_slider_steps_and_steps_back`;
  `a_switch_comes_back_and_a_slider_keeps_the_target`;
- `the_page_moves_a_weight_and_puts_it_back`,
  `the_page_switches_a_capability_and_wraps`, `a_saved_page_reads_back`,
  `the_bar_marks_the_default_in_the_middle`.
- Brain tests: 58 passed; client: 31.
- The window, driven with `hyprctl dispatch sendshortcut` and shot with
  `grim` (journal 0043): Space, then `U`, then a switch and a slider
  moved, Delete, then Esc back to the ladder with the fleet listed.

<!-- form:g41 -->

!html(treadcore-brain-1/form/g41.html)

<!-- /form:g41 -->

The page measures nothing by itself, so it has no census. What it
changes is who can tune: a player can now try a weight in the match in
front of them, and a saved file is a genome the ledger can read.

<!-- form:g42 -->

!html(treadcore-brain-1/form/g42.html)

<!-- /form:g42 -->

## 18. Bridge jobs on the team board, 18 October

<!-- form:map18 -->

!html(treadcore-brain-1/form/map18.html)

<!-- /form:map18 -->

Section 6.2 planned it: "A part-laid bridge is a job on the board,
picked up by the next tank with material, dropped only when the
strategy layer drops the crossing." Before this, a bridge given up
(stalled 40 s, no material in reach, the layer dead) stayed in the
water half laid. Its layer went on by boat and wrote the target off.

<!-- form:s24 -->

!html(treadcore-brain-1/form/s24.html)

<!-- /form:s24 -->

Under the new bit `bridge_jobs`, which needs `board`:
- Every member laying a bridge posts it to its team board each think:
  the water tiles still to lay, in order from the laid end, and what it
  crosses to (`Hop::bridge_job`, `TeamBoard::post_bridge`). The same
  bridge is known by a tile or the target in common.
- Tiles laid by anyone come off; a bridge laid, or untouched for
  `bridge_keep` (180 s, new), comes off the board
  (`prune_bridges`). That is the "strategy layer drops the crossing"
  of the plan, as a time.
- A bridge whose layer has not posted for 3 s is free. A teammate free
  of more pressing work takes the nearest whose next tile is within
  `bridge_reach` (40 tiles, new): the squad aboard with material, not
  resupplying, no trip under way, a bridge it has not given up itself
  (`take_bridge`, `Hop::bridge_refused`).
- The taker's hop lays the rest from the laid end and stops there
  (`Hop::adopt_bridge`). The crossing was the other tank's errand, so a
  bridge finished or given up ends the trip; a given-up one stays on
  the board for another.

<!-- form:g43 -->

!html(treadcore-brain-1/form/g43.html)

<!-- /form:g43 -->

<!-- form:b11 -->

!html(treadcore-brain-1/form/b11.html)

<!-- /form:b11 -->

Who is free of more pressing work was the step's finding. First it was
a tank on auto whose rung was expand or guard. A temporary counter in
one census match showed no such tank: the free bridges were the
leader's, given up as it sailed on, and the only teammates near them
with material were its wingmen. So who takes became a scalar, per the
either/or rule: `bridge_wing` (rounded, default 1) lets a wingman with
material take a free bridge, leaving the wedge to do it.

<!-- form:g44 -->

!html(treadcore-brain-1/form/g44.html)

<!-- /form:g44 -->

The census gained `CENSUS_BASE_CAPS`, the baseline teams'
capabilities, so a part that needs another is tried against that one
on: here `board` for every team and `bridge_jobs` for the trial team.
It also counts the trial team's seat-seconds "for the team".

<!-- form:g45 -->

!html(treadcore-brain-1/form/g45.html)

<!-- /form:g45 -->

Proof:
- `a_part_laid_bridge_waits_for_the_next_tank`: posted, not free while
  its layer lays it, not taken from too far or by a tank that gave it
  up, taken by the nearest, laid tiles struck off, dropped untouched
  and when laid.
- `a_teammate_finishes_a_part_laid_bridge`: a channel four tiles wide
  across the map, its first tile laid; a tank on auto with material
  took the other three and laid them by 9 s, and the bridge came off
  the board. With the bit off nobody touched it in 240 s.
- Brain tests: 60 passed.

<!-- form:g46 -->

!html(treadcore-brain-1/form/g46.html)

<!-- /form:g46 -->

The fair census (naval.map, two seeds, six matches of 900 s, respawns
3) read 7.31 a seat for the trial team against 8.01. The bit acted in
five of the six matches, 69 to 783 seat-seconds. One trial team laid
36 bridge tiles against 15 to 20 in the others. The 0.70 a seat it
cost is about the noise of six matches; `bridge_jobs` stays off, and
`bridge_wing`, `bridge_reach` and `bridge_keep` are for the tuner.

<!-- form:g47 -->

!html(treadcore-brain-1/form/g47.html)

<!-- /form:g47 -->

## 19. A dodge for direct fire, measured first, 18 October

<!-- form:map19 -->

!html(treadcore-brain-1/form/map19.html)

<!-- /form:map19 -->

Backlog 8 and finding "direct fire is never dodged before it lands"
asked for a dodge of direct fire beside the dodge of indirect shells.
Before designing one, the step measured whether a tank that sees a
direct shell launched can get out of its way at all.

<!-- form:s25 -->

!html(treadcore-brain-1/form/s25.html)

<!-- /form:s25 -->

The numbers are against it:
- Direct range is 10 tiles and a direct shell flies at 40 tiles a
  second, so it is in the air five ticks at most (0.25 s).
- It hits if the tank is within `DIRECT_HIT_RADIUS` (0.8 tiles) of
  where it was aimed when it lands, and a bot aims where the tank will
  be at the speed and heading it has now (`lead`).
- In 0.25 s a standing tank accelerating at 4 tiles a second squared
  covers 0.125 tiles. A tank at full speed turning at its 3 radians a
  second strays about v w t^2 / 2 = 4 x 3 x 0.0625 / 2, roughly 0.4
  tiles, off the line the gunner led; braking gains about 0.125.

<!-- form:g48 -->

!html(treadcore-brain-1/form/g48.html)

<!-- /form:g48 -->

<!-- form:b12 -->

!html(treadcore-brain-1/form/b12.html)

<!-- /form:b12 -->

Measured (`a_led_direct_shot_cannot_be_dodged`, `lib.rs`): a tank
crossing at full speed, a gunner square to it at 4, 7 and 9.5 tiles
firing a led shot, and the target answering the launch five ways (carry
on, reverse, turn away, turn toward, stop). Every one was hit at every
range. The test asserts it, so a change of the rules that made a dodge
possible would show.

<!-- form:g49 -->

!html(treadcore-brain-1/form/g49.html)

<!-- /form:g49 -->

A weave before the shot is no better against a bot, because it leads
from the speed and heading at the moment it fires, and only what
changes during the flight counts.

<!-- form:g50 -->

!html(treadcore-brain-1/form/g50.html)

<!-- /form:g50 -->

<!-- form:b13 -->

!html(treadcore-brain-1/form/b13.html)

<!-- /form:b13 -->

So the only defense against direct fire is denying the shot: not being
inside an enemy gun's range, in its line, when that gun is ready
before one's own. Every tank's reload is in the observation. Kiting
already does this against the one enemy a tank is fighting; a builder,
a hauler or a bridge-layer shot by a tank it is not fighting has
nothing. Three ways on, for Paul to choose (ROADMAP backlog 17):
1. a "duck" reflex behind its own switch: out of range or line when a
   hostile gun ready before one's own covers the tank and the exchange
   is not one it wins, with a weight for how far it outranks the
   errand; measured by the fair census;
2. close the item as impossible, as this section records;
3. change the rules (a slower direct shell, a smaller hit radius) so a
   dodge is possible, which changes how every match plays.

<!-- form:g51 -->

!html(treadcore-brain-1/form/g51.html)

<!-- /form:g51 -->

## 20. The brain now: the improved prototype, 18 October

<!-- form:map20 -->

!html(treadcore-brain-1/form/map20.html)

<!-- /form:map20 -->

What runs after step 12. Every row of section 2's tables is still
there, and around it are the parts step 12 added; those marked (off)
are built, proven and measured but wait for a census to promote them. *[Correction, 8 December 2026: This section was kept current after 18 October, and its LR numbers are the book's sections: LR 21 to 23 are in this part; LR 24, 25, 27, 29, 31 to 36 and 38 are in part 2 (sections 24 to 42, 18 to 19 October); LR 46 is in part 3 (sections 43 to 61, 19 to 21 October).]*

<!-- form:s26 -->

!html(treadcore-brain-1/form/s26.html)

<!-- /form:s26 -->

| Level | Code | Rate | Output |
| --- | --- | --- | --- |
| Settings | `weights.rs`: 91 weights (the dodge's four since LR 27, the landfall's three since LR 31 to 36, `w_smooth` since LR 46), 17 capabilities; `--weights FILE` for every bot, the weights page (`U`) for a player's team | read at the deal and on a change | the numbers every part below reads |
| Team board (off) | `board.rs`, one per team, shared | rebuilt 1 Hz by the first member due | influence, front, defense points, posture (five scores, LR 25), kept jobs, swaps, part-laid bridges |
| Fleet commander | `crew::FleetCommand` | 20 Hz; musters every 30 s | jobs, as before |
| Commander, one per tank | `commander.rs` | 20 Hz | `Vec<Command>` |
| Auto ladder | DefendBase > Fortify > Turrets > Hunt > Expand > Guard, the rung confirmed over two thinks above `w_smooth` 0.5 (0.05 by default, LR 46), leaned by the team's posture under `posture` (off, LR 24) | 20 Hz | a goal |
| Base cycle (off) | `cycle.rs` | after a fill | an item, an improvement by weight (mend, a mine, works), a road out |
| Doctrine and tactician | `lib.rs`, `tactics.rs`, its weights from `Settings` | 4 Hz | guns, drones, target, odds, stance (smoothed above `w_smooth` 0.5) |
| Hop | `hop.rs`, `facts.rs`: the crossing cache, priced crossings (off), adopted bridges (off) | each doctrine think | bridge, boat, landfall |
| Memory | `memory.rs` `Forget` (expiry off by default), `intent.rs` | per use | what was given up, smoothed goals |
| Ledger and meter | `ledger.rs`, `meter.rs`, `brain_census`, `make tune` | per match | a line per tank: genome, seed, score; the cost a seat-tick |

```
Settings (weights.rs: 91 weights, 17 switches)  <-- --weights FILE, weights page (U)
   |
Team board, one per team, 1 Hz (board)                         (L5)
   |  influence, front, points, posture, jobs kept,
   |  swaps (team_rotate), part-laid bridges (bridge_jobs)
   v
Commander, each tank, 20 Hz, first match wins                  (L1)
   +-- survival: downed, dodge (indirect shells; its numbers
   |      weights and `dodge_hold`, LR 27), duck (direct
   |      fire denied before it is fired: duck, LR 21), revive, home
   +-- bridges: help the leader's; take a part-laid one (bridge_jobs)
   +-- afloat: the landfall, over the guns seen and remembered
   |      (landfall_memory 30 s), pricing the run (landfall_shy)
   |      and standing off a covered beach (landfall_wait); on
   |      since LR 38. Shore gather, column on a bridge (column)
   +-- board: post, rebuild, adopt a missed job, relieve or fall back
   +-- road posts once the capped castle stands (castle_cap, on)
   +-- pings, rally, fleet, crew job
   +-- Auto ladder (6 rungs; confirmed above w_smooth 0.5)
   |      Fortify: the capped castle; Turrets: the fetch, gathered
   |      first when far (escort)
   +-- base cycle after a fill (cycle)
   +-- go(): desire vector, by w_smooth (0.05)                 (L7)
   +-- Doctrine, 4 Hz
          +-- Tactician (its 22 weights from Settings; smoothed
          |   stance above w_smooth 0.5)
          +-- Hop (crossing cache with failures; priced under
              priced_crossing; island sites under island_site)  (L4)
```

<!-- form:g52 -->

!html(treadcore-brain-1/form/g52.html)

<!-- /form:g52 -->

The findings of section 2, now:

<!-- form:g53 -->

!html(treadcore-brain-1/form/g53.html)

<!-- /form:g53 -->

| Finding | Now |
| --- | --- |
| L1 first-match ladders | every number is a named weight with a slider; the ladder and the wingman's priorities are still fixed orders |
| L2 a full world copy per bot per tick | unchanged: the Observation shared per team is 12b's remainder |
| L3 repeated work | the plan copy and the reasons per candidate gone; the status as codes (LR 22): the `why` column formatted only when the screen shows it, logic and census reading codes; the `doing` words still written, measured as costing nothing |
| L4 failed searches not cached | answered: the crossing cache keeps failures 60 s |
| L5 no shared team memory | the team board (off); read by `team_rotate`, `bridge_jobs` and, since LR 24, `posture`; its influence, front and territory still read by nothing (LR 24) |
| L6 lists that never forget | `Forget` with `forget_for` (off) |
| L7 uneven commitment | desire vectors and confirmation, as `smooth` measured worse in four readings, and since LR 46 a weight, `w_smooth`, 0.05 by default |
| L8 a reactive economy | the base cycle (`cycle`, off) |
| `partial_cmp().unwrap()` on a NaN | answered (LR 23): every float comparison a `total_cmp`, in the brain, the client and the sim |

The numbers, 18 October evening:
- 12,566 lines in 17 files (8,458 in 8 on 18 October morning).
- Brain tests: 64 passed, 8 ignored; client: 31; sim: 50.
- 76 weights and 17 switches, with the duck (LR 21); 77 and 18 with
  the posture (LR 24); 83 with its scores (LR 25).
- 23 to 33 us a seat-tick in the census.
- On by default: kite, pings, dodge, bridges, rotate, and since 18
  October `castle_cap`; since 19 October the landfall's three weights
  (`landfall_memory` 30, `landfall_shy` 1, `landfall_wait` 10, LR 38).
- Measured fairly: the capped castle against the old, +0.72 a seat;
  `smooth` -1.92; `escort` even (never reached); `bridge_jobs` -0.70
  with `board` on for every team; `duck` -0.51 (LR 21). At twelve seeds
  each, with the error (LR 24): none outside two errors.
- 19 October (LR 27): 13,193 lines; 349 functions, 122 undocumented;
  brain tests 69 passed, 8 ignored; 87 weights; 24.8 us a seat-tick.
  Where it dies: the dodge (43% of deaths in 4.5% of the time) and the
  run for the beach, `landfall` (20% in 3.2%); the ladder, rotation and
  the fleet a small share.
- 19 October evening (LR 38): 13,566 lines; 360 functions, 121
  undocumented; brain tests 73 passed, 8 ignored; 90 weights. The
  first part since the dodge measured outside the noise: guns
  remembered for the landfall, +2.31 +/- 0.58 a seat over 48 seeds
  with its two companions, landfall deaths halved; on by default.
  The dodge itself measured: off, -2.45 +/- 0.67 (LR 29).

<!-- form:g54 -->

!html(treadcore-brain-1/form/g54.html)

<!-- /form:g54 -->

<!-- form:b14 -->

!html(treadcore-brain-1/form/b14.html)

<!-- /form:b14 -->

What the prototype has not shown yet: that any of its new parts makes
the bots win more. The fair census can now tell a real difference from
the starts, but six matches of 900 s are not enough to see the parts
that pay late (the escort, bridges, the base cycle), and none has had
the twelve seeds the roadmap asks for. That is the next measurement,
and goal 5's longer matches the one after.

<!-- form:g55 -->

!html(treadcore-brain-1/form/g55.html)

<!-- /form:g55 -->

## 21. The duck: direct fire denied, 18 October

<!-- form:map21 -->

!html(treadcore-brain-1/form/map21.html)

<!-- /form:map21 -->

Paul chose the first of section 19's three ways: "Build the duck
reflex." A shot that cannot be dodged once fired can still be denied,
by not being in reach when the gun is ready.

<!-- form:s27 -->

!html(treadcore-brain-1/form/s27.html)

<!-- /form:s27 -->

The reflex (`Commander::duck`, the bit `duck`, off):
- **Which guns.** A hostile tank with shells, not afloat, within 12
  tiles (direct range plus 2, since its lead reaches past its range by
  the target's own motion) and in line. Its gun is ready within
  `duck_ready` (1.5 s), and before mine, or I have no shells.
- **Seen or remembered.** Sight and direct range are both 10 tiles, so
  a gunner just past sight leads its shot into it unseen. The first
  duel showed exactly that: the gun that fired was not in the
  observation. So a gun is remembered for `duck_memory` (5 s) where it
  was last seen, its reload counted down. A direct shell in flight
  refreshes the memory, seen or not, because it carries its gun's
  position (`from`) and says the gun has just reloaded.
- **When.** Only with the tank's armor share at or under `w_duck`.
  This is the scalar between safety and the errand: 1 always ducks, 0
  never.
- **Where to.** It looks at sixteen points around it, at the distance
  that clears the gun with a margin (13 tiles out, 3 to 8 tiles away).
  Of those out of its reach or line, it takes the one nearest the
  errand (the last Move's goal); if none, it backs straight away.
- It holds the point a second at a time. The guns stay free while it
  ducks, as in a dodge. It never ducks afloat or while its squad mends
  a wreck. Once the gun is no longer a threat, the errand plans again.

<!-- form:g56 -->

!html(treadcore-brain-1/form/g56.html)

<!-- /form:g56 -->

The census counts the trial team's seat-seconds "ducking".

Proof: `a_tank_ducks_a_gun_ready_before_its_own`.
- **The rules.** It ducks out of reach when the gun will fire first,
  and not when its own gun is ready first, not with `w_duck` 0, and not
  with the bit off.
- **The duel.** A gunner standing 7 tiles off fires a led shot whenever
  it can; the tank holds its post with its gun held reloading, never
  able to answer. Kiting is off in both arms, since kiting already
  holds a fighting tank past the gun's reach; the duck is for the tank
  that does not kite. Over 40 s: hit 2 times ducking, 3 standing. The
  hit that remains comes when the memory lapses and the post, 7 tiles
  from the gun, draws the tank back into its fire. Holding a post under
  a waiting gun is the trade `w_duck` is there to weigh.
- Brain tests: 62 passed, 8 ignored.

<!-- form:g57 -->

!html(treadcore-brain-1/form/g57.html)

<!-- /form:g57 -->

<!-- form:b15 -->

!html(treadcore-brain-1/form/b15.html)

<!-- /form:b15 -->

Building it took four duels, each of which found something before the
reflex did:
1. Three direct hits down a tank, so counting hits needed a fair cap.
2. A tank whose gun is ready does not duck, by the rule, and a duel
   that silenced its gun hid that.
3. Return fire and strike drones ended the match in four seconds.
4. The unseen gun at 10.3 tiles, the real finding.

<!-- form:g58 -->

!html(treadcore-brain-1/form/g58.html)

<!-- /form:g58 -->

Fair census (naval.map, two seeds, six matches of 900 s, respawns 3):
7.01 a seat for the trial team against 7.52. It ducked in all six
matches, 2 to 16 seat-seconds in five and 567 in one. The 0.51 is
inside the noise; `duck` stays off, and its four weights are for the
tuner. *[Correction, 8 December 2026: The duck added three weights, not four. Section 21 names three, duck_ready, duck_memory and w_duck; Section 17's page had 70 weights, Section 18 added bridge_wing, bridge_reach and bridge_keep (73), and Section 20 counts 76 with the duck: 76 less 73 is 3. weights.rs at the duck's commit holds 76.]*

<!-- form:g59 -->

!html(treadcore-brain-1/form/g59.html)

<!-- /form:g59 -->

## 22. The status as codes, 18 October

<!-- form:map22 -->

!html(treadcore-brain-1/form/map22.html)

<!-- /form:map22 -->

The last of 12b's string work. Finding L3 counted "six `why` strings
and a `doing` string formatted every tick" as repeated work. The step
measured the cost first, and found the case for codes was not speed.

<!-- form:s28 -->

!html(treadcore-brain-1/form/s28.html)

<!-- /form:s28 -->

**The cost.** One census match (naval.map, 300 s), as it was and with
the `why` formatting stubbed out: 14.9 and 15.0 us a seat-tick as it
was, 15.3 and 15.7 without. The difference is noise. `why` is built
only for tanks on auto. A `doing` string is one or two formats a
think, about 0.1 us against a think of 15.

<!-- form:g60 -->

!html(treadcore-brain-1/form/g60.html)

<!-- /form:g60 -->

**The case.** The brain's own logic and its measurements read the
sentences back:
- a guard counted as idle if its words began "on guard" or "to the
  post", and the rotation looked for exactly "on guard";
- a focus call went out if the target's reason said "called", "on it"
  or "one shot";
- the census counted its parts by substring, the quad census its kiting
  steps by phrase and its revives by "REVIVE:";
- the tests read the words.

<!-- form:g61 -->

!html(treadcore-brain-1/form/g61.html)

<!-- /form:g61 -->

Rewording any of those sentences would have changed play or a count,
silently.

<!-- form:b16 -->

!html(treadcore-brain-1/form/b16.html)

<!-- /form:b16 -->

**The change** (`status.rs`, new):
- **`Act`.** What a Commander is doing, 48 codes, three of them
  carrying a `KiteStep` and two a step of the hop or the base cycle.
  It is set beside the words at all 81 places the Commander writes
  them: 76 through `set_doing`, and 5 that hold a borrow of the fort
  plan set the two fields directly.
- **`HopAct`.** The island hop's 23 steps, set at its 28 writes
  (`Hop::say`).
- **`CycleAct`.** The base cycle's steps; `Cycle::improvement` returns
  the code, not words.
- **`KiteStep`.** The tactician's eight kiting steps. `Kite::word`
  became `Kite::step`, and its words come from `step.word()`.
- **`Tags`.** The tactician keeps bits beside its reason (one shot,
  called, on it), and the focus call reads them.
- **`Why`.** The ladder's reasons, a code and its numbers; the
  coordination screen puts them in words with `why_text`.
- **`Brain::act`.** The census and the quad census count by code, the
  ledger can carry one, and `code()` is a stable dotted name
  (`kite.step_in.reloading`, `hop.bridging`).
- The words stay, exactly as they were, for people: the status line,
  the coordination screen, the logs.

<!-- form:g62 -->

!html(treadcore-brain-1/form/g62.html)

<!-- /form:g62 -->

The quad census's diagnostic histograms (the status shapes, what a
seat was doing when it went down, the stuck detector) still read the
words. They want detail the codes do not carry: one hop code covers
"bridging, the squad is laying it" and "bridging, fetching material".

<!-- form:g63 -->

!html(treadcore-brain-1/form/g63.html)

<!-- /form:g63 -->

Proof:
- `every_code_is_its_own`: no two codes the same.
- The tests that checked logic by words now check codes: the duck, the
  escort, the base under threat, and the tactician's three kiting
  tests.
- **The equivalence.** The codes must change nothing a tank does. One
  census match (600 s, `board, cycle, escort, duck, bridge_jobs` on
  for the trial team, `board` for all) before and after: identical, in
  score, kills, deaths, thinks, moves and crossings.
- Brain tests: 63 passed, 8 ignored; client 31.

<!-- form:g64 -->

!html(treadcore-brain-1/form/g64.html)

<!-- /form:g64 -->

What is left of 12b is the Observation shared per team, a sim change
that must keep the world hash.

<!-- form:g65 -->

!html(treadcore-brain-1/form/g65.html)

<!-- /form:g65 -->

## 23. No panic on a NaN, 18 October

<!-- form:map23 -->

!html(treadcore-brain-1/form/map23.html)

<!-- /form:map23 -->

Backlog 10 and 19, from the review's "also" (section 2):
`partial_cmp().unwrap()` would panic on a NaN. Comparing two floats
with `partial_cmp` gives `None` when either is NaN, and `.unwrap()` on
that ends the process. In the brain that was 74 calls: picking the
nearest pillbox, the closest depot, the least hurt tank, the best
landing. One NaN in a position, from a bug anywhere or a malformed
observation, would have stopped every bot of a host at once.

<!-- form:s29 -->

!html(treadcore-brain-1/form/s29.html)

<!-- /form:s29 -->

**The change.** Every one is now a `total_cmp`, which orders every
float, NaN included, and never fails:
- 74 in the brain, in commander.rs (26), lib.rs (25), hop.rs (10),
  fortify.rs (8), crew.rs (4) and rotation.rs (1);
- 19 more in the window's code (input.rs 5, goal.rs 1) and the
  simulation (lib.rs 11, map.rs 2), where a NaN panic is as bad.

<!-- form:g66 -->

!html(treadcore-brain-1/form/g66.html)

<!-- /form:g66 -->

A one-off script rewrote each `X.partial_cmp(Y).unwrap()` as
`X.total_cmp(Y)`, matching parentheses. One comparison was of a tuple
(material short, distance), which has no `total_cmp`; it now compares
the parts in turn. Two in the map's route search already fell back to
"equal" and could not panic; they stay as they were.

<!-- form:g67 -->

!html(treadcore-brain-1/form/g67.html)

<!-- /form:g67 -->

`total_cmp` orders the real numbers exactly as `partial_cmp` did. It
differs only by putting -0.0 before +0.0, and the values compared here
are distances, health and scores, never a signed zero.

<!-- form:g68 -->

!html(treadcore-brain-1/form/g68.html)

<!-- /form:g68 -->

<!-- form:b17 -->

!html(treadcore-brain-1/form/b17.html)

<!-- /form:b17 -->

Proof:
- **The bug, shown.** `a_nan_does_not_panic_the_brain` puts a hostile
  tank, a pillbox and a depot at NaN in an observation and lets a
  Commander think forty times under each of seven goals. Put into the
  code of the commit before, it panics on the first goal (Auto) at a
  `partial_cmp().unwrap()`. On the fixed code it passes.
- **Nothing else changed.** One census match (600 s, five new switches
  on) before and after: identical, in score, kills, deaths, thinks,
  moves and crossings, and the same numbers as LR 22's run. Every
  crate's tests pass: brain 64, client 31, net 14, proto 3, sim 50,
  the sim's replay and world-hash tests among them.

<!-- form:g69 -->

!html(treadcore-brain-1/form/g69.html)

<!-- /form:g69 -->

One wrong turn on the way. The first run of the new test sat for ten
minutes and looked like a NaN driving something into a loop. It was
the build: changing the sim rebuilds every crate above it. Run by
itself under a hard timeout, the test passed in an instant.

<!-- form:g70 -->

!html(treadcore-brain-1/form/g70.html)

<!-- /form:g70 -->

<!-- form:data -->

## Test Data and Simulations

Every measurement here is the census's (brain_census in fleet.rs): whole matches played headless on naval.map, 900 s each with respawns 3, the trial team given the part under test and the baseline teams the default, each team's mean score a seat read from the ledger, and the meter counting thinks, Moves, crossings and microseconds a seat-tick. The first census rotated the trial team over three seeds; from Section 14 on, the fair census plays each seed three times, every team in the trial seat once, and a part is read as the trial team less the baseline teams. The checks that the codes and total_cmp changed nothing were single census matches of 600 s, before and after; each part's rules are proved by the brain's tests.

| Run (part under test) | Census | Trial team, a seat | Baseline teams, a seat | Difference a seat |
|---|---|---|---|---|
| the baseline against itself (first census) | 3 seeds, rotated | 13.95 | 8.93 | five points |
| the default against itself (null run) | 6 seeds, rotated | 12.66 | 6.44 | six points |
| old castle, the capped one the default | 3 seeds, fair | 8.36 | 9.08 | −0.72 |
| smooth | 2 seeds, fair | 7.55 | 9.47 | −1.92 |
| escort | 2 seeds, fair | 7.70 | 7.70 | even (never acted) |
| bridge_jobs, board on for every team | 2 seeds, fair | 7.31 | 8.01 | −0.70 |
| duck | 2 seeds, fair | 7.01 | 7.52 | −0.51 |

!html(treadcore-brain-1/form/data.html)

The first chart is a replay of the measured numbers in the table above, the fair census of four parts. The second is a simulation: Section 6.2's two prices, C_bridge(L) = L × (1 + s) + k_long × max(0, L − 6)² and C_boat = c_boat × (1 + s) + t_launch, run forward with the report's starting guesses, k_long 0.5, c_boat 5 and t_launch 3, for scarcities s of 0, 1 and 2, and drawn as the bridge's price less the boat's. Every line crosses zero between 6 and 8 tiles: past that the boat is cheaper unless the road is worth the bridge. At 6 tiles and s = 2 the two prices tie, which is the correction in Section 6.2.

<!-- /form:data -->

