# Lab report: the Pillboy requirement, checked against the prior art

*Paul Richeson · Lab Report — IEEE Format · 12 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

12 October 2026, evening. A requirement arrived in the form of two
documents: a beginner's tutorial for a "Tank Pillboy Game" (a prior-art
descendant with pillboxes, depots, momentum driving and boats), and a
technical audit of that tutorial against the prior art's original
1980s manual. The audit's verdict: the tutorial matched
the prior art's core loop but got three things wrong, *[Correction, 8 December 2026: The count does not match Section 1, where the tutorial is wrong on at least four points: items 1 to 3, which Section 5 calls the audit's three corrections, and item 5, which calls the tutorial's "click anywhere to control the tank" wrong for the prior art.]* and could not, from a
manual alone, say anything about the game's code. This report takes
the audit's corrections as the requirement for treadcore's Pillboys,
checks each against what treadcore already says and does, records what
was decided, and says what is and is not done.

<!-- form:g1 -->

!html(treadcore-pillboys/form/g1.html)

<!-- /form:g1 -->

## Abstract: TL;DR, Question, Summary

<!-- form:front -->

!html(treadcore-pillboys/form/seal.html)

**TL;DR.** treadcore's Pillboys will be the prior art's builder: an order the tank gives to a squad that walks to its task under fire and returns, decided and written into DESIGN.md before any code. Of the audit's six points, two differences from the prior art are deliberate and written down, and no Pillboy code was written that evening.

**Question.** How does treadcore stand against each of the audit's six points on the prior art, and what was decided for the Pillboys before any code?

**Summary.** On the evening of 12 October 2026 two documents arrived: a beginner's tutorial for a "Tank Pillboy Game", a descendant of the prior art, and an audit of it against the prior art's 1980s manual, which found three things wrong and said that a manual cannot verify code. Each of the audit's six points was checked against treadcore's brief (CONCEPT.md), its design (DESIGN.md) and its code as it ran that evening (lib.rs, map.rs, rules.rs and the trace from make debug). One question was open, and was decided: the builder is an order the tank gives (Command::Deploy { task }); the squad walks the world's route to its task, can be hit by splash and strikes while out, and returns. Depots already worked as the prior art's bases: a tank inside 2 tiles of a friendly one resupplies every half second, and one alone on another's for 10 s captures it. The gun aims at a map coordinate 12 to 60 tiles away, the range cursor made general. A tank accelerates at 3 tiles/s² to at most TANK_SPEED ÷ move_cost, so terrain limits its speed rather than dragging it, and a heading error over 0.6 rad cuts that limit to a quarter. Two divergences are deliberate and written down: the player orders a destination rather than steering, and shells fly over what lies between the gun and the aim point. DESIGN.md gained the decision and ROADMAP.md step 3 points at it; no Pillboy code was written, because the replay and the world hash come first.

