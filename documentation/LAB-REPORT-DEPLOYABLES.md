# Lab report: deployables, settlements and loadouts — a plan in phases

*Paul Richeson · Lab Report — IEEE Format · 2 December 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

Opened 2 December 2026 (LR 159 in `LAB-REPORT-BRAIN.md` points here).

**Status (3 December):** D0, D4a, D4b and D1 are done (LR 159 to 162).
D2 is done (LR 163). D3a (the base's alarm, game 12, LR 164) waits for
its census and families. Next: D3b (the rules brain buys mods). Each phase
below is one step in the PROCESS.md sense: it gets its own LR section, a
backlog line, a CHANGELOG line, a journal entry and a check-in. This file
is the subject's running record. After every phase, add a dated entry to
section 13 here. It says what changed, why, the git commands and the result.

<!-- form:g1 -->

!html(treadcore-deployables/form/g1.html)

<!-- /form:g1 -->

**Resume after a crash:** read section 13 (last entry), then the phase
it names in section 10. Memory note: `project-deployables-plan.md`.

<!-- form:g2 -->

!html(treadcore-deployables/form/g2.html)

<!-- /form:g2 -->

## Abstract: TL;DR, Question, Summary

<!-- form:front -->

!html(treadcore-deployables/form/seal.html)

**TL;DR.** A ten-phase plan, D0 to D9, for pillbox upgrades, kill bounties, base calls, carriers, classes and settlements, each phase judged by a rule written before its run. In its first two days the placement planner put one pillbox within about 5% of the oracle's best site but not a pair (regret 0.25 and 0.27), and the rules answered the base's alarm on 91.5% of G37's seeds against 2.5% without it.

**Question.** How can treadcore add upgradable deployables, base calls, logistics, classes and settlements one tested phase at a time, and what did the first phases show?

**Summary.** On 2 December 2026 Paul asked for eleven things: upgrades for pillboxes and other deployables, bought with resources and currency; rewards for their kills; training on rewards and score; a placement harness with a function that finds the best site; a wider net; bases that ask for upgrades and call for help; logistics that keep deployables alive; settlements that draw refugees; towed trailers; tank classes chosen at spawn; and what all of it changes in orrery. A transcript on the Navy's layered ship defense added hardpoints whose weapons stack only as far as logistics feeds them. The plan has ten phases, D0 to D9, and nine goals, each with the result that confirms it; two standard errors is the bar. In two days D0, D4a, D4b, D1 and D2 were done and D3a was built. D4a's planner, checked by an oracle that plays every site on 20 seeds on orrery's fleet, placed one pillbox within about 5% of the best site (regret 0.044 on P1 and 0.045 on P3) but not a pair (0.247 and 0.269 on P2); after six terms and two ideas it was stopped by plan. D4b put the castle's road pillboxes where the planner says: the census read −0.01 ± 0.02 and all nine families held, and the castle maps read +0.00 ± 0.00 at 1800 s, but the new sites changed play in only 3 of 55 seeds over every map and 1 of 55 on the castle maps. D1 (game 10) added metal, the forge and five pillbox mods, and D2 (game 11) a pillbox's kills, a bounty of 8 for a modded pillbox's kill and +5% damage a kill up to three; both held every family with identical counts. D3a (game 12) added the base's alarm: on G37 the rules answered 91.5% ± 2.0% of 200 seeds, against 2.5% ± 1.1% with answer_base = 0.

!html(treadcore-deployables/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** The record ends with G37's read on 3 December, while D3a still waited for its census and families. Both were read on orrery's fleet that morning, as orrery's *Read for Another Session* (3 December 2026) tells: the families on the D3a commit (f0500) held all nine at the same counts as D1's and D2's, and the census of answer_base = 0 against the defaults (r0364, 55 seeds, 900 s, every map) read +0.98 ± 1.31, no measurable effect by the rule, though the alarm changed 52 of the 55 seeds. So the identical family counts of D2 and D3a mean that the nine family scenarios do not reach the new code, not that it does nothing. That report also found two of the five fits of the planner's weights caught out by a check that a fit's own pick is the oracle's planned row, and puts the exposure weight P2's best site would need past 7, where section 13 says about 6. Later on 3 December treadcore moved on to game 13, crates (LR 165; orrery's *The Endless Siege*, 3 December 2026), and then to readiness before a fight, the route's cost, the lock on the net's senses, the census of those senses and attention (LR 166 to 170, to 4 December); none of them is a phase of this plan, and treadcore's roadmap still names D3b, the rules brain buying mods, as the next.

<!-- /form:update -->

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** In treadcore, little forts called pillboxes guard each team's home. Paul wanted the forts to get better: a longer gun, thicker walls, more shells, bought with the team's money and a new metal made from rocks. He wanted a fort under attack to shout for help and tanks to come running, and walkers and little flying helpers to carry it shells, because a fort with no shells cannot fight. So we wrote a plan of ten steps, to be done one at a time, each with a test written down before it is tried. The first step taught the computer where to put a fort. It made a guess, and a judge tried every spot to see which was really best. For one fort the guess was nearly right; for two forts it was not. Then came metal, rewards for kills, and the shout for help, which the tanks answered almost every time. (Figs. P1 and P2.)

!html(treadcore-deployables/form/pass1.html)

**For everyone.** Paul asked for upgrades to pillboxes and other deployables, rewards for their kills, bases that ask for upgrades and call for help, carriers that keep them fed, towed trailers, tank classes and settlements that draw refugees. The plan splits this into ten phases, D0 to D9. Each phase is one step: code, tests and records, judged by a rule written before the run, with two standard errors as the bar. Four parties use the result: the person playing, the rules brain that plays the bots, the net that learns from the rules, and orrery's fleet, which runs the gauntlets, the census and the families. Paul chose placement first: a planner picks sites, and an oracle plays every site to find the best. One pillbox was placed within about 5% of the best; a pair was not, and the phase stopped there. Then metal and mods, kill credit and the base's alarm were built, and every family held. (Figs. P3 and P4.)

!html(treadcore-deployables/form/pass2.html)

**For the engineer.** The planner scores a site s as v(s) = Σ wᵢ tᵢ(s), where tᵢ are its six terms (cover, guard and exposure, counted against, among them) and wᵢ their weights; cover saturates as c(1 − e^(−x/c)), where x is the raw cover and c = 0.8. The oracle plays each candidate site on 20 seeds and scores its worth as D ÷ A, where D is the damage the pillbox dealt and A = 100 is a tank's armor, so a kill counts once. Placement regret is r = (B − P) ÷ B, where B is the best site's worth and P the planner's pick's. D4a asked r ≤ 0.25 in every case, and the best of the planner's top three within 2 × √(e₁² + e₂²) of the optimum, where e₁ and e₂ are the two standard errors. D2's veteran does 15 × (1 + 0.05k) damage a shot after k kills, k ≤ 3: 17.25, six shots to a tank, not seven. (Figs. P5 and P6.)

!html(treadcore-deployables/form/pass3.html)

<!-- /form:passes -->

## 1. The request

<!-- form:map1 -->

!html(treadcore-deployables/form/map1.html)

<!-- /form:map1 -->

Paul asked for the following (quoted in full in CI-106):

1. Upgrades for pillboxes and other deployables, bought with resources and currency.
2. Rewards for the kills those upgrades make.
3. Training the net on rewards and game score.
4. A harness with gauntlets that teach placement, as in a tower-defense game,
   and a function that detects the optimal placement and the most kills.
5. A wider net: more senses, and outputs that let a tank set the goal of
   upgrading.
6. Base demands. A pillbox asks for upgrades through the tank's UI, and calls
   for help when it is under attack. Tanks answer.
7. Logistics to keep the deployables alive: workers, animated crawlers and
   jump-pack quadcopters for delivery, and metal from refineries and forges.
8. Settlements that grow. A well-defended settlement attracts refugees, who
   work in its industry making refills.
9. Deployable systems, such as a trailer a tank can drag if it can tow.
10. Tank classes chosen at spawn, as loadouts are chosen in MechWarrior.
11. What all of this changes in orrery.

<!-- form:s1 -->

!html(treadcore-deployables/form/s1.html)

<!-- /form:s1 -->

**The transcript** came in a second message. It is Pacific Deterrent's "The
U.S. Navy's Phalanx Replacement Is Finally Here!" (YouTube, 30 November 2026),
about Phalanx CIWS, RAM and SeaRAM, Coyote, Roadrunner and HELIOS. Section 4.9
maps its systems onto treadcore. Only the mechanics are adapted. The game
models no real ship, unit or event.

<!-- form:g3 -->

!html(treadcore-deployables/form/g3.html)

<!-- /form:g3 -->

## 2. Goals, each with the result that confirms it

<!-- form:map2 -->

!html(treadcore-deployables/form/map2.html)

<!-- /form:map2 -->

The rule before the run applies: each goal says what result would confirm it.
Two standard errors is the bar.

<!-- form:s2 -->

!html(treadcore-deployables/form/s2.html)

<!-- /form:s2 -->

| # | Goal | Confirmed when |
| --- | --- | --- |
| D-G1 | Deployables can be upgraded with supply and metal | sim tests: each mod changes the number it names, and only that one; refused without the price, with a chair tag |
| D-G2 | A deployable's kills are credited and rewarded | `Event::Kill` carries the shooter's entity; the ledger counts kills by pillbox; the bounty arrives in the owner's supply |
| D-G3 | A base asks, and tanks answer | in G37, the rules answer a Defend call within 20 s on ≥ 80% of seeds, and the call is dropped when the base is safe |
| D-G4 | Placement can be scored against an optimum | `fortify::best_sites` finds the hand-proved best tile in G34 to G36. A brain's regret, (best − its kills) / best, is reported for every gauntlet that places |
| D-G5 | Deployables are kept alive by logistics | in G38, a fed pillbox outlives an unfed one by ≥ 2×, and carriers can be shot down or taken |
| D-G6 | Classes and loadouts, with "Line" exactly today's tank | the census on all-Line teams reads today's number to the seed. A mixed team is a family with its own floor |
| D-G7 | Settlements grow, and refugees choose the best-defended one | in G40, refugees go to the better-defended of two towns on ≥ 90% of seeds, and their work raises its output |
| D-G8 | The net senses deployables and can choose to upgrade | old nets widened with zeros play to the seed. A net cloned from the rules passes G34 to G38 above their floors |
| D-G9 | It ships on and does not break the game | census within two standard errors of the line before, or better. Every family and gauntlet floor holds (LR 158's give) |

## 3. What exists today (build on it, do not duplicate)

<!-- form:map3 -->

!html(treadcore-deployables/form/map3.html)

<!-- /form:map3 -->

| Already in the sim or brain | Where | Used by this plan for |
| --- | --- | --- |
| Supply, earned by a side; `Upgrade::DepotStores`; `Command::Buy { upgrade, at }` | `lib.rs` 505, 996 | the currency and the buy path. Other upgrades are new variants of `Upgrade` |
| PROPOSAL-UPGRADES.md: 16 upgrades priced, 1 built | `documentation/` | the price list. D1 builds its pillbox rows first |
| `Command::Tow` and `Job::Haul`: two tanks drag a pillbox or depot | `lib.rs` 979 | the trailer (D6): a hitch in the loadout lets one tank tow alone |
| `PillboyTask::Lift` / `Job::Fetch`: a squad carries a pillbox | `lib.rs` 575 | relocating a deployable to the placement scorer's site |
| `PingKind::{Help, Defend, ...}`, `calls.rs`, `ping_defend_hold` | `lib.rs` 926, brain | the base's help call (D3) is a Defend ping that the world raises for a base |
| `Command::Request { job }` with `Job::{Muster, Build, Fetch, Haul}` | `lib.rs` 975 | a base's upgrade request is a new `Job::Upgrade` |
| Ore, `Deposit`, `Smelter` (ore to shells), `Refinery` (oil), `Harvester` | games 6 to 8 | metal: a new `Forge` turns ore into metal |
| `Carry` workers on roads (shells, supply), lost to splash, taken by tanks | `lib.rs` 491 | crawlers and quads are kinds of carrier |
| `Cycle::improvement`, `upgrade_vs_mend`, `w_mend`, `w_mine`, `w_works` | brain `cycle.rs` | the rules brain's "upgrade" goal |
| `fortify.rs`: the castle, its turret slots | brain | the candidate sites for the placement scorer |
| Net: 7 heads; senses blocks appended last; `Net::widen` pads with zeros | `net.rs`, `senses.rs` | a DEPLOY sense block and a Build head, added at the end |
| Gauntlet: 32 TOML files, floors, `GAUNTLET=1`, orrery nightly | `scenarios/gauntlet` | G34 to G41 |

<!-- form:s3 -->

!html(treadcore-deployables/form/s3.html)

<!-- /form:s3 -->

## 4. Architecture

<!-- form:map4 -->

!html(treadcore-deployables/form/map4.html)

<!-- /form:map4 -->

<!-- form:s4 -->

!html(treadcore-deployables/form/s4.html)

<!-- /form:s4 -->

### 4.1 Principles

- **Deterministic.** Everything new is world state. It is hashed, recorded
  in the replay, and the same on every machine.
- **Old files play as they did.** `Scenario::deployables`, `classes` and
  `settlements` are false when they are absent, as `industry` is. Standard
  matches turn them on, because features ship on by default.
- **Each rule phase bumps `GAME_VERSION`.** That is D1, D2, D5, D6 and D7. *[Correction, 8 December 2026: Section 10's table marks D5b's rule bump "yes" as well, so the phases from D1 to D7 that bump GAME_VERSION are six (D1, D2, D5, D5b, D6 and D7), not five; Section 7's "five times over D1 to D7" counts the same five.]*
  The fleet cannot see a rule change by itself.
- **Every number is a `pub const` in `rules.rs` with its sentence.** Every
  brain choice is a weight in `weights.rs` with a range in `RANGES`. Either/or
  becomes a blend. No decrees.
- **The class "Line" is today's tank, number for number,** so every census
  before this plan can be run again.

<!-- form:s5 -->

!html(treadcore-deployables/form/s5.html)

<!-- /form:s5 -->

### 4.2 Resources: supply and metal

Supply stays a side's currency: it is earned by holding and killing. **Metal**
is new. It is a side's material for upgrades, made from ore by a **Forge**, a
new `StructureKind` sited at a deposit like the Smelter. A Smelter makes
shells and a Forge makes metal, so ore goes to one or the other. That split
is a scalar the brain learns (`w_forge_vs_smelt`).

<!-- form:s6 -->

!html(treadcore-deployables/form/s6.html)

<!-- /form:s6 -->

| Thing | First guess |
| --- | --- |
| Forge | cost 5 material, 1 metal per 2 ore, one every 3 s while staffed |
| Metal store | held by the side (`World::metal[side]`), like supply |
| Refugee labor | each worker housed in a settlement adds 10% to forge and smelter speed, up to +100% |

### 4.3 Deployables and their mods

A pillbox gets `mods: PillboxMods`, with a level for each mod. An upgrade is
`Upgrade::Pillbox(Mod)` bought **at a pillbox** (`at` = the pillbox id). It is
installed by a squad (`PillboyTask::Install`) or by a quad delivery (D5).

<!-- form:s7 -->

!html(treadcore-deployables/form/s7.html)

<!-- /form:s7 -->

| Mod | Levels | Effect | Price per level (supply, metal) |
| --- | --- | --- | --- |
| Caliber | 2 | range 8 → 9 → 10 tiles | 60, 2 / 120, 4 |
| Plating | 2 | health 60 → 75 → 90 | 60, 3 / 120, 6 |
| Autoloader | 1 | reload −30% | 80, 3 |
| Flak | 1 | the anti-drone gun reaches twice as far | 80, 2 |
| Radar | 1 | sees and alarms at 16 tiles; feeds the side's air picture | 60, 2 |
| Magazine | 1 | holds twice the shells; slower to starve | 40, 2 |

**Upkeep keeps turtling honest.** A pillbox fires from `shells`, which already
regrow slowly. A modded pillbox burns 1 more shell per shot per level. It
starves unless fed by a carrier (D5), so a fortress needs a supply line, and
a supply line is something an enemy can cut.

<!-- form:g4 -->

!html(treadcore-deployables/form/g4.html)

<!-- /form:g4 -->

<!-- form:b1 -->

!html(treadcore-deployables/form/b1.html)

<!-- /form:b1 -->

**The trailer.** A `Trailer` is a pillbox in towed mode, a deployable on
wheels. It is silent while hitched and sets up in 3 s when released. Today
two tanks are needed to tow. A loadout with a **hitch** (D6) tows alone at
`TOW_SPEED`. That is how a tank brings a gun forward.

<!-- form:g5 -->

!html(treadcore-deployables/form/g5.html)

<!-- /form:g5 -->

### 4.4 Kills, credit and rewards

- `Event::Kill` (or the event that ends a tank) carries `by_entity`: the
  pillbox, drone or tank that fired. The ledger counts kills, damage and
  held seconds for each deployable.
- **The bounty.** A kill by a deployable pays its owner side
  `BOX_KILL_SUPPLY` (8) and gives the pillbox 1 veterancy, which is +5%
  accuracy, up to 3.
- **For training,** the score a fitness reads adds
  `w_fit_box_kill × deployable kills − w_fit_spent × metal spent`. Both are
  in orrery's fitness, not the game.

<!-- form:s8 -->

!html(treadcore-deployables/form/s8.html)

<!-- /form:s8 -->

### 4.5 Base demands: requests and the help warning

- **Under attack.** A pillbox, depot or settlement hit within the last 3 s
  raises `Event::BaseAlarm { at, level }`. The level runs from 1 to 3, by
  attackers counted and health lost. The world then makes it a `Defend` ping
  for the side, rate-limited to one each 5 s. Bots already answer pings
  (`ping_defend_hold`); a new weight `w_answer_base` blends "answer" with
  "keep my goal".
- **Requests.** A base whose pillbox is weak against what attacks it posts
  `Job::Upgrade { pillbox, upgrade }` through `Command::Request`. The pillbox
  is the requester; the owner's commander posts it on its behalf. The
  person's HUD shows it as a toast: *"Pillbox 3 asks: plating (60 s, 3 m)
  — [U] buy, [G] go"*.
- **Rules brain.** A request becomes a candidate in `Cycle::improvement`,
  weighed by `upgrade_vs_mend` and `w_up_<mod>`, and by posture: Defend leans
  to plating and flak, Fortify to caliber.

<!-- form:s9 -->

!html(treadcore-deployables/form/s9.html)

<!-- /form:s9 -->

### 4.6 Logistics: carriers that keep it alive

`Carry` gets a `mode`:

| Mode | Moves | Load | Risk | Look (client) |
| --- | --- | --- | --- | --- |
| Walker (today's worker) | road route | 10 | splash, taken by a tank | as now |
| **Crawler** | road or open ground at half speed | 20 | armored: two splashes | a six-legged crawler, legs animated |
| **Quad** (jump-pack quadcopter) | straight line, 3× a walker | 4 | shot by interceptors and flak | rotors and a hop-arc in the sprite |

`CarryKind` adds `Metal`. A pillbox becomes a destination: shells and metal
for its mods. The world dispatches carriers from the side's depots and forges
by standing orders, so a person does not micromanage them. The brain's only
choice is the share of carriers given to the front versus the economy
(`w_feed_front`).

<!-- form:s10 -->

!html(treadcore-deployables/form/s10.html)

<!-- /form:s10 -->

### 4.7 Settlements and refugees

- **A settlement is a depot** with a ring of things of its side within
  `BASE_R`. It has `housing` (2 per structure, 4 per depot) and an
  **appeal** = firepower covering it (pillbox guns × mods) + walls + recent
  safety (no alarm in 60 s) − nearby threats.
- **Refugees are neutral walkers** (Paul, 2 December: "Tank crew refugees
  when the tank dies, or at least when it does not get revived"). When a tank is
  destroyed, its crew bails out beside the wreck while the tank is down
  (`DOWNED_TICKS`, 20 s). If an ally revives the tank, the crew climbs back
  aboard. If the 20 s pass without a revive, the crew become refugees. A
  respawned tank starts with a fresh crew at its start, as now. A few
  refugees also drift in from the map's edges each minute in settlement
  matches. A refugee walks to the highest-appeal
  settlement within 60 tiles that has room. Fire scatters them back toward
  the next-best.
- **Housed refugees are workers.** They staff forges and smelters (4.2's
  labor bonus) and crew carriers, so a well-defended settlement grows.
  Refugees killed by a side cost that side supply, so shelling a town is a
  price and not a strategy.

<!-- form:s11 -->

!html(treadcore-deployables/form/s11.html)

<!-- /form:s11 -->

### 4.8 Classes and loadouts

A loadout is slots against a **tonnage budget**. Classes are presets, chosen
in the lobby (and by the scenario for bots).

<!-- form:s12 -->

!html(treadcore-deployables/form/s12.html)

<!-- /form:s12 -->

| Class | Armor | Speed | Shells | Bay | Squad | Special |
| --- | --- | --- | --- | --- | --- | --- |
| **Line** (default) | today's | today's | today's | today's | 4 | none: exactly today's tank |
| Scout | −30% | +30% | −30% | +1 recon | 3 | sees 1.5× |
| Heavy | +40% | −25% | +20% | −1 strike | 4 | no boat |
| Engineer | −10% | −10% | −20% | today's | 6 | builds and installs 30% faster, −1 metal per mod |
| Hauler | +10% | −15% | −20% | −1 strike | 4 | **hitch**: tows a trailer alone; carries 12 material |

For the bot, a team's mix is a set of weights (`w_class_<name>`), a share
that blends classes. "Line only" is the default until a family proves a
mix.

<!-- form:g6 -->

!html(treadcore-deployables/form/g6.html)

<!-- /form:g6 -->

### 4.8b The Fleet Commander tank: a pillbox on tracks

Paul, 2 December: "It would be nice for the main fleet command to have
a tow trailer, or perhaps even a BattleTech experimental deployment on top of
your tank. A Fleet Commander Tank: at that point you are a tank, an upgradable
pillbox. The upgrade is expensive, but very rewarding."

<!-- form:s13 -->

!html(treadcore-deployables/form/s13.html)

<!-- /form:s13 -->

- **What it is.** A tank upgrade, `Upgrade::CommandTurret`, bought at a depot
  of the side. Only the side's fleet commander can buy it: the person, or
  the bot whose `Commander` leads the side. It is one per side at a time.
- **What it gives:**
  - The tank gets a pillbox's **hardpoints** (4.9): an automatic turret
    gun that fires on its own, plus up to 3 stacked weapons, fed by the
    tank's own shells and by carriers that come to it as they come to a
    pillbox.
  - A **hitch**: it tows a trailer alone, as the Hauler class does.
  - Its kills are deployable kills (4.4): bounty and veterancy.
- **Braced mode** (the experimental deployment). A key (**B**) or the
  brain's choice locks the tracks in 3 s. Braced, the tank cannot move; its
  turret's range is +2 and its reload −30%; and it counts as a **base** for
  the help system (4.5) and for a settlement's appeal (4.7). Unbracing takes
  3 s.
- **The price, expensive but rewarding.** 300 supply and 12 metal, about
  five times a pillbox mod. Mobile, it is −15% speed and cannot board a
  boat. Lost, the upgrade is gone: a respawned tank starts plain, as
  PROPOSAL-UPGRADES 1.2 says, but a revive keeps it. Its feed demand is a
  pillbox's, so it needs the logistics too.
- **For the bots.** `w_up_command_turret` weighs it in `Cycle::improvement`.
  `w_brace` blends "brace when the base is attacked and I am in it" against
  "keep moving". Both are on by default with a starting number, and the
  census guards.
- **Proof:** a sim test, *a braced commander turret fires as a pillbox and
  does not move*; and gauntlet **G44, the commander holds the gate**: a
  braced commander with a gun and a launcher holds a gap against two tanks
  and a drone swarm for 60 s.
- **Phase:** D6, with classes and the hitch. It reuses D1's mods and D5b's
  hardpoints, so it comes after them.

<!-- form:g7 -->

!html(treadcore-deployables/form/g7.html)

<!-- /form:g7 -->

### 4.9 Layered point defense (from the transcript)

The transcript describes a ship's defense in layers. In order of range:
long-range missiles far out, cheap drone-killers in the middle, a missile
launcher as the last line, and the old gun behind it. Its lessons carry over
to the game as follows.

<!-- form:s14 -->

!html(treadcore-deployables/form/s14.html)

<!-- /form:s14 -->

| Transcript | Lesson | In treadcore |
| --- | --- | --- |
| Phalanx: a gun that finds, tracks and shoots on its own, short range, about 20 s of fire | the last line must decide alone, and its magazine is small | **Gun mount** (today's pillbox gun, the default). The anti-drone gun is automatic. `Magazine` (4.3) is its depth |
| Closed-loop spotting: the radar watches its own bullets and corrects | accuracy grows during a burst | the Gun's hit chance on a drone rises 10% a shot on the same target, up to +30%, and resets on a new target |
| SeaRAM: the Phalanx's own mount with an 11-round launcher in place of the gun; carriers keep the Phalanx beside RAM | **layers stack, if they are fed** | a pillbox has **hardpoints**: the Gun, plus up to 3 weapons from Launcher, Laser and Rack (Paul, 2 December: "Weapons can stack, but you need logistics to support them"). See *stacking and upkeep* below |
| RAM reaches about 5 miles against 1, so there is time for a second shot | range buys a second chance | **Launcher**: drone and longshot kills at 2.5× the gun's anti-drone range, 11 rounds (21 with Magazine), homing, 1 metal a round |
| A kill at half a mile still throws debris into the ship | a close kill is not clean | a drone killed within 2 tiles of what it dived at still does 25% of its damage |
| Centurion: a land Phalanx **on trailers** that shot rockets and mortar rounds down over a base | point defense can be towed, and can stop indirect fire | the **trailer** (4.3) with a Gun mount and the C-RAM mod kills **mortar shells in flight** within 4 tiles of itself, one per 2 s, 50% each |
| Coyote, about a tenth of a RAM; Roadrunner lands and is used again | a cheap layer under the dear one | **Rack**: 4 short-range interceptor drones that launch on their own; one that finds no target comes back to be used again |
| HELIOS laser: the shot costs electricity, limited by weather, range and heat | cheap per shot, but capped by power and heat | **Laser**: needs a powered plant in `POWER_RANGE`, no ammunition, short range, heat (3 shots, then 4 s to cool) |
| SPY-6 sees smaller things farther; SEWIP jams seekers | sensors and electronic warfare are a layer of their own | Radar (4.3); the existing Jammer; a jammed longshot loses its homing and lands off by up to 3 tiles |
| USS Stark: the Phalanx was on standby and never fired | a defense works only if it is switched on and trusted | a mount needs crew. An unpowered Laser or an unfed Launcher is **on standby**, shown red on the HUD. It is a sense, and it raises the base's request |
| Cheap drones drain dear missiles, and the side that runs out of shots first loses | **cost exchange** and **saturation** | a side's spend per kill is in the ledger. `w_layer_cheap` blends matching a cheap layer to cheap threats (Rack, Laser) against "best kill chance" (Launcher). Swarms timed to arrive together are a gauntlet |
| Reloading in a fight is slow handwork | magazines are a logistics problem | a Launcher reloads only by carrier delivery (4.6), 1 round each 3 s. That is D5's job |
| Fratricide: one ship's Phalanx locked on chaff and hit another ship | an automatic gun can hit friends | not adopted. Pillboxes never fire on their own side, as today |

**Stacking and upkeep.** Every weapon on a pillbox has a feed it must be
given each minute: a Launcher needs rounds and metal, a Laser needs power, a
Rack needs drones, and the Gun needs shells. The pillbox's **feed demand** is
the sum. Carriers (4.6) and power plants supply it. When the supply falls
short, weapons go on **standby**, the last installed first, until the demand
fits. A stacked pillbox is strong only as long as its base can feed it, which
makes logistics the limit instead of a hard cap. Each weapon also adds
`STACK_HEALTH` (+10) and takes a hardpoint. A fourth hardpoint is a base
upgrade.

<!-- form:g8 -->

!html(treadcore-deployables/form/g8.html)

<!-- /form:g8 -->

<!-- form:b2 -->

!html(treadcore-deployables/form/b2.html)

<!-- /form:b2 -->

**Battleships.** A boat (`Tank::boat`) can take one mount as a tank upgrade,
bought at a depot. That puts point defense on the water. Today one hit sinks
a boat, so a Rack or Launcher on a boat is a convoy escort, not armor.

<!-- form:g9 -->

!html(treadcore-deployables/form/g9.html)

<!-- /form:g9 -->

New gauntlets: **G42 the swarm comes first** (drones timed to empty a
Launcher before a longshot arrives; pass if the target lives, and the rules
must keep a round back) and **G43 the trailer over the base** (a C-RAM
trailer under mortar fire; pass if the depot lives 60 s). New senses for
DEPLOY: the nearest own mount's kind (4, one-hot), its magazine share, and
standby. That makes the block **32**.

<!-- form:g10 -->

!html(treadcore-deployables/form/g10.html)

<!-- /form:g10 -->

## 5. The brain and the net

<!-- form:map5 -->

!html(treadcore-deployables/form/map5.html)

<!-- /form:map5 -->

<!-- form:s15 -->

!html(treadcore-deployables/form/s15.html)

<!-- /form:s15 -->

### 5.1 The rules brain (first, because it teaches the net)

- **A goal: upgrade.** `Cycle::improvement` gains upgrade candidates: base
  requests (4.5) and the brain's own view of a weak pillbox. It already holds
  the slot for them (`upgrade_vs_mend`).
- **Answering the base.** `w_answer_base` (0 to 1, start 0.6), a blend of
  goal and call. Threat and distance raise or lower it.
- **Placement.** `fortify.rs` asks `best_sites` (5.2) for turret slots in
  place of its fixed ring. `w_place_scored` blends ring and scorer, start
  1.0, on by default.

<!-- form:s16 -->

!html(treadcore-deployables/form/s16.html)

<!-- /form:s16 -->

### 5.2 The placement scorer and the oracle

`fortify::site_value(world, side, at) -> f32` is a cheap, deterministic sum:

- **approach cover:** the share of A* routes from enemy spawns and depots to
  our depot that pass within the gun's range of `at`. The routes are counted
  on a coarse grid, once per map.
- **mutual support:** the number of own pillboxes whose range covers `at`.
  It is capped, because two are enough.
- **standoff:** distance outside the enemy mortar's comfortable ring (12+)
  from the nearest cover.
- **sight:** the share of the gun ring not blocked by forest or wall.
- **feed:** the route length from the nearest depot (shorter is cheaper to
  keep alive).

<!-- form:s17 -->

!html(treadcore-deployables/form/s17.html)

<!-- /form:s17 -->

Weights `w_site_*` blend the terms. `best_sites(k)` returns the top k after
suppressing neighbors.

<!-- form:g11 -->

!html(treadcore-deployables/form/g11.html)

<!-- /form:g11 -->

<!-- form:b3 -->

!html(treadcore-deployables/form/b3.html)

<!-- /form:b3 -->

**The oracle**, for gauntlets and labels only, is `GAUNTLET_ORACLE=1`. For
each candidate tile on a placement gauntlet, it plays N seeds with a pillbox
fixed there and counts kills and survival. The argmax is the **optimum**. A
brain's **placement regret** = (optimum kills − its kills) / optimum kills.
The oracle checks the scorer: if the scorer's top 3 do not include the
oracle's best on a file, the scorer's weights are wrong, and the census can
tune them.

<!-- form:g12 -->

!html(treadcore-deployables/form/g12.html)

<!-- /form:g12 -->

### 5.2b Optimizing the whole build: where, and what to fit

Paul, 2 December: "Verify that we thought about creating a system where the
placement of the pillbox and its upgrades can be optimized. We can take a
best-case solution now". Placement alone is not enough. The question is
**which sites, with which weapons and mods, within the supply, the metal and
the feed the base can carry**. It is answered at three levels: a quick
answer now, a checker for the truth, and learning that closes the gap.

<!-- form:s18 -->

!html(treadcore-deployables/form/s18.html)

<!-- /form:s18 -->

1. **The best answer now: greedy by value per cost.** The planner is
   `fortify::plan_build(world, side, budget) -> Vec<(site, fit)>`.
   - Read the **threat mix** from the ledger: the shares of attacks by
     tanks, drones and shells over the last 2 minutes. Until the ledger has
     2 minutes, use the scenario's guess.
   - Find the candidate sites with `best_sites(k)`.
   - For every candidate step (a new pillbox at a site, or a weapon or mod
     added to an existing one), compute **marginal value** =
     `site_value` × the expected kills its weapon adds against the threat
     mix. A Launcher is worth more against drones and longshots, Plating
     against tanks, the C-RAM mod against shells. Overlap with what already
     covers the site lowers the value.
   - Divide by **cost**: supply + metal + the feed per minute it adds,
     weighted by `w_cost_feed` (feed is the scarce one).
   - Take the best step that fits the budget and the base's spare feed.
     Repeat until nothing fits.

<!-- form:g13 -->

!html(treadcore-deployables/form/g13.html)

<!-- /form:g13 -->

   Greedy by value per cost is the standard best quick answer to a budgeted
   choice like this, and it is deterministic and fast enough to run every
   decision. The rules brain uses it, and it is what the HUD's placement
   overlay and "recommended upgrade" show a person.
2. **The truth: the oracle searches builds, not only sites.** In a
   placement gauntlet the oracle takes the planner's top 5 sites and, for
   each, the top 4 fits that the budget allows. It plays every pair on N
   seeds (`GAUNTLET_ORACLE=1`) and keeps a beam of the best 3 to extend with
   a second pillbox. The best measured build is the **optimum**: most kills,
   with survival as the tie-break. Regret is measured against it, as in 5.2.
3. **Closing the gap.** The `w_site_*`, `w_cost_feed` and threat-value
   weights are in `RANGES`, so orrery's search tunes the planner toward the
   oracle: the fitness on G34 to G36 and G42 to G43 is minus the regret. The
   oracle's builds are also the labels the net imitates (5.4). A net whose
   Build head beats the planner's regret shows it has learned something the
   planner has not.

<!-- form:g14 -->

!html(treadcore-deployables/form/g14.html)

<!-- /form:g14 -->

<!-- form:b4 -->

!html(treadcore-deployables/form/b4.html)

<!-- /form:b4 -->

**Proof (D4):**
- On G34 to G36, the planner's build is within 25% of the oracle's kills.
- With a doubled budget, the planner's build does not do worse than with
  the plain budget.
- A test: with the feed cut in half, the planner fits fewer weapons and
  none go on standby.

<!-- form:g15 -->

!html(treadcore-deployables/form/g15.html)

<!-- /form:g15 -->

### 5.3 The net: senses and outputs

**A new sense block, DEPLOY,** appended after ECON. Old nets widen with zeros
and play to the seed. That is the LR 97 rule.

<!-- form:s19 -->

!html(treadcore-deployables/form/s19.html)

<!-- /form:s19 -->

| Sense | Count |
| --- | --- |
| side's metal / 50, supply / 200 | 2 |
| nearest own pillbox under alarm: sine, cosine, nearness, health, shells, alarm level | 6 |
| nearest open request: sine, cosine, nearness, is-upgrade, is-defend | 5 |
| best site (`best_sites(1)`): sine, cosine, nearness, value | 4 |
| own class, one-hot (5) | 5 |
| towing, has hitch | 2 |
| nearest settlement's appeal, free housing / 10 | 2 |
| nearest own pillbox's weapons: which of 4 are fitted, feed met (share), weapons on standby (share) | 6 |
| **DEPLOY** | **32** |

**A new head, Build,** appended last, with 6 choices: hold; place a pillbox
at the best site; upgrade the alarmed pillbox (the mod the rules would pick);
answer the nearest request; hitch or unhitch; send a quad to the alarmed
pillbox. The new head's output rows are added with zero weights and the
choice is **masked to hold** until the gauntlets G34 to G38 teach it, as the
Squad head was until LR 131. The masking is a Caps switch (`net_build_head`),
off by default until D8's rule passes, then on.

<!-- form:g16 -->

!html(treadcore-deployables/form/g16.html)

<!-- /form:g16 -->

### 5.4 Training with rewards and score

1. **Imitation first.** `tools/bc` clones the rules on the new gauntlets and
   on settlement matches. The labels are the rules' Build choices and the
   oracle's sites.
2. **Then fitness.** orrery's search and crucible's islands score a net by
   game score + `w_fit_box_kill` × deployable kills + gauntlet passes −
   regret. The fitness is a plan setting in orrery, not a game rule.
3. **Guard.** The families and every gauntlet floor gate promotion, as
   today (LR 143, 158).

<!-- form:s20 -->

!html(treadcore-deployables/form/s20.html)

<!-- /form:s20 -->

## 6. The gauntlets: the placement harness

<!-- form:map6 -->

!html(treadcore-deployables/form/map6.html)

<!-- /form:map6 -->

New files in `scenarios/gauntlet`, each with a floor at today's success
(LR 141's rule) once read. New `[expect]` keys: `kills_by_deployables >= n`,
`placement_regret_max`, `answered_within_s`, `refugees_at = { settlement, n }`.

<!-- form:s21 -->

!html(treadcore-deployables/form/s21.html)

<!-- /form:s21 -->

| File | Teaches | Pass |
| --- | --- | --- |
| G34 one pillbox, one choke | place where routes funnel | regret ≤ 0.25 |
| G35 two pillboxes support | spacing, overlap | regret ≤ 0.25 and both alive |
| G36 the budget | choose a mod against the attacker (drones → flak, tanks → plating) | the attack fails |
| G37 the base calls | answer a Defend call, leave when safe | within 20 s; back to the goal after |
| G38 keep it fed | assign carriers to a starving pillbox | the pillbox fires at 60 s |
| G39 the trailer to the ford | Hauler tows a trailer, deploys at the crossing | ≥ 1 kill by the trailer |
| G40 refugees choose | defend one of two towns | refugees housed in it ≥ 3 |
| G41 the loadout | pick a class against a given enemy | wins ≥ the Line's rate |

**The tower-defense feel:** G34 to G36 give a fixed budget and waves of
attackers on routes. Score = kills by deployables, and the oracle's optimum
is printed beside the brain's.

<!-- form:g17 -->

!html(treadcore-deployables/form/g17.html)

<!-- /form:g17 -->

## 7. What changes in orrery

<!-- form:map7 -->

!html(treadcore-deployables/form/map7.html)

<!-- /form:map7 -->

- **The nightly gauntlet** reads every file in `scenarios/gauntlet`, so the
  new files run without a change. `Results, Gauntlet` gains columns for
  regret and deployable kills (from the tsv).
- **The plan** (`tools/plans/treadcore.py`): new weights (`w_answer_base`,
  `w_up_*`, `w_site_*`, `w_feed_front`, `w_forge_vs_smelt`, `w_class_*`) are
  searchable once in `RANGES`. A new family, **fortress**
  (`plan/families.json`), is a settlement match with its own floor.
- **Evidence resets** at each `GAME_VERSION` bump, already enforced. Expect
  the queue to empty its evidence five times over D1 to D7. Batch the
  bumps if the fleet is short of time.
- **Nets.** `tools/nets.py` and `growth.py` learn the new SENSES and OUTPUTS
  sizes through `Net::widen`. A net file states its sizes, and a promoted net
  of the old sizes keeps working.
- **Fitness.** `w_fit_box_kill`, `w_fit_spent` and regret are plan settings.
- **crucible (CUDA)** twins of G34 to G41 come after the CPU files read
  stably, as G23 to G28 did.
- **Auto mode** keeps pushing promotions. Pull with `git pull --rebase`
  before each phase's push.

<!-- form:s22 -->

!html(treadcore-deployables/form/s22.html)

<!-- /form:s22 -->

## 8. Game balance (first guesses, for the census to move)

<!-- form:map8 -->

!html(treadcore-deployables/form/map8.html)

<!-- /form:map8 -->

- **Turtling** is checked by upkeep (4.3) and by the supply line, and two
  levels per mod is a cap. Watch the match length, which Paul wants longer
  (PROPOSAL-UPGRADES 2), and the attacker's win rate in the fortress family.
- **Snowball:** bounties are small (8) next to a tank kill (10), and
  veterancy is capped at 3.
- **Refugees:** the appeal favors defense, not size, so a small,
  well-guarded town can out-draw a sprawling one.
- **Classes:** the budget is equal in tonnage. A class whose win rate in
  the mixed family moves more than two standard errors from Line's is
  re-priced.

<!-- form:s23 -->

!html(treadcore-deployables/form/s23.html)

<!-- /form:s23 -->

## 9. How a person is expected to play it

<!-- form:map9 -->

!html(treadcore-deployables/form/map9.html)

<!-- /form:map9 -->

1. **Lobby:** choose a class. Line is the default, and the tooltip shows the
   tonnage.
2. **Early:** drive, take pillboxes, build a forge at ore. Supply and metal
   show on the HUD beside material.
3. **Fortify:** press **P** for the placement overlay, a heat map of
   `site_value`. Order the squad to build or lift a pillbox there. Open the
   works tab, or click a pillbox, to buy a mod.
4. **Answer:** a red ring and toast when a base calls. **G** goes to it and
   **U** buys the asked mod remotely, delivered by quad.
5. **Haul:** a Hauler presses **T** near a trailer to hitch, drives, and
   presses **T** again to set it up.
6. **Grow:** refugees stream to the safest town. More workers mean more metal
   and more upgrades. SKILL=0.6 remains the dial for the bots.

<!-- form:s24 -->

!html(treadcore-deployables/form/s24.html)

<!-- /form:s24 -->

## 10. The phases

<!-- form:map10 -->

!html(treadcore-deployables/form/map10.html)

<!-- /form:map10 -->

Each phase is one synchronous step: code, tests, records, then commit and
push when Paul asks.

<!-- form:s25 -->

!html(treadcore-deployables/form/s25.html)

<!-- /form:s25 -->

| Phase | Builds | Rule bump | Confirming result (written before the run) |
| --- | --- | --- | --- |
| **D0** | this plan | — | Paul's review |
| **D1** | metal, Forge, `Upgrade::Pillbox(Mod)`, install, upkeep; PROPOSAL rows for pillboxes | yes | sim tests per mod; census within 2 SE (no bot buys yet) |
| **D2** | kill credit by entity, ledger columns, bounty, veterancy | yes | `a_pillbox_kill_pays_its_side`; census within 2 SE |
| **D3** | `BaseAlarm`, world-made Defend ping, `Job::Upgrade`, `w_answer_base`, rules buy mods | no | G37 ≥ 80%; census within 2 SE, families hold |
| **D4** | `site_value`, `best_sites`, oracle, regret; G34 to G36; fortify uses it | no | the scorer's top 3 hold the oracle's best on G34 to G36; floors set |
| **D5** | crawler, quad, `CarryKind::Metal`, feeding pillboxes; client animation | yes | G38; census within 2 SE |
| **D5b** | hardpoints and stacking with feed demand (Gun, Launcher, Laser, Rack), spotting, debris, C-RAM on a trailer, boat mounts, standby (4.9); G42, G43 | yes | G42 and G43 floors set; a Launcher outranges a Gun in a sim test; census within 2 SE |
| **D6** | classes and loadouts, hitch, trailer, the Fleet Commander's turret and braced mode (4.8b); lobby UI; G39, G41, G44 | yes | all-Line census to the seed; mixed family has a floor |
| **D7** | settlements, appeal, refugees, labor; G40; fortress family | yes | G40 ≥ 90%; fortress family floor |
| **D8** | DEPLOY senses, Build head (masked), bc on G34 to G40, orrery fitness | no | widened nets to the seed; a cloned net above floors on G34 to G38, then the head unmasked |
| **D9** | balance pass: census, families, prices | maybe | each change outside 2 SE or reverted |

## 11. Git, for each phase

<!-- form:map11 -->

!html(treadcore-deployables/form/map11.html)

<!-- /form:map11 -->

```sh
git pull --rebase                       # orrery's auto mode may have moved main
cd ~/code/orrery && git pull --rebase && cd -
cargo test -p treadcore-sim -p treadcore-brain
GAUNTLET=1 GAUNTLET_RUNS=200 make ...   # the phase's files (CENSUS.md for the census)
git add -A && git commit -m "LR 16x: <phase>"   # only when Paul asks
git push                                 # only when Paul asks
```

<!-- form:s26 -->

!html(treadcore-deployables/form/s26.html)

<!-- /form:s26 -->

## 12. Open questions for Paul

<!-- form:map12 -->

!html(treadcore-deployables/form/map12.html)

<!-- /form:map12 -->

1. ~~Mount slot or stacking?~~ Answered on 2 December: weapons stack,
   limited by logistics (4.9, *stacking and upkeep*).
2. ~~Refugees from stranded squads?~~ Answered on 2 December: the crew
   become refugees when the tank is not revived within its 20 s down (4.7).
3. ~~Classes in the census?~~ Answered on 2 December: "Census all-Line is
   fine".
4. ~~Order?~~ Answered on 2 December: "Start D4", the placement planner
   first, on today's pillboxes.

<!-- form:s27 -->

!html(treadcore-deployables/form/s27.html)

<!-- /form:s27 -->

## 13. Record of changes to this subject

<!-- form:map13 -->

!html(treadcore-deployables/form/map13.html)

<!-- /form:map13 -->

- **2 Dec 2026, D0.** Both repos pulled (treadcore to 87efec4, orrery to its
  main). Read PROPOSAL-UPGRADES, LAB-REPORT-PILLBOYS, the sim's types, the
  net's heads and senses, and the gauntlet files. Wrote this plan, LR 159,
  backlog 99, CI-106 and journal 0134. No code was changed and nothing was
  committed. Why: Paul asked for the plan in phases first, starting from the
  goals and the architecture.
- **2 Dec 2026, D0 addendum.** Paul sent the transcript (Pacific
  Deterrent, the Phalanx replacement). Its systems are mapped in section
  4.9: one mount and one weapon, closed-loop spotting, the Launcher's reach,
  debris, the Centurion-style C-RAM trailer, the cheap Rack, the power- and
  heat-limited Laser, standby, cost exchange and saturation, and slow
  reloads. Fratricide was not adopted. G42, G43 and phase D5b were added, and
  DEPLOY grew to 32 senses. Why: the transcript is a working layered defense,
  and it gives the upgrades a shape of their own (layers and ranges), not
  just bigger numbers.
- **2 Dec 2026, D0 answers.** Paul: "Weapons can stack, but you need
  logistics to support them. Yes. Tank crew refugees when the tank dies, or at
  least when it does not get revived ... Verify that we thought about
  creating a system where the placement of the pillbox and its upgrades can
  be optimized. We can take a best-case solution now". Changed:
  - 4.9: the single mount became hardpoints with a feed demand, and
    weapons go on standby when unfed;
  - 4.7: refugees come from a crew not revived within `DOWNED_TICKS`;
  - new 5.2b: the build planner (greedy by value per cost), the oracle's
    beam search over sites and fits, and the planner tuned toward the
    oracle;
  - the DEPLOY senses: "which weapons fitted, feed met, on standby";
  - section 12: questions 1 and 2 closed.

<!-- form:s28 -->

!html(treadcore-deployables/form/s28.html)

<!-- /form:s28 -->

<!-- form:g18 -->

!html(treadcore-deployables/form/g18.html)

<!-- /form:g18 -->

  Why: stacking makes logistics the limit, as Paul wants, and the planner is
  the best answer available now, with a checker that measures how far off
  it is.
- **2 Dec 2026, D0 closed.** Paul: "Yes, census all-Line is fine. Commit,
  push, then start D4", and the Fleet Commander tank. Added 4.8b (the
  commander's turret, its hitch, braced mode, its price, G44, phase D6).
  Closed questions 3 and 4. D0 committed and pushed. D4 next.
- **2 Dec 2026, D4a begun: the rule before the run.** D4 is split. **D4a**
  adds the planner (`siting.rs`), placement files P1 to P3
  (`scenarios/placement/`) and the oracle (`PLACEMENT=1`). It changes no
  bot's behavior and no default, so it needs no census. **D4b** has the
  rules brain place with the planner (on by default, census and families),
  and adds G34 to G36 as brain gauntlets. The measure is
  **kill-equivalents**, kills + damage / 100, because a lone pillbox
  (15 a shot, 2 s reload, 8 tiles, against 100 armor and a 10-tile gun)
  seldom finishes a tank by itself. *D4a is confirmed if* the planner's
  regret against the oracle is ≤ 0.25 on each of P1 to P3, and the
  optimum is within 1.5 tiles of the planner's top 3 on at least two of
  them. *If not,* the planner's weights (`SiteWeights`) are moved, and the
  oracle's table says which way, before D4b begins.
- **2 Dec 2026, D4a, first oracle run (20 seeds a site): not confirmed.**
  P1 regret 0.00 (the planner's site is the optimum, rank 1 of 140). P3
  regret 0.15 (optimum in the top 3). P2 regret 0.50 and 0.64: the planner
  bunched both pillboxes 3 tiles apart between the gaps, and its second
  site ranked 127 of 132. The two together were worth 0.78, while the
  oracle's best placement for the first was worth 1.55 and for the second
  2.17. Reading: a tank's gun reaches 10 tiles and a pillbox's 8, so from
  the gaps an attacker shoots the middle sites without being shot, and the
  planner did not count that. Also, most sites read ± 0.00: the seeds
  played the same match. Changed:
  - `SiteWeights::exposure` (1.0), attackers' ground between 8 and 10
    tiles with a clear line and covered by none of ours, subtracted;
  - the attackers in P1 to P3 start on a heading and reload drawn by the
    seed.

<!-- form:g19 -->

!html(treadcore-deployables/form/g19.html)

<!-- /form:g19 -->

<!-- form:g20 -->

!html(treadcore-deployables/form/g20.html)

<!-- /form:g20 -->

<!-- form:g21 -->

!html(treadcore-deployables/form/g21.html)

<!-- /form:g21 -->

<!-- form:b5 -->

!html(treadcore-deployables/form/b5.html)

<!-- /form:b5 -->

  Rerun against the same rule.
- **2 Dec 2026, D4a, second oracle run: not confirmed.** P1 regret 0.00
  and P2 0.05 and 0.05 (exposure ended the bunching: the pair went from
  0.78 to 2.05). P3 regret 0.45: same site, but with the attackers' drawn
  starts it reads 1.13 ± 0.23 against the oracle's 2.05 ± 0.00
  two tiles north. The optimum is in the top 3 on P1 only. Reading: **the
  measure saturates.** Two attackers make 2.05 (both killed) the ceiling,
  and many sites reach it, so ties hide the ranking. Changed:
  - every file sends four attackers;
  - the oracle writes every site it measures, with the planner's terms
    for it (`placement-sites.tsv`);
  - `scripts/fit-siting.py` fits `SiteWeights` to that table by least
    mean regret.

<!-- form:g22 -->

!html(treadcore-deployables/form/g22.html)

<!-- /form:g22 -->

  Paul: "Continue. Implement. Assume my agreement."
- **2 Dec 2026, D4a, third oracle run (four attackers): the measure was
  wrong, not the planner.** The table is bimodal: sites read 0 or exactly
  2.05. A trace of P1 showed why. The bait, seat 0's only tank, dies at
  about 43 s, its side is gone, and the world ends the match with the
  pillbox still standing. Every site was capped at what it did before the
  bait died. And 2.05 was one tank finished, counted twice: 105 damage as
  1.05 plus the kill as 1. Changed (harness only, not the game):
  - `play_out = true` in a scenario plays its seconds to the end, and the
    runner asks the world on, a tick at a time, after it calls the match
    over;
  - `worth` is damage ÷ a tank's armor, so a kill is counted once, and
    `pillbox_kills` keeps the count of kills.

<!-- form:g23 -->

!html(treadcore-deployables/form/g23.html)

<!-- /form:g23 -->

  The brain's 183 tests pass. Run three's regrets (P1 0.00, P2 0.09 and
  0.09, P3 0.14) are void, read on the wrong measure. Rerun.
- **2 Dec 2026, D4a, fourth oracle run (played out): a second cap, the
  magazine.** P1 0.00, P2 0.12 and 0.16, P3 0.27; 194 of P2's sites read
  exactly 1.05, one tank finished. A pillbox holds 8 shells and 7 hits
  finish a tank, and with no depot it is left with one shell regrown every
  10 s. That is the transcript's magazine depth, and D5's reason to exist.
  The fit (feed 0.4, exposure 0.5) cut mean regret from 0.138 to 0.078,
  but only on P3, and P3 left out of the fit read 0.271. So it is not
  taken. Changed:
  - each file has a depot of seat 0 beside home;
  - `feed` is the game's rule: 1 within `PILLBOX_SUPPLY_REACH` (12) of
    home, else 0.

<!-- form:g24 -->

!html(treadcore-deployables/form/g24.html)

<!-- /form:g24 -->

  A quick check (2 seeds, a 6-tile grid) reads from 0.2 to 2.85, with no
  ceiling, and the planner spreads P2's pair on its own. The full run is
  next.
- **2 Dec 2026, D4a on the fleet.** Paul: "Yes, push to orrery too,
  option 2". Changes:
  - treadcore dd7bfc4: the D4a code, on main, so the fleet builds it;
    `PLACEMENT_FILES` picks files, so each file can be its own job;
  - orrery 53d2e3a: `placement` is a harness kind
    (`fleet-queue.py $Q new placement runs=20 grid=2 files=p3`), with its
    tables in the job's out; documented in docs/fleet-train.md, and not
    in the rotation.

<!-- form:g25 -->

!html(treadcore-deployables/form/g25.html)

<!-- /form:g25 -->

<!-- form:b6 -->

!html(treadcore-deployables/form/b6.html)

<!-- /form:b6 -->

  The talk between machines is option 2: a Claude Code session on the
  Mac, in `~/code/orrery`, reached from this one by message once both
  have Remote Control on.
- **2 Dec 2026, D4a, the first fleet reads (fed pillboxes, 20 seeds a
  site).** On boburner: P1 took 42 s and P3 32 s, against more than an
  hour here, so the local fifth run was stopped. P1: regret 0.16
  (planner 2.28 ± 0.22, optimum 2.70 at (68.5, 68.5)). P3: regret 0.05
  (2.84 ± 0.01 against 2.99 ± 0.01). Both are under 0.25, and neither
  optimum is in the top 3, among many sites close to it. P1's table shows
  a step the planner did not have: within 8 tiles of home, sites read 2
  to 2.7; just beyond, nearly 0, whatever their cover. The planner's own
  pick is at exactly 8.0 (2.28), and its neighbors at 8.25 read 0.09 and
  0.14. The attackers come to home and stop to shoot it, and a pillbox
  that reaches them then fires while they are busy. Added:
  `SiteWeights::guard` (0.5), the sixth term, 1 within `PILLBOX_RANGE`
  of home. The fleet reruns P1 to P3 with it, and fit-siting.py fits it.
- **2 Dec 2026, D4a, the fleet's P2 (r0347, dd7bfc4, without guard; on
  saskatchewan-2, 731 s).** The first pillbox: regret 0.25, at the limit
  (2.08 ± 0.20 against 2.75 at (60.5, 68.5)). The second: regret 0.33,
  rank 103 of 131, not confirmed. Its table: the planner's pick, forward
  at (70.5, 64.5) and about 12 tiles from home, leaves the pair at 2.08,
  while the second placed almost anywhere behind home, covering nothing,
  leaves them at about 2.4. A forward pillbox is found alone and draws the
  fight away. The optimum (64.5, 70.5), 3.12 ± 0.08, sits between the
  first pillbox and home, 4 tiles from home, with exposure 0. Guard (1
  there, 0 at the planner's pick) is the term that tells them apart. It is
  in 7deb243, and the fleet reruns P1 to P3 on it.
- **2 Dec 2026, D4a, the guard reruns (7deb243; r0349 P1 on jaguaribe,
  r0350 P2 on columbia, r0351 P3 on whitewolf): not confirmed.** P1 0.16
  and P3 0.05, picks unchanged. P2's second pillbox moved from the forward
  site to (64.5, 69.5), regret 0.33 to 0.22, optimum now in its top 3.
  P2's first pillbox: 0.32, rank 120 of 140. The fit (exposure 2.0) gains
  only on P2's second, and P2 left out of the fit reads 0.266, so it is
  not taken. Both failures are one site: (64.5, 66.5), exactly 8.0 tiles
  from home, the planner's first pick in P1 and in P2, and the worst of
  the sites within reach (P1: 2.28 ± 0.22, while sites 2 to 4 tiles
  further in read 2.5 to 2.7). An on/off guard cannot tell just inside
  from well inside. Changed: guard is graded, whole within `GUARD_FULL`
  (6 tiles) of home and falling to nothing at 8. The first unit test now
  asks that the first site guards home on the way in, well within its
  reach and on the gap's side, not that it reaches the gap. A pillbox
  forward at the gap meets the attackers alone; that is what the oracle
  showed. The oracle's tables match to the digit across machines
  (boburner and whitewolf, P3), so the fleet's reads may be pooled across
  machines. They are not a census.
- **2 Dec 2026, D4a, graded guard (f7e7fc6; r0352 P1 and r0354 P3 on
  boburner, r0353 P2 on saskatchewan): close, not confirmed.** Regret:
  P1 0.044 (the pick moved off the edge to (64.5, 68.5), rank 3 of 140),
  P2's first 0.247, P2's second 0.269, P3 0.050; mean 0.184 to 0.153.
  The optimum is in the top 3 on none. The fit again moves only exposure
  to 2 and gains only on P2's second (0.269 to 0.208); P2 left out reads
  0.258, so it is not taken. What is left:
  1. P2's pair. Each pillbox, the other held, does best at (60.5, 72.5),
     about 4.5 tiles from home (3.5 to 3.6), where the planner put them 5
     to 6 out (2.63). A lone pillbox does best about 7 out (P1). The greedy
     planner scores the first pillbox as if it will stand alone.
  2. The top-3 condition reads noise. Dozens of sites lie within a few
     hundredths of each other (P3: the optimum 2.99, the pick 2.84, many
     at 2.85).

<!-- form:g26 -->

!html(treadcore-deployables/form/g26.html)

<!-- /form:g26 -->

<!-- form:g27 -->

!html(treadcore-deployables/form/g27.html)

<!-- /form:g27 -->

<!-- form:g28 -->

!html(treadcore-deployables/form/g28.html)

<!-- /form:g28 -->

<!-- form:g29 -->

!html(treadcore-deployables/form/g29.html)

<!-- /form:g29 -->

  Put to Paul: (a) restate the top-3 condition as the best measured of the
  planner's top 3 within two standard errors of the optimum, judged on the
  next run only; (b) score the pair together, not greedily.
- **2 Dec 2026, D4a, the rule restated (Paul: "Yes, do a and b").** This
  is changed after seeing the data, and is written here before the run it
  judges. *D4a is confirmed if,* on the next fleet run of P1 to P3:
  - regret ≤ 0.25 in every case (the four cases: P1, P2's two, P3); and
  - on at least two of the three files, the best measured of the
    planner's top three sites is within two standard errors of the
    optimum. Both errors are combined, √(se_best² + se_top²), and the
    oracle now measures the planner's top three explicitly.

<!-- form:g30 -->

!html(treadcore-deployables/form/g30.html)

<!-- /form:g30 -->

  (b): the pair is scored together. Several planner's pillboxes of one
  owner are planned at once (`siting::plan_joint`), each site scored with
  the others standing: Σ value(sᵢ | the rest). Greedy scored the first as
  if it would stand alone.
- **2 Dec 2026, D4a, (a) and (b) built.** `siting::plan_joint` (a beam
  of 10; a pair scored together, each site with the others standing). The
  scenario runner plans every planner's pillbox of a file at once. The
  oracle measures the planner's top three whatever the grid, and writes
  `top3_best` and `top3_within_2se`. A seventh planner test: the joint
  pair is worth no less than greedy's. The brain's 184 tests pass. The
  Mac session's read-only analysis of f7e7fc6: in all four cases the
  optimum has *less* cover than the pick, and no weight fixes P2 (its
  optimum would need exposure about 6, and 6 breaks elsewhere). If the
  joint run does not confirm, the next change is a saturating cover: a
  pillbox's magazine and life cap what more cover can give.
- **2 Dec 2026, D4a, the joint planner (f16926d; r0355 to r0357): (b)
  refuted.** Regret: P1 0.047 (top 3 within 2 se: yes), P2 0.327 and
  0.351 (no), P3 0.050 (no). The joint pair stood one at each gap,
  (60.5, 70.5) and (68.5, 70.5), worth 1.75 against greedy's 2.63 by
  home. Scoring together maximized harder a worth that pays for spread
  cover. (The fit run on these tables does not model a joint planner, so
  it is set aside.) Changed: the runner plans greedily again
  (`plan_joint` is kept, marked unused); one change against f7e7fc6:
  cover saturates, `SiteWeights::cover_scale` 0.8, counted as
  c (1 − e^(−cover / c)). Same rule as restated.
- **2 Dec 2026, D4a closed: not confirmed, and stopped by plan.** Saturating
  cover (f2874f9; r0358 to r0360): P1 0.044 (top 3 within 2 se: yes),
  P2 0.247 and **0.269**, P3 0.045 (no, no, no). P2's picks are
  unchanged; the cover scale moved only P3's pick. The fit again holds
  only where it was fitted. The runner had written the first of a pair's
  terms with the second standing, a context greedy never chose in (the
  Mac session found it). Mended: each with only the earlier standing.
  **Where D4a ends.** The planner places a single pillbox within about 5%
  of the best site the oracle finds (P1 0.044, P3 0.045), and fails on a
  pair (P2 0.25 and 0.27): a pair does best clustered deep by home, and
  no worth tried here sees it. Six terms and two ideas were tried
  against four cases. More hand-made terms would fit these three maps,
  not the game. The strong instrument is the oracle: it finds the best
  site by playing it, on the fleet, in under a minute a single-pillbox
  file. **Next, for Paul to choose:** D4b on single placements (the
  planner as it is), with pairs left to the oracle's labels for the net
  (D8); or the oracle's tables as the net's teacher now; or D1, the
  economy, with D4 as it stands.
- **2 Dec 2026, D4b begun: the rule before the run.** Paul: "Do 1, D4b
  for single placements". The rules brain's single placements are the
  capped castle's road pillboxes. `castle_road` 2 by default; the two
  inside are decreed (`castle_inside` 2 2) and untouched. Until now they
  stood beside the road every four tiles out, 8 and 12 tiles from home,
  forward and alone, the site the oracle measured worst. `place_scored`
  (choice: beside_road | planner, default planner, range 0 to 1) has
  `Plan::score_road_sites` put each where siting.rs's greedy planner puts
  a single pillbox, given the castle's pillboxes and those before it,
  against the plan's threat, outside the wall and off the plan's tiles.
  No rule changes (no `GAME_VERSION` bump). *D4b is confirmed if:*
  - on one machine's census, today's defaults (planner) are not worse
    than `place_scored = 0` (beside the road) by more than two standard
    errors;
  - every family holds its floor (with LR 158's give);
  - the brain's tests pass.

<!-- form:g31 -->

!html(treadcore-deployables/form/g31.html)

<!-- /form:g31 -->

<!-- form:g32 -->

!html(treadcore-deployables/form/g32.html)

<!-- /form:g32 -->

<!-- form:g33 -->

!html(treadcore-deployables/form/g33.html)

<!-- /form:g33 -->

<!-- form:g34 -->

!html(treadcore-deployables/form/g34.html)

<!-- /form:g34 -->

<!-- form:b7 -->

!html(treadcore-deployables/form/b7.html)

<!-- /form:b7 -->

  A census result better than two standard errors is a gain; within
  them, the feature ships on, as features do since 20 October. Gauntlets
  G34 to G36 wait: a castle's road pillboxes come minutes into a match,
  too late for a gauntlet's minute.
- **2 Dec 2026, D4b, the census (r0361-00, jaguaribe, 5ce3d54; 55 seeds
  × 3 games, 900 s, every map; `place_scored = 0` against today's
  defaults, `adopt=no`).** Margin −0.01 ± 0.02 (the trial less the
  defaults), within the noise, leaning to the planner. The first
  condition holds. **Barely exercised.** In 53 of 55 seeds the three games
  are bit-identical whichever team carries the old siting; it changed
  play in two seeds (big-lizard 99dda5b4e, europe 16a0a95763). Castles
  are held in 56 of 165 games (constanine, flame-war-modified,
  fortressisles2 and x, proving). The road pillboxes are the last thing
  a castle does: added once it stands and nothing has come at it, filled
  by fetching outlying pillboxes, and seldom reached in 900 s. So the
  census reads "does no harm, seldom runs", not "no effect". The
  families (defaults@5ce3d54) are next.
- **2 Dec 2026, D4b closed: confirmed, ships on, seldom exercised.** The
  families on defaults@5ce3d54 (f0488, macmini): all nine hold, every
  count the same as defaults@f2874f9; none has a castle in it. All three
  conditions hold: the census, the families and the brain's 185 tests.
  The census was never adopted (`adopt=no`). What D4b has not shown is
  that the planner's road sites *help*: the census seldom reaches them.
  The sharper read, for Paul: a census on the castle maps alone
  (constanine, flame-war-modified, fortressisles2 and x, proving), 1800 s.
- **2 Dec 2026, the castle census: the rule before the run.** Paul: "Do
  both: census on the fleet, and start D1". One machine; 70561c4;
  `place_scored = 0` against today's defaults, `adopt=no`;
  MAP = constanine, flame-war-modified, fortressisles2, fortressislesx,
  proving (`maps/prior-art/*.map`, `maps/proving.map`); 1800 s; 55 seeds
  × 3 games (11 a map). The planner's road sites **help** if the margin
  (the trial less the defaults) is below minus two standard errors;
  **hurt** if above plus two; otherwise no measurable effect, and
  `place_scored` stays on as a feature that does no harm. Also read: in
  how many seeds the games differ at all (D4b's census: 2 of 55).
- **2 Dec 2026, the castle census (r0363, boburner, 1800 s; the line was
  57829c9, carrying auto's promotion r0362, so both sides carried
  70561c4's values for its four weights, `dodge_clear`, `focus_cap`,
  `site_poor` and `w_pos_expand`: the games are 70561c4's).** Margin
  +0.00 ± 0.00 over 55 seeds: **no measurable effect**, by the rule.
  Exercised in 1 of 55 seeds (constanine 15df386495, where the old siting
  on team 0 won 89 s later; constanine +0.02 ± 0.02, the other maps
  0.00). The trial team held a castle in 134 of 165 games, so castles are
  built and held, but where their road pillboxes stand almost never
  changes a game within 1800 s. `place_scored` stays on as a feature that
  does no harm. Correction to r0361: three seeds differ there, not two
  (island 8d9a568c0 differs in one stat, no score).
- **2 Dec 2026, D1 built: metal, the forge, the pillbox's mods (game
  10).** Paul: "Do both: census on the fleet, and start D1". As 4.2 and
  4.3, with these changes to the plan, each for its cause:
  - **Metal is the seat's, like supply** (`Player::metal`; a side spends
    from its seats, the spender's first: `metal_of_side`, `spend_metal`),
    not `World::metal[side]`: it is how supply already works.
  - **The forge pays its metal straight into its owner's store**, with no
    worker to carry it. Carriers are D5's.
  - **Install is at once, by the buying tank's squad, within
    `MOD_REACH`** (as a depot's stores are bought beside the depot). A
    quad's remote delivery is D5's; `PillboyTask::Install` is not built.
  - **Upkeep works the gun's mods only** (caliber, autoloader, flak). They
    work while the pillbox holds a shell, and each shot that uses them
    burns one a level. Plating and magazine are passive. A pillbox's shot
    was free before game 10 and a bare one's still is, so no game a bot
    plays changes. A hit empties a pillbox (game 5), so a modded gun under
    fire falls back to its bare numbers until its depot's worker brings
    more. Watch this in D9: it may make caliber weak under fire.
  - **Radar waits for D3**, where the base's alarm gives it something to do.
  - **Lifting dismantles; towing keeps; capture keeps.** A lifted pillbox
    is set down bare; a towed one is the same entity; a captured one keeps
    its mods for its new owner (a forward upgrade is a risk).
  - **The person's key: F7** (`buy-mod`) buys the next mod for the side's
    pillbox beside the tank: caliber, plating, autoloader, magazine, flak,
    the first not at its top that the side can pay for. The works tab and
    the click on a pillbox wait for the HUD pass.
  - **No scenario switch.** Neither a forge nor a mod comes into a game
    unless someone builds or buys one, and no bot does until D3, so the
    old files play as they did without one.
  The rule before the run: the sim's tests for the forge and each mod
  pass; the workspace's tests pass; and since game 10 changes nothing a
  bot does, the families on the D1 commit hold. The census's bar
  ("within 2 SE") is met by construction while no bot buys; the census
  that measures mods is D3's.

<!-- form:g35 -->

!html(treadcore-deployables/form/g35.html)

<!-- /form:g35 -->

<!-- form:g36 -->

!html(treadcore-deployables/form/g36.html)

<!-- /form:g36 -->

<!-- form:g37 -->

!html(treadcore-deployables/form/g37.html)

<!-- /form:g37 -->

<!-- form:g38 -->

!html(treadcore-deployables/form/g38.html)

<!-- /form:g38 -->

<!-- form:g39 -->

!html(treadcore-deployables/form/g39.html)

<!-- /form:g39 -->

<!-- form:b8 -->

!html(treadcore-deployables/form/b8.html)

<!-- /form:b8 -->

- **2 Dec 2026, D1's families: the rule restated before the run.** The
  queue cannot run families on a weight overlay. The planner replayed
  its line (auto's r0362) onto aa0dc28 as 4ab3f8b, so defaults@4ab3f8b
  against defaults@57829c9 (f0491) has the same weights on both sides
  and differs only by D1's code. The rule: all nine hold, with counts
  identical to f0491's (duel 251/400, naval islet 400/400, guarded base
  281/400, held ground 400/400, rolling one shell 997/1000, rolling two
  993/1000, standing one 1000/1000, standing two 997/1000, ready gun
  795/1000). It serves the same purpose as the overlay.
- **2 Dec 2026, D1 closed: confirmed.** Families f0496
  (defaults@4ab3f8b, saskatchewan-2): all nine hold, every field
  identical to f0491 (held, runs, percent, se, floor, verdict). D1's code
  changes nothing any family plays. All three conditions hold: the sim's
  tests per mod, the workspace's tests, the families. Next: D2.
- **3 Dec 2026, D2 built: a pillbox's kills (game 11).** Paul: "More.
  Continue. Next". As 4.4, with these changes, each for its cause:
  - **`Event::PillboxKill { pillbox, owner, tank, bounty }`**, pushed
    after the `TankDestroyed` its shot caused. A new event, not a field on
    `TankDestroyed`, which 25 matches across the crates spell out.
  - **The kill already paid its owner** (`SCORE_KILL`, `SUPPLY_KILL`:
    a pillbox's shot carries its owner as `by`). **The bounty
    (`BOX_KILL_SUPPLY` 8) is paid only for a modded pillbox's kill.** That
    is Paul's "rewards for kills made by upgraded deployables", and the
    pay-back for the metal.
  - **Veterancy is damage, not accuracy:** a pillbox's shot always hits,
    so +5% accuracy would do nothing. Each kill is +5% damage
    (`VETERAN_DAMAGE`), up to 3 (`VETERAN_MAX`), on every pillbox,
    neutral ones too. A veteran of three does 17.25, so it finishes a
    tank in 6 shots, not 7. Captured and towed pillboxes keep it; a lifted
    one loses it.
  - **The ledger's `turret_kills` reads the event.** Before, it guessed: a
    pillbox's shot and its owner's kill in one tick. The count orrery's
    fitness weighs (`turret_kill`) is now exact.
  - The plan's "ledger columns" and `w_fit_box_kill` are this column. The
    metal term (`w_fit_spent`) waits for D3, when bots spend.
  **Rule before the run:** veterancy changes bot games, because pillboxes
  that kill grow stronger. A census compares weights on one game and
  cannot compare games 10 and 11. The guard is the families on the D2
  commit, which must all hold above their floors. Their counts may move
  from f0496's; the families with guns (a raid on a guarded base, a tank
  under a ready gun) are where they would. The sim test
  `a_pillbox_kill_pays_its_side` and the workspace's tests must pass.
- **3 Dec 2026, D2 closed: confirmed.** Families f0498 (defaults@9a94ee2,
  saskatchewan-2): all nine hold, every count identical to f0496. As the
  Mac session noted, identical counts cannot tell "no effect" from
  "never exercised"; a family seldom lasts to a pillbox's second kill.

<!-- form:g40 -->

!html(treadcore-deployables/form/g40.html)

<!-- /form:g40 -->

<!-- form:g41 -->

!html(treadcore-deployables/form/g41.html)

<!-- /form:g41 -->

<!-- form:g42 -->

!html(treadcore-deployables/form/g42.html)

<!-- /form:g42 -->

<!-- form:g43 -->

!html(treadcore-deployables/form/g43.html)

<!-- /form:g43 -->

<!-- form:b9 -->

!html(treadcore-deployables/form/b9.html)

<!-- /form:b9 -->

- **3 Dec 2026, D3a built: the base's alarm (game 12).** Paul: "More.
  Continue. Next". D3 is split as D4 was. D3a is the alarm and its
  answer; D3b is the rules brain buying mods. As 4.5, with these
  changes, each for its cause:
  - **A rule bump, though the plan said D3 has none.** A world-made alarm
    is a rule.
  - **`Event::BaseAlarm { owner, at, level }`, not a world-made
    `Pinged`.** A ping names a player, and a bot skips its own pings, so a
    seat whose pillbox called would never hear its own base. The alarm is
    heard by every seat of the side, the owner too, and by no one else.
  - **Pillboxes only for now.** Depots take no damage. Settlements are
    D7's.
  - **One a side every 5 s** (`ALARM_EVERY`). The level is the hostile
    tanks within `ALARM_COUNT_R` (12) of the pillbox, 1 to 3.
  - **`answer_base` (0 to 1, start 0.6) is a reach, not a coin.** The
    alarm is answered as a Defend call within `answer_base ×
    ping_defend_reach` (about 54 tiles at the pinned 90). At 0 it is
    never answered. Bots that answer calls (`answers_pings`, by role)
    answer it through the same rally, with its assignment and crew rules.
  - The person sees "X's pillbox at (x,y) calls for help: n attacking" on
    the newswire. The red ring and the G key are the HUD pass.
  **Rule before the run.**
  1. G37 (`g37-the-base-calls.toml`): the rules hit the attacker within
     30 s on at least 80% of seeds, and fall short of that with
     `answer_base = 0`.
  2. A census on the D3a commit: `answer_base = 0` against the defaults,
     55 seeds × 3, 900 s, every map. The alarm **helps** if the margin
     (trial less defaults) is below −2 se, and **hurts** if it is above
     +2 se. Either way the weight stays in its range for the search;
     only a hurt turns the default down.
  3. The families on the D3a commit hold above their floors.
  4. The workspace's tests pass.
- **3 Dec 2026, G37 read (the rules, 200 seeds, from seed 1).** The first
  form (the tank 35 tiles off; passed if it hit the attacker in 30 s)
  leaked. The two tanks saw each other at 26 tiles, after the offsets
  turned, and lobbed at that range. And the attacker took the pillbox in
  about 20 s, which gave seat 0 a hostile pillbox to hunt. It read 93.0%
  ± 1.8% answered against 78.5% ± 2.9% with `answer_base = 0`. Restated:
  the tank is 50 tiles off, the game is 25 s, and it passes if seat 0
  ends within 14 tiles of the pillbox. That read **91.5% ± 2.0%** answered
  against **2.5% ± 1.1%** unanswered. Condition 1 holds; floor 0.88.

<!-- form:g44 -->

!html(treadcore-deployables/form/g44.html)

<!-- /form:g44 -->

<!-- form:g45 -->

!html(treadcore-deployables/form/g45.html)

<!-- /form:g45 -->

<!-- form:data -->

## Test Data and Simulations

What was measured is what section 13 records, each read against the rule its phase wrote first. The oracle played every candidate site of the placement files P1 to P3 on 20 seeds a site, first here and then on orrery's fleet, and wrote each site's worth with its standard error beside the planner's terms; regret is read against its best site. The census played 55 seeds × 3 games, 900 s on every map (1800 s on the five castle maps), the trial weight on each team in turn, and reports the margin of the trial less the defaults with its standard error. The families played their nine scenarios on each commit and were compared with the run before, count for count. G37 played the rules on 200 seeds from seed 1, with answer_base at its default and at 0.

| Read | What was played | Result | Verdict |
|---|---|---|---|
| D4a, saturating cover (f2874f9) | the oracle on P1 to P3, 20 seeds a site | regret: P1 0.044, P2 0.247 and 0.269, P3 0.045 | not confirmed; stopped by plan |
| D4b census (r0361-00) | `place_scored = 0` against the defaults, every map, 900 s | −0.01 ± 0.02; scores changed in 2 of 55 seeds, a third in one stat | holds; seldom exercised |
| D4b families (f0488) | the nine families on 5ce3d54 | all nine hold, every count as on f2874f9 | confirmed |
| Castle census (r0363) | the five castle maps, 1800 s | +0.00 ± 0.00; exercised in 1 of 55 seeds | no measurable effect; stays on |
| D1 families (f0496) | the nine on 4ab3f8b, against f0491 | every field identical | confirmed |
| D2 families (f0498) | the nine on 9a94ee2, against f0496 | every count identical | confirmed |
| G37, restated | the rules, 200 seeds, 25 s, within 14 tiles | 91.5% ± 2.0% answered; 2.5% ± 1.1% with `answer_base = 0` | condition 1 holds; floor 0.88 |

!html(treadcore-deployables/form/data.html)

Figs. T1 and T2 are not simulations: they are replays of the measured numbers in the table above and in section 13 (G37's first form, 93.0% ± 1.8% against 78.5% ± 2.9%, is from section 13's last entry). Fig. T3 is a simulation: D2's veterancy run forward by its own rule, damage a shot = 15 × (1 + 0.05k) after k kills, up to three, with the shots that finish a tank of 100 armor counted as 100 ÷ that damage, rounded up. Its two ends are the report's own, 15 a shot and seven shots for a bare pillbox, 17.25 and six shots for a veteran of three; the two values between are the rule's.

<!-- /form:data -->