!html(treadcore-pillboys/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** Later work changed parts of this report. The Pillboys were built the same night, after the replay and the world hash (roadmap steps 1 and 2): treadcore's CHANGELOG for 12 October, night, records a squad of strength 4 and material 2 on every tank, Command::Deploy { task } with Capture, Repair, Build and Return, twenty neutral pillboxes on the map, and a proof, pillboys_pay, in which over twenty seeds the bots with squads won 18 to 2. *treadcore: lab report* (12 and 13 October) lists "Pillboys capture a pillbox" and "the squad harvests" among the sim's passing tests. On 13 October, *treadcore: lab report, the first playtest build* records the window open in this VM for the first time, on Mesa's lavapipe driver, with the squad on the HUD and the neutral pillboxes in their 8-tile rings; it does not answer this report's question, whether ordering a squad feels like commanding or like waiting. "There are no boats" did not last: *The brain: lab report and design* (18 October) prices a crossing as a boat or a bridge, a boat costing 5 (BOAT_COST). On 2 December, *Lab report: deployables, settlements and loadouts* builds on the squad: PillboyTask::Lift carries a pillbox, and PillboyTask::Install is not built.

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** Someone sent us two papers about an old tank game. One taught beginners how to play; the other checked that guide against the old game's own instruction book and found mistakes. In the old game, a click does not build a fort. It sends a little helper out of the tank, who walks there, builds it if he has what he needs, and walks back, and he can be hurt on the way. Fuel stations fill your tank when you drive onto them, and nobody fixes them. We want helpers like that in our game, treadcore, and we call them Pillboys. So we went down the list, one point at a time, and asked: does our game do this already? Where it did not know, we decided, and wrote it down before building anything. (Figs. P1 and P2.)

!html(treadcore-pillboys/form/pass1.html)

**For everyone.** On the evening of 12 October 2026 two documents arrived: a beginner's tutorial for a "Tank Pillboy Game", a descendant of the prior art, and an audit of that tutorial against the prior art's 1980s manual. The audit made six points: a builder leaves the tank to build; refueling bases are not pillboxes and have no repair action; range is an aim cursor; movement has momentum and terrain limits speed; the keyboard drives and clicks order the builder; and a manual cannot verify code. Each point was checked against treadcore's brief, its design and its code as it ran that evening. Where treadcore had no answer, one was decided and written into the design before any code: the Pillboys are a squad the tank orders out, which walks to its task, can be lost, and returns. Two differences are deliberate: the player orders the tank where to go, and shells fly over what is in the way. (Figs. P3 and P4.)

!html(treadcore-pillboys/form/pass2.html)

**For the engineer.** The decision is a command, Command::Deploy { task }: the squad is state on the tank (strength, aboard, pos, task, progress, material) that walks the world's route to its task, open to splash and strikes while out. A tank's speed obeys v(t) = min(v₀ + a × t, V / c), where v is its speed at time t, v₀ its speed at the start, a = TANK_ACCEL = 3 tiles/s², V = TANK_SPEED and c the terrain's move_cost: terrain sets the limit and applies no drag. A heading error e over 0.6 rad cuts the limit to V / (4c), so the tank pivots at corners. Indirect fire aims at a map coordinate at a range r between 12 and 60 tiles, and lands there plus scatter; direct fire hits a tank within 0.8 tiles of the aim point. Each World::step runs orders, tanks, drones, shells, depots, swarm and match, in that order. (Figs. P5 and P6.)

!html(treadcore-pillboys/form/pass3.html)

<!-- /form:passes -->

## 1. The requirement, as received

<!-- form:map1 -->

!html(treadcore-pillboys/form/map1.html)

<!-- /form:map1 -->

The audit corrected the tutorial on these points:

<!-- form:s1 -->

!html(treadcore-pillboys/form/s1.html)

<!-- /form:s1 -->

1. **Construction is builder-mediated.** In the prior art a click does not make
   a pillbox. It orders a builder, who leaves the tank, travels to the
   square, does the work if the material is there, and returns. The
   builder can be killed while out.
2. **Refueling bases are not pillboxes.** Bases replenish shells, mines
   and armor when the tank drives onto them, and are captured by being
   driven onto. There is no "repair the base" action; the tutorial had
   invented one by confusing base maintenance with pillbox repair.
3. **Range control is a cursor, not a weapon setting.** The player can
   move an aim cursor nearer or farther; most shots do not need it
   because a shell hits the first obstacle; its real use is detonating
   mines at a distance.
4. **Movement has momentum and terrain-limited speed.** Acceleration
   and deceleration take time; swamp and water are slow, roads and
   boats fast; a tank can overshoot a road into swamp.
5. **Driving is keyboard; clicks are for the builder.** The tutorial's
   "click anywhere to control the tank" was wrong for the prior art.
6. **A manual cannot verify code.** Exact update order, whether terrain
   limits velocity or applies drag, and the boat-boarding rule are
   unknowable without the source.

<!-- form:g2 -->

!html(treadcore-pillboys/form/g2.html)

<!-- /form:g2 -->

## 2. Method

<!-- form:map2 -->

!html(treadcore-pillboys/form/map2.html)

<!-- /form:map2 -->

Each point was compared with three things: the brief as recorded
(`CONCEPT.md` sections 1 and 7), the design (`DESIGN.md`), and the
code as it ran this evening (`source/treadcore-sim/src/lib.rs`,
`map.rs`, `rules.rs`; the trace from `make debug`). Where treadcore
had no answer, one was decided and written into `DESIGN.md` before
any code, which is what `ROADMAP.md` step 3 requires.

<!-- form:s2 -->

!html(treadcore-pillboys/form/s2.html)

<!-- /form:s2 -->

## 3. Findings

<!-- form:map3 -->

!html(treadcore-pillboys/form/map3.html)

<!-- /form:map3 -->

| audit point | The prior art | treadcore before | treadcore after | verdict |
| --- | --- | --- | --- | --- |
| 1. builder | a unit that leaves the tank on a click, works, returns, can die | CONCEPT.md section 7 left the control model open: a unit the player moves, or an order the tank gives | decided: an order the tank gives (`Command::Deploy { task }`); the squad is state on the tank, walks the world's route to the task, is vulnerable to splash and strikes while out, returns | matches the prior art's model exactly, with the tank as the one thing driven |
| 2. bases | drive on to refuel; drive on to capture; no repair action | depots: a tank inside 2 tiles of a friendly one resupplies every half second; alone on another's for 10 s captures it; two tanks contest (`step_depots`) | unchanged; written down that no Pillboy task touches a depot | already the prior art's; the tutorial's error is kept out |
| 3. range cursor | an aim cursor nearer or farther; shells hit the first obstacle | the gun fires at a map coordinate (`FireIndirect { at }`, 12 to 60 tiles) and lands where aimed plus scatter; direct fire needs line of sight through no forest and hits a tank within 0.8 tiles of the aim point | unchanged | the coordinate aim is the cursor generalized; indirect fire over obstacles is the premise, so "hits the first obstacle" does not apply to it. Direct fire does not stop at the first tank in its path; noted, not changed |
| 4. momentum, terrain | accelerate, decelerate, speed limited by terrain | `TANK_ACCEL` 3 tiles/s^2 to a maximum of `TANK_SPEED / move_cost`: terrain limits the maximum velocity, not a drag; water is impassable, no swamp, no boats | plus a brake: a heading error over 0.6 rad drops the limit to a quarter, so the tank pivots at corners instead of swinging wide of a bridge | matches the documented behavior; the audit's open question ("limit or drag?") has an answer here because the code is the specification |
| 5. click to drive | keyboard drives; clicks order the builder | left click orders a destination; the world routes it | unchanged; written down as a deliberate divergence | the premise differs: the tank is a mobile command and the player orders it, as the player orders the drones and will order the Pillboys. One interaction model for everything deployed, including the tank |
| 6. code verification | not possible from the manual | every rule is a `pub const` with a sentence in `rules.rs`; every step is `World::step`; `make debug` writes the match as events | unchanged | the audit's complaint about the prior art is a design goal met here: the rules are readable, and the trace shows them running |

<!-- form:s3 -->

!html(treadcore-pillboys/form/s3.html)

<!-- /form:s3 -->

## 4. What was done

<!-- form:map4 -->

!html(treadcore-pillboys/form/map4.html)

<!-- /form:map4 -->

- `DESIGN.md` gained "Pillboys and pillboxes: the decision": the
  control model, the squad's data (`strength`, `aboard`, `pos`, `task`,
  `progress`, `material`), the four tasks, what a deployed squad risks,
  what depots remain, what pillboxes are (the prior art's, plus a short-range
  gun against drones), and what this must not change.
- `ROADMAP.md` step 3 now points at that decision and at this report.
- Nothing in `treadcore-sim` was written for Pillboys. The roadmap
  orders the replay (step 1) and the world hash (step 2) first, so the
  change to the step function that Pillboys bring can be shown to do
  only what it meant to.

<!-- form:s4 -->

!html(treadcore-pillboys/form/s4.html)

<!-- /form:s4 -->

## 5. Conclusion

<!-- form:map5 -->

!html(treadcore-pillboys/form/map5.html)

<!-- /form:map5 -->

The requirement is accepted, with the three corrections the audit
made taken as given: Pillboys are the prior art's builder (an order, resolved
over time, under fire, by a squad that can be lost); depots stay
refueling bases with no repair action; aiming is a coordinate, which
is the range cursor made general. Two divergences from the prior art are
deliberate and are now written down: the player orders a destination
rather than steering, and shells fly over what is between the gun and
the aim point because indirect fire is the point of the game.

<!-- form:g3 -->

!html(treadcore-pillboys/form/g3.html)

<!-- /form:g3 -->

<!-- form:b1 -->

!html(treadcore-pillboys/form/b1.html)

<!-- /form:b1 -->

The audit's last point is the one worth keeping in mind. It could not
tell, from the prior art's manual, how the prior art's movement really worked. treadcore
can answer the same questions about itself in one file of constants
and one `step` function, and a trace that shows them running: terrain
limits the maximum speed (`TANK_SPEED / move_cost`), the update order
is orders, tanks, drones, shells, depots, swarm, match, and there are
no boats. When the Pillboys are built, the same will be true of them.

<!-- form:s5 -->

!html(treadcore-pillboys/form/s5.html)

<!-- /form:s5 -->

## 6. Not done

<!-- form:map6 -->

!html(treadcore-pillboys/form/map6.html)

<!-- /form:map6 -->

The Pillboy, pillbox and build code: roadmap step 3, after steps 1
and 2. A playable test of the decision (does ordering a squad feel
like commanding, or like waiting?) needs the window, which this VM
cannot yet open (`BUILD.md`, "The window in this VM").

<!-- form:s6 -->

!html(treadcore-pillboys/form/s6.html)

<!-- /form:s6 -->

<!-- form:data -->

## Test Data and Simulations

Nothing was timed. The measurements are the rules as they stood in the code on the evening of 12 October 2026, read from rules.rs, lib.rs and map.rs, and seen running in the trace that make debug writes, each set beside one of the audit's six points. Every point was compared with three things: the brief as recorded (CONCEPT.md sections 1 and 7), the design (DESIGN.md) and that code. The table gives, for each point, treadcore's rule that evening, its numbers as the report states them, and the verdict.

| Audit point | treadcore's rule that evening | Its numbers | Verdict |
|---|---|---|---|
| 1. builder | decided: an order the tank gives (`Command::Deploy { task }`) | none yet: not built | matches the prior art's model exactly |
| 2. bases | a tank near a friendly depot resupplies; alone on another's, it captures it | inside 2 tiles, every half second; 10 s | already the prior art's |
| 3. range cursor | the gun fires at a map coordinate; direct fire needs line of sight | 12 to 60 tiles; a hit within 0.8 tiles | the cursor generalized; indirect fire flies over obstacles |
| 4. momentum, terrain | `TANK_ACCEL` to a maximum of `TANK_SPEED` ÷ `move_cost`, plus a brake | 3 tiles/s²; over 0.6 rad, a quarter | matches the documented behavior |
| 5. click to drive | left click orders a destination; the world routes it | none | a deliberate divergence |
| 6. code verification | every rule a `pub const` in `rules.rs`; every step `World::step` | none | a design goal met |

!html(treadcore-pillboys/form/data.html)

Neither chart is a simulation, and the report ran no timed trial. Fig. T1 is a replay of the distances in the table above, and Fig. T2 draws the brake as the report states it: the speed limit, TANK_SPEED ÷ move_cost, whole up to a heading error of 0.6 rad and a quarter past it. The trace that make debug wrote showed these rules running, in the order of World::step.

<!-- /form:data -->

## References

- The tutorial and its audit, received 12 October 2026 (the audit
  cites the prior-art manual as reproduced online,
  a Python port of the prior art repository, and the prior art's 2000-era port control guide).
- `documentation/CONCEPT.md` section 7; `documentation/DESIGN.md`;
  `documentation/ROADMAP.md` step 3; `documentation/RESEARCH.md`, the prior art.
- `source/treadcore-sim/src/lib.rs` (`apply`, `step_tanks`,
  `step_depots`), `rules.rs`, `map.rs` (`route`).
