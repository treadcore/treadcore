# The brain, part 10 of 12: sections 129 to 137, 2 to 3 November

Part 10 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 129 to 137, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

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


## 129. Game 7: oil, the workers, supply and the quartermaster, 2 November

Paul: "continue. stage 3 (workers in transit, the city's shapes, the quartermaster, oil) and stage 4 (trade); map authors' own deposits; a stocks page in the window." Stage 3, the logistics of a base, the same evening.

**Oil.** `Well { pos, stock }` as a deposit (`well x y [stock]`, `Map::seed_wells` for the starts the deposits skipped, `WELL_STOCK` 120). The squad pumps as it mines (`OIL_TICKS`, `OIL_HARVEST`, `PILLBOY_OIL_MAX`, `Event::Pumped`); a tank within `REFINERY_RANGE` of a working refinery of its side unloads (`OilUnloaded`). A refinery with oil does what it did, the side's burn halved and a fuel stop; one without does neither, and the stop costs an oil a visit. On a map with wells (`World::oil_game`) a depot's fuel comes from a refinery of the side within `REFINERY_REACH` 30 with oil, one oil a stop, else `DEPOT_FUEL_DRY` ten a stop. Fuel is thus not yet zero-sum (a depot still trickles), which is a decision for Paul: the plan's table has oil for fuel and drone batteries, and the trickle is the mercy that keeps a tank from being stuck, as the dry-depot rule was for shells.

**The workers.** `Carry { owner, kind: Shells | Supply, amount, pos, route, from, to }` on the world and in the observation (allies', and any the eyes see). A smelter now makes its shells into its own store (`Structure.shells`) and every `WORKER_EVERY` ten seconds a worker leaves it with up to `WORKER_LOAD` five for the nearest depot of the side with room; game 5's instant pillbox supply is a worker too, counting what is already on the way. Workers walk `map.route` at `WORKER_SPEED` 1.5 over the terrain's cost, so a road is faster; `step_carries` delivers (capped at the depot's or pillbox's room), a hostile tank within `WORKER_TAKE` two takes one (the shells to the tank, `WorkerTaken`), a splash within `SPLASH_RADIUS` loses one (`WorkerLost`). A base with no road to its smelter is a base whose shells come slowly, and a convoy is a thing a raider can take, which stage 4 trades on.

**Supply.** PROPOSAL-UPGRADES 1.1 as it had it: `Player.supply`, a live pillbox one every `HOLD_EVERY_TICKS`, a depot two, a powered structure one every second hold, a kill ten, a capture five. `Observation.supply` is the side's (`supply_of_side`): a team spends as one, buyer's own first (`spend_supply`), the proposal's "a fleet can fund its leader" without the hand-over, because the guard who buys earns the least. One upgrade, `Command::Buy { upgrade: DepotStores, at }` for `STORES_COST` 60 beside a depot of the side: it holds `STORES_STOCK_MAX` thirty and makes twice a second (`Depot::cap`, `DepotStock::make_from(_, cap)`). Refusals named in the chair. The window's top strip carries the side's supply, shells, ore, oil and workers; `F6` buys.

**The quartermaster.** `city.rs`: the next item a base wants, read from what stands, as far as `city_plan` allows (none | camp | town | works | city; works as built). A camp is the castle plan's and the cycle's. The town: a harvester beside the nearest wood within `CITY_R` 20. The works: the stores when the side has 60; the road to the smelter, a tile a visit (`Cycle::road_to`); the industrial zone taken, a structure of nobody's or a wreck within `CITY_HAS` 40, the power plant first because nothing else of the zone works without it; a refinery built on a pad a plant of ours covers where there is oil and none to take. The city: a data centre and a workshop. The guard is the quartermaster: `defend_base` runs `Commander::city` when nothing threatens, before it rotates; the tank drives within the squad's reach, sends the squad, holds, and asks again when the squad is back (`city_run`, `city_ordered`, the ore run's patience). The oil run is the ore run with `OreRun.oil`: when the side's refinery holds less than `oil_low` 4 and a well is within `ore_reach`, after the shells. Weights `oil_low`, `city_plan`, `w_up_stores` inside RANGES.

**Read.** `the_bots_build_a_smelter_mine_and_smelt` under game 7: 2 smelters, 28 ore mined, 24 smelted, 7 workers left and 6 arrived, 7 of the city's works built or taken, the longest wait at a dry depot 3 s; no oil yet pumped in ten minutes, because the refineries of the zone were taken late and a captured refinery wants the zone's plant first, which this commit teaches the city. A two-seed census of 300 s: supply 258 to 583 a team, ore 8 and 4 smelted for one team, oil 0. Simulator 66 tests (two new: the oil chain and the depot's fuel; the workers taken and lost, supply earned and the stores bought and refused three ways), brain 154 (the city's order). `maps/industry`, `island` and `naval` carry their own deposits and wells, written by the seeding rule (`seed_maps.py`, the scratchpad), so a map's author can move them.

**Not built.** Trade (stage 4). Fuel zero-sum. The city's concrete walls, gatehouse and dock (the proposal's other upgrades). A stocks page of its own: the top strip is the page for now.

## 130. Game 8: trade, the raider, the logistics gauntlets and the economy's senses, 2 November

Paul: "write lab report of the new economy. create a series of gauntlets to train the AI (both). to reward trains moving from oil refinery to factory, to port, to city. continue implementation." Stage 4 and the gauntlets, the last of the evening. The lab report proper is orrery's `docs/economy-lab-report.md`, on the site as [The Zero-Sum Economy](https://treadcore.org/reports/2026-11-02-the-economy.html); this section is the record.

**Trade.** `step_trade`: from `TRADE_FIRST` twenty seconds and every `TRADE_EVERY` minute, each owned depot sends one convoy (`Carry` of `CarryKind::Supply`) to its nearest partner of the side, by `map.route` on land or, when there is no land route and both are ports (`World::is_port`, water within `PORT_WATER` two tiles), straight over the water at `CONVOY_SEA_SPEED`. Its load is the route's length times `TRADE_RATE_OWN` a quarter (a seat's own two depots) or `TRADE_RATE_TEAM` a half (two seats of a side); `trade_arrives` pays both ends. One convoy a depot a round, not a pair: the first cut paid a side by the square of its depots (16,951 supply in five minutes on the island). A convoy is a worker: lost to a splash, taken by a hostile tank within `WORKER_TAKE`, the supply to the taker. The embargo of the plan is not built: allies cannot hurt each other in this game, so nothing can be embargoed until a betrayal is a thing.

**The raider and the cover.** The scripted brain on Auto or the hunt, not resupplying: a convoy of ours within `COVER_REACH` 40 with a hostile tank within `RAID_REACH` 16 of it or six tiles of its road is covered, the tank driven to seven tenths of direct range of the hostile and the doctrine's gun left free; else, quiet, a convoy of another side within 16 is driven onto, meeting it ahead on its road (`Act::Raid`). Found on the way: the cover must run with the squad out (the tank that fortifies has its squad out for most of a match), and a sitter it cannot see it cannot cover.

**The gauntlets.** Five files in `scenarios/gauntlet/`, for both brains as the others are: G13 ore to the smelter (a deposit of forty eight tiles east, a smelter of the side and its empty depot eight tiles west; passed: a shell smelted within the minute); G14 oil to the refinery (a well, a refinery with its plant, dry; passed: oil unloaded); G15 the convoy comes through (two depots of the side twenty-four tiles apart on a road, a tank of another side sitting by it with a fifth of its armour, a third tank of that side far off so the match does not end; passed: a convoy arrived in two and a half minutes); G16 the raider takes the convoy (two depots of another side on a road, the tank six tiles from it; passed: a worker taken); G17 the chain to the city (a deposit, the smelter as the factory, the side's depot on the shore as the port, the side's depot inland up the road as the city; passed: shells delivered to a depot and a convoy arrived, in two minutes). A scenario file now places `[[deposit]]`, `[[well]]` and `[[structure]]` (kind, owner, `powered = true` for a plant beside), `road` is a terrain kind, and the counts `ore`, `smelted`, `oil`, `oil_in`, `delivered`, `convoys`, `taken` and `lost` are expectations (`{ seat, at_least | max }`) and reward terms (`learn::REWARDS`, 20), so a training course can pay each leg of the chain.

**The senses.** Seventeen more (`senses::ECON`, `AT_ECON`, 160 in all): the nearest deposit with ore and the nearest well (sine, cosine, nearness over 64 tiles, stock as a share of 120), the side's nearest working smelter and refinery (sine, cosine, nearness), the ore and the oil aboard as shares of eight, the side's supply as a share of 200. An old net of 143 is widened with zeros as before (`SENSES_BEFORE_SHELL` is now the fixed 133, not "SENSES less the last two blocks", which the third block broke); a transform made for fewer inputs is widened with zero columns where the new senses are (`Patch::from_bytes`), so slot 1 plays as it did.

**Read, ten seeds a cell.**

| gauntlet | scripted | untrained | phase1 | phase3 | map4 | map5 | map7 | map7a |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| G13 ore to the smelter | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| G14 oil to the refinery | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| G15 the convoy comes through | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| G16 the raider takes the convoy | 10 | 7 | 10 | 9 | 10 | 8 | 9 | 10 |
| G17 the chain to the city | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

The scripted brain passes all five; the nets pass none that needs the squad (no net has a trained squad head, and none has seen the new senses), and pass G15 and G16 because any gun kills a sitter with a fifth of its armour and any tank that wanders near a road meets a convoy. G15 as written is therefore a check that the chain runs when the road is clear, not a decision read; it wants a raider with a brain that cannot capture a depot, which the scenario form does not yet say (`[[depot]] held = true` is the next line to add). The rest of the gauntlet under game 8 (ten seeds): G1 10, G2 10, G3 9, G4 10, G5 10, G6 10, G7 9, G8 3, G9 10, G10 10, G11 8, G12 10, as before within a seed. `the_bots_build_a_smelter_mine_and_smelt` under game 8: 3 smelters, 36 ore, 32 smelted, 63 workers left and 62 arrived, 2 stores bought, 7 city works, supply 10 to 376 a seat at ten minutes, the longest wait at a dry depot 5 s. Simulator 66 tests, brain 154; `build/train/gauntlet.tsv` holds the table for the console's Results → Gauntlet page.

**What the fleet will read.** Every census from here is game 8. The trade guard's floors (built, road, kd) stand; `ore`, `smelted`, `oil`, `supply` are on the composition line and read by orrery, not yet floors. The first thing to watch is supply's scale (hundreds a seat in ten minutes with one thing to buy) and whether the quartermaster's city costs the guard its guard.


## 131. The nets on the logistics gauntlets: the squad head wired, and what the search found, 2 November

Paul: "train the nets on the gauntlets." The first thing the attempt found was in the code, not the training: `NetBrain` scored the squad head and never acted on it (`Head::Squad => false`, "held until its phase"), so no net could order a mine, and the zeros of section 130 on G13, G14 and G17 were the mask's, not the nets'.

**The squad head.** `NetBrain::squad(obs, me, map, c)` gives the head's seven choices their orders, each offered only when there is one to give within `SQUAD_REACH` eight tiles (the squad walks at `PILLBOY_SPEED`, so the tank need not stand on the work, but a long walk is a long time without a squad, so the drive head has to bring the tank near): 1 capture the nearest pillbox or structure that is neutral or dead and not ours; 2 build a smelter where `Cycle::smelter_site` would put it, beside the nearest deposit that has no working smelter of the side within `SMELTER_REACH`, with the material; 3 mend the nearest damaged pillbox or structure of the side, with the material; 4 fell the nearest forest tile; 5 mine the nearest deposit, or pump the nearest well, that the squad has room for (the load unloads itself when the tank drives within range of the side's smelter or refinery, as the scripted brain's run relies on); 6 home while the squad is out. None without a squad; 1 to 5 none while it is out, since the world refuses a second order but Return. The recorder (`record`) now labels the squad head from the Deploy the scripted brain gave (a Harvest on a deposit or a well is 5, on wood 4), without a mask, so `tools/bc` still leaves the head. Test: `the_squad_head_orders_what_is_in_reach`.

**The courses.** G13, G14 and G17 pay the drive as a potential beside the counts: `closer = { at = "centre", offset = [-8, 0], worth = 1 }`, the share of the way from where the tank began to the works that takes the load, start to end, so the search feels the way west before the first unload pays. The pass conditions did not change; the scripted brain's 10 of 10 stands.

**The training.** `GROUND=` the five files, `train` as built (48 pairs, 12 episodes a generation, sigma 0.05, Adam 0.02, decay 0.0005, 8 threads; 4.3 s a generation on this Mac), 20 held-out seeds a course.

- From `bc2` (the clone): flat from generation 6, every perturbation 3.000 exactly, the net's own 3.000, passed 0.17. The clone stands still in an empty field with nothing in sight; its squad mines eight ore where it stands (a quarter each, the 2.0 of the 3.0) and the tank never drives, so the potential is zero everywhere near its weights and the search has no gradient. Stopped at 17.
- From `map7` (the evolution milestone that drives to things), 300 generations, 22 minutes: the population's mean 1.46 to 2.64, best 1.95 to 2.88. Held out: G15 20 of 20 (reward 6.25); **G16 20 of 20** (2.35: it raids the convoys, where the untrained net read 7 of 10 and `map7` 9); G13 0 of 20, reward 0.78; G14 0 of 20, 0.83; G17 0 of 20, 4.73 (the world's four convoys and the drive). The net learned the drive west, the potential, and not the mine: the mine is one choice of one head at the one moment the deposit is within reach, before the drive carries the tank off, and a step of 0.05 on seventeen thousand weights seldom flips a head whose rows were never trained.
- From the 300th net, 300 more at sigma 0.1: mean 2.43 to 2.75; G16's reward 3.10 (more taken), G13 0.82, G14 0.91, G17 4.88; the same zeros. A wider step did not find the mine either.

**The cause, measured.** A probe (`squad_head_margin`, ignored, `NETS=` a list) senses G13's start, a deposit eight tiles ahead, and prints what each net's squad head scores. The clone `bc2`: hold 0.44, mine 4.58; it mines. `map7`: hold -8.9, mine -237.6; the 300th net from it: hold -80, mine -277; the 600th: hold 12, mine -290. A head that was never trained but rode along through a thousand generations of the search has rows at the search's scale, and a margin of two hundred is not crossed by a step of a twentieth on any weight: the search was moving the rows, in the wrong direction as often as the right, and the drive it could feel.

**The reset.** `Net::zero_head(head)`: one head's output rows and biases at zero, the rest untouched; its choices tie, `choose` takes hold, and a step of 0.05 is a choice. `RESET=squad` in `train` applies it to the start net. Test: `a_zeroed_head_ties_and_leaves_the_rest`. From `map7` with the squad head at zero, 300 generations, 20 minutes: passed 0.25 at generation 0, 0.92 at 4, 1.00 at 20; the mean 2.34 to a high of 10.02 at 200, 7.68 at the end (the mean moves with the dozen seeds drawn a generation). **Held out, every course PASS:** G13 19 of 20 (reward 8.93), G14 20 of 20 (10.02), G15 20 of 20 (6.05), G16 17 of 20 (1.50), G17 20 of 20 (17.41). The one G13 miss and the three G16 misses are the seeds' geometry (the heading is "any"); G16 gave back some of what the second net had (3.10 to 1.50) for the mine, which pays more. The net is `nets/logistics.bin`, 160 inputs, 64, 64, the heads; the gauntlet reads it by name.

**Read, ten seeds a cell, the whole gauntlet, with the clone and the new net.**

| gauntlet | scripted | untrained | phase1 | phase3 | map4 | map7a | map5 | map7 | bc2 | logistics |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| G1 fire at an enemy in reach | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 2 | 10 |
| G2 an enemy behind | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| G3 a shell on a standing tank | 9 | 9 | 9 | 10 | 10 | 9 | 10 | 8 | 0 | 10 |
| G4 a strike drone coming | 10 | 0 | 9 | 9 | 10 | 10 | 10 | 8 | 10 | 7 |
| G5 low armour, home in sight | 10 | 0 | 0 | 1 | 3 | 4 | 2 | 1 | 0 | 1 |
| G6 a depot to take | 10 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 |
| G7 a pillbox from outside its ring | 9 | 4 | 4 | 4 | 5 | 4 | 4 | 3 | 0 | 3 |
| G8 out of a pillbox's ring | 3 | 2 | 8 | 9 | 10 | 10 | 10 | 6 | 2 | 4 |
| G9 a depot across the water | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| G10 keep station on a moving leader | 10 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| G11 cover the leader against what appears ahead | 8 | 0 | 5 | 5 | 0 | 1 | 1 | 0 | 0 | 0 |
| G12 come back after a shell | 10 | 0 | 6 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| G13 ore to the smelter | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **10** |
| G14 oil to the refinery | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **10** |
| G15 the convoy comes through | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| G16 the raider takes the convoy | 10 | 6 | 10 | 9 | 10 | 9 | 10 | 9 | 0 | 8 |
| G17 the chain to the city | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **10** |

The logistics net passes the three squad gauntlets ten of ten, where every net before it had none, and keeps its parent's G1 to G3; it gave back some of `map7`'s G4 (8 to 7), G8 (6 to 4) and G16 (9 to 8) to the five courses it was trained on, as a net trained on one course does (LR 102). The clone `bc2` beside it, read on the gauntlet for the first time: G1 2 of 10, G3 0, G16 0, a brain that imitates sixteen-seat matches and does not shoot a lone tank in an empty field, which is why the search from it was flat. The console's Results → Gauntlet page reads `build/train/gauntlet.tsv`.

**What is next.** A mask byte for the squad head in the recording (a `TCBC3`) so `tools/bc` can clone it; a course of the fleet's maps with the squad on, since a net that mines in a field of two may not among sixteen; the census to read what a trained squad head does to a side's ore and smelted lines; `RESET=signal` the same way when the calls are trained.

## 132. The squad head cloned, a course on the fleet's maps, and the Quartermaster's census, 3 November

Paul: "a mask byte for the squad head so tools/bc can clone it; a course on the fleet's maps with the squad on, since a net that mines in a field of two may not among sixteen; the census to read what the trained head does to a side's ore and smelted lines." The three next lines of section 131, the same night.

**The mask byte.** A recording is `TCBC3`: the header as before, and each sample's masks are four bytes, the fourth the squad head's choices 1 to 6 as bits 0 to 5, from `NetBrain::squad` at the moment the window opened, as the gun's, the mortar's and the drone's come from their own target functions. `tools/bc` reads `TCBC2` and `TCBC3` alike, a file at a time (a `TCBC2` sample's fourth byte is zero, so its squad head is never allowed and never trained), takes the senses from the header rather than assuming 143 (the proof of section 127 was of the old width; today's recordings are 160 wide), and trains the squad head where its mask allows, as the others. `agree` in the harness reads both and prints six heads. Proved as section 127 was: eight matches of 180 s recorded in 6 s (108,207 samples), trained on the Mac's CPU in 7 s, and Rust's `Net::forward` agrees with the trainer's held-out figures to the decimal on every head, the squad's included (drive 73.9, gun 78.1, lead 99.9, mortar 91.5, drone 95.0, squad 95.1).

**What the clone's squad head learned: the floor.** Forty matches of 600 s (1,708,039 samples, recorded in 106 s, trained in 311 s on the CPU), held out the last four seeds: drive 78.0% (always-9 55.8), gun 67.5 (41.5), mortar 92.5 (92.3), drone 92.2 (87.9), **squad 95.8 against an always-hold floor of 96.6**. The recording says why. Of 1.7 million samples the squad head's labels are hold 1,630,160, capture 1,861, build 13,053, mend 17,698, fell 7,106, **mine 169**, home 37,992; where it had a choice (1,497,295 samples) the offers were capture 182,461, build 13,013, mend 132,517, fell 415,734, mine 35,942, home 1,014,933. The scripted brain in a dealt match of sixteen mines a hundred and sixty-nine times in forty matches: its guard runs ore only when the depot is short, and a dealt match's depots are seldom short of shells. A cross-entropy over that learns hold, and no clone of these matches will mine; the squad head that mines is the one the courses trained (section 131). The clone with the squad head is `nets/bc3.bin` (`styles.tsv`); Scholar stays `bc2` until Paul says otherwise.

**Read, ten seeds a cell, the clones beside the logistics net.**

| gauntlet | scripted | map7 | bc2 | bc3 | logistics |
| --- | --- | --- | --- | --- | --- |
| G1 fire at an enemy in reach | 10 | 10 | 2 | 8 | 10 |
| G2 an enemy behind | 10 | 10 | 10 | 8 | 10 |
| G3 a shell on a standing tank | 9 | 8 | 0 | 8 | 10 |
| G4 a strike drone coming | 10 | 8 | 10 | 10 | 7 |
| G5 low armour, home in sight | 10 | 1 | 0 | 0 | 1 |
| G6 a depot to take | 10 | 1 | 0 | 0 | 0 |
| G7 a pillbox from outside its ring | 9 | 3 | 0 | 0 | 3 |
| G8 out of a pillbox's ring | 3 | 6 | 2 | 0 | 4 |
| G9 a depot across the water | 10 | 0 | 0 | 0 | 0 |
| G10 keep station on a moving leader | 10 | 0 | 0 | 0 | 0 |
| G11 cover the leader against what appears ahead | 8 | 0 | 0 | 0 | 0 |
| G12 come back after a shell | 10 | 0 | 0 | 0 | 0 |
| G13 ore to the smelter | 10 | 0 | 0 | 0 | 10 |
| G14 oil to the refinery | 10 | 0 | 0 | 0 | 10 |
| G15 the convoy comes through | 10 | 10 | 10 | 10 | 10 |
| G16 the raider takes the convoy | 10 | 9 | 0 | 0 | 8 |
| G17 the chain to the city | 10 | 0 | 0 | 0 | 10 |

`bc3` is a better clone than `bc2` on a lone fight (G1 8 for 2, G3 8 for 0: forty matches for the four of `bc2`'s day, and the economy's senses) and mines nowhere, as its labels said it would.

Thirty epochs at half the step on the same forty matches: squad 96.0 against the floor's 96.6, drive 77.7, gun 77.2, the rest as before. More passes over the same labels do not make a hundred and sixty-nine mines a policy.

**A course on the fleet's maps.** A scenario file may now say `map = "maps/naval.map"`: the fleet's own map in place of one generated from the seed, with its deposits and wells as `seed_maps.py` wrote them, the seed still dealing the seats. Three courses in `scenarios/training/`, `11-the-fleets-industry`, `-island`, `-naval`: nine seats in three sides, the learner at seat 0 as its base's guard, eight scripted Commanders on Auto round it sharing their team boards, four minutes; paid a quarter an ore, a half a shell smelted, the same for oil, and one for being alive at the end; passed when it mined four. An episode of nine seats and four minutes runs in about three tenths of a second, so a generation of the eight courses together (32 pairs, 16 episodes) took 17 s alone and about a minute beside the recorder. From `nets/logistics.bin`, with the five gauntlets in the same course so they are not forgotten, 28 generations before it was stopped for this record: the five gauntlets held (at generation 20: G13 10 of 10, G14 10, G15 10, G16 7, G17 10), and **the fleet's maps 0 of 10 each**, the same as the start net: on industry and island the reward is 0.00, the learner dead at the end of every seed; on naval 1.00, alive and idle on its island. A trace on industry says how it dies: it drives from its start into the ring of a neutral pillbox (the map's) and is shelled for 15 three times in the first fourteen seconds, then a hostile tank finds it at 24 s. The scripted brain's first act on these maps is to take that pillbox with its squad. The net has the capture choice now and no reason yet to use it; the course pays only the ore. Paul's premise holds in the reading: a net that mines in a field of two does not among sixteen, and the thing between them is not the mine but the first minute of a dealt match, which is what the phase courses and the gauntlets G5 to G9 are about and the nets read 0 to 6 on.

**The census.** Style 16, the Quartermaster, is `nets/logistics.bin` in `styles.rs`, so a census trial of `bot_style = 16` reads it among sixteen seats on the fleet's maps. Asked of the fleet at 03:06 (`fleet-queue.py grove new census trial="bot_style = 16" name=quartermaster seeds=400 adopt=no`, run r0155); it was running on saskatchewan by 03:15. Its lines, `ore`, `smelted`, `oil` and `supply` on the composition line beside `kills` and `built`, are what section 130 asked for; they will stand on the console's Results → Personas page beside the eight personas when the four hundred seeds are in. Nothing is read from it in this section; it is the fleet's to finish.

**What is next.** The first minute: a course on the fleet's maps that pays leaving a pillbox's ring and taking it (`pillbox_taken`, `damage_taken`) before the ore, from the phase nets; a longer run than 28 generations on the Mac, or the fleet's `train` kind on a machine with the hours; weighting the rare labels in `tools/bc` if a clone is ever to mine, or recording matches where the guard is short (`ore_low` high) so the scripted brain mines on the record.

## 133. The first minute, the rare labels, the short guard, and the Quartermaster's census read, 3 November

Paul: "a first-minute course on the fleet's maps (leave the ring, take the pillbox) before the ore; rare labels weighted in the clone trainer, or matches recorded with the guard kept short so the scripted brain mines on the record; the census's lines when r0155 finishes." The three next lines of section 132, the same morning.

**The census read first, since it was in.** Run r0155, `bot_style = 16`, 400 seeds on the twelve maps, finished on saskatchewan by 06:49. The pooled score of the Quartermaster's team is **−30.71 ± 0.68 a seat** against the defaults (naval −13, europe −56), the worst of the net slots as every whole net has been (the Scholar read about −20 under the rules of its day). The lines Paul asked for, pooled over the 1,200 matches' team lines, the trial team against the two default teams in the same matches:

| line | the Quartermaster's team | the default teams |
| --- | --- | --- |
| score | 20.53 ± 0.47 | 51.24 ± 0.56 |
| kills | 4.37 ± 0.13 | 17.39 ± 0.16 |
| deaths | 16.39 ± 0.12 | 13.25 ± 0.16 |
| built | 0.49 ± 0.04 | 23.89 ± 0.52 |
| road | 0.00 | 8.75 ± 0.26 |
| **ore** | **7.78 ± 0.32** | 6.01 ± 0.27 |
| **smelted** | 0.46 ± 0.07 | **5.08 ± 0.26** |
| **oil** | **5.05 ± 0.25** | 0.01 ± 0.01 |
| supply | 1,668 ± 58 | 2,371 ± 47 |
| held | 2.54 ± 0.07 | 4.74 ± 0.06 |
| workers lost | 0.24 | 0.73 |
| workers taken | 2.08 | 2.06 |
| pillboxes taken | 1.92 | 2.62 |

The trained squad head does among sixteen what it learned in the field of two: a team of Quartermasters mines more ore than a team of the rules and pumps oil where the rules pump none (the rules' oil run waits on a refinery of the side in reach, which they seldom have in ten minutes; the net pumps when a well is within eight tiles). It smelts a tenth of what the rules smelt, because a team of nets builds nothing (0.49 a match against 23.9): no smelter stands for its ore, and the squad head's build choice is offered only beside a deposit with the material and no smelter of the side within thirty, which among sixteen it reaches seldom. The ore is mined and carried and not delivered; the ore line is up and the smelted line is down. It takes a pillbox and a worker as often as the rules do, and dies more (16.4 for 13.3) and kills a quarter as much, which is the −31. The Results → Personas page carries the slot.

**The guard kept short: not the lever.** `RECORD_TRIAL="ore_low = 20"` gives every scripted brain of a recorded match dials over the defaults (`fleet::with_settings` round `fleet::brain`; a bad name panics, `roles = 2` changes the record, so the dials reach the brains). Forty matches so recorded are byte for byte the forty of section 132: 1,708,039 samples, 169 mines. `ore_reach = 128` beside it, the same. The guard of a dealt match is short already (a depot on an ore map starts with no shells and `ore_low` is 10); what keeps it from the ore is the smelter, which wants four material and a tank of the side with it beside a deposit within reach of the base, and in ten minutes a side builds about one. No dial of the ore run puts more mines on a record of dealt matches.

**The courses on the record.** `RECORD_COURSE=g13,g14,g17` (files, in turn, a seed each) records the scripted brain on a course's learner seat as a match is recorded: a `Recorder` brain round the Commander the file would deal (`course_brain`: the file's goal, the defaults), opening a window every `DECIDE_EVERY` with `open_window` and closing it with `write_sample`, the two halves of the match recorder lifted out so both use one. Three hundred runs of the three in 3 s: 119,700 samples, **1,023 mines** and 663 builds of a smelter (G17 has none to begin with), mine offered 22,148 times (the squad is out or the tank is driving for most of a run), so the scripted brain mines in one offered window in twenty-two. Six times the mines of forty matches, in a fourteenth of the samples.

**The rare labels weighted.** `RARE=cap` in `tools/bc`: a sample with label l of head h counts the head's commonest label's count over l's, no more than cap, in the loss (`label_weights`, into `valid`); `RARE_HEADS=squad` for some heads only. On the forty matches at `RARE=20` over every head: drive 73.1 (78.0 without), gun 76.4, mortar 83.4 (92.5), drone 66.4 (92.2), squad 88.5 (95.8); every frequent-label head agrees less, as it must when a shot counts twenty. On the gauntlet it is the better brain all the same: G1 10 of 10 (`bc3` 8), G2 10 (8), G3 10 (8), G8 10 (0), G16 4 (0), and G13, G14, G17 still 0: a weight of twenty on a hundred and sixty-nine mines is not a policy either.

**The matches and the courses together.** `tools/bc` on the directory of both (1,827,739 samples; held out the matches' last four seeds and the courses' last thirty): on the matches drive 77.9, gun 86.2, mortar 92.5, drone 92.3, squad 96.2 (floor 96.6); on the courses drive 96.7 (floor 61.7), drone 99.7, squad 98.8 (floor 98.8). Rust's forward pass agrees to the decimal on the courses' range. With `RARE=20 RARE_HEADS=squad` the squad head reads 93.1 on the matches and 94.9 on the courses, the rest within a point. The clone of both is `nets/bc4.bin`.

| gauntlet | scripted | bc3 | bc4 | bc4 rare squad | logistics |
| --- | --- | --- | --- | --- | --- |
| G1 fire at an enemy in reach | 10 | 8 | 9 | 2 | 10 |
| G2 an enemy behind | 10 | 8 | 0 | 0 | 10 |
| G3 a shell on a standing tank | 9 | 8 | 10 | 8 | 10 |
| G4 a strike drone coming | 10 | 10 | 10 | 10 | 7 |
| G5 low armour, home in sight | 10 | 0 | 1 | 0 | 1 |
| G8 out of a pillbox's ring | 3 | 0 | 4 | 7 | 4 |
| G13 ore to the smelter | 10 | 0 | 0 | 0 | 10 |
| G14 oil to the refinery | 10 | 0 | **1** | 0 | 10 |
| G16 the raider takes the convoy | 10 | 0 | 0 | 0 | 8 |
| G17 the chain to the city | 10 | 0 | **2** | **3** | 10 |

(G6, G7, G9 to G12 and G15 as in the table above: 0, 0, 0, 0, 0, 0 and 10 for every clone.) The first clone that mines at all: two and three of ten on G17, one on G14, where no clone had one, and G2 lost (8 to 0) to the mixing, a course of one seat and no enemy behind it making a seventh of the samples. A clone's squad head wants its share of mines in the data, and the data wants the match's fights beside the course's runs in a proportion this morning did not find; the course trained by reward (section 131) is ten of ten on all three and remains the net that mines.

**The first-minute course.** `scenarios/training/12-the-first-minute-{industry,island,naval}`: the nine seats of course 11 for ninety seconds, paid two for a pillbox taken (the new count `pillboxes`, any pillbox the learner captured, the map's own included, beside `pillbox_taken` which counts the placed ones), one for being alive, a hundredth back for each point of damage taken; passed when a pillbox is taken. Held out, ten seeds: the logistics net 7 of 10 on industry, 7 on island (reward 0.64: the pillbox is taken and the tank is dead by ninety seconds, 76 points taken on average), 0 on naval (no pillbox within its squad's reach of the start; alive, reward 1.00). Forty generations from it with the five gauntlets in the course (36 s a generation beside the recorder): the population's mean 5.18, 5.19, 4.87, 6.06, 4.92 at 0, 10, 20, 30, 40, the net's pass share 0.62 to 0.81 and back, and the checkpoint at 40 reads what the start read: 7, 7, 0, the gauntlets kept (G14 9, G16 6). The net takes the pillbox already; what it does not do is live, and ninety seconds of nine seats pays "alive" once at the end, a signal the search did not find in forty generations. The course is kept for a longer run with a potential on the armour (`armor_gained`) and `damage_taken` weighted more.

**What is next.** The first minute wants the armour paid as a potential and a run of hundreds of generations on a machine with the hours (the fleet's `train` kind); a clone that mines wants the courses in proportion (the matches' fights kept, the courses' mines a tenth of the squad labels, not a hundredth); the census of r0155 wants a smelter the Quartermaster's side can deliver to, which is the quartermaster of the rules on its team: a census of a mixed team, two of the rules and one Quartermaster, is the next read.

## 134. The armour as a potential, the courses in proportion, and a mixed team for the census, 3 November

Paul: "the first minute with the armour paid as a potential and hundreds of generations on the fleet's train kind; the courses in proportion on the clone's record, the matches' fights kept; a census of a mixed team, two of the rules and one Quartermaster, so its ore has a smelter to go to." The three next lines of section 133.

**The first minute, to the fleet.** The three courses `12-the-first-minute-*` pay `armor_gained` one (the armour at the end less at the start, a share of full: a potential the search feels before "alive", which pays once at the end) and take back two hundredths a point of damage. Asked of the fleet as its `train` kind: run r0158, from `nets/logistics.bin`, the five gauntlets and the three courses, 400 generations, 32 pairs, 16 episodes a generation, 20 held out; its net and log come back to `out/r0158-train` when a machine has had the hours. Nothing is read from it here.

**The courses in proportion.** A thousand runs of G13, G14 and G17 on the record (398,900 samples, 4 s), beside the forty matches (1,708,039): the courses a fifth of the samples, where the morning's three hundred were a fourteenth; the fights kept by `RARE=5 RARE_HEADS=gun,mortar,drone`, so a shot, a lob or a launch counts up to five where a hold counts one. Held out, the matches' last four seeds: drive 77.5, gun 75.6, mortar 92.2, drone 90.8, squad 96.2; the courses' last hundred: drive 98.6, squad 98.9 (floor 98.8). The clone is `nets/bc5.bin`.

| gauntlet | scripted | bc3 | bc4 | bc5 | logistics |
| --- | --- | --- | --- | --- | --- |
| G1 fire at an enemy in reach | 10 | 8 | 9 | 6 | 10 |
| G2 an enemy behind | 10 | 8 | 0 | 1 | 10 |
| G3 a shell on a standing tank | 9 | 8 | 10 | 0 | 10 |
| G4 a strike drone coming | 10 | 10 | 10 | 10 | 7 |
| G7 a pillbox from outside its ring | 9 | 0 | 0 | 4 | 3 |
| G8 out of a pillbox's ring | 3 | 0 | 4 | 7 | 4 |
| G13 ore to the smelter | 10 | 0 | 0 | **2** | 10 |
| G14 oil to the refinery | 10 | 0 | 1 | **3** | 10 |
| G16 the raider takes the convoy | 10 | 0 | 0 | 0 | 8 |
| G17 the chain to the city | 10 | 0 | 2 | **9** | 10 |

(G5 0, 0, 1, 0, 1; G6, G9 to G12 0 for every net; G15 10 for all.) The clone mines now: nine of ten on the chain, three on the oil, two on the ore, where the morning's had two, one and none. It paid for it in the lone fight: G3 0 where `bc4` had 10, G2 1, G1 6. Five times the fights in the loss did not hold them against a fifth of the samples with no enemy in them. A clone's heads pull against each other through the shared hidden layers when the data for one head comes from a world the other head's data never sees; the course trained by reward has no such seam, and remains ten of ten on all three with its fights kept. The proportion that keeps both is not found; what is found is that it is a proportion, and that the record of a course of one seat teaches the fight to hold.

**The mixed team.** `bot_mix`, a choice (all | one | two | half): how many seats of a census's trial team play its `bot_style`, the rest the rules; the style goes to the team's last seats, so the leader and the guard, which build the base and the smelter, stay the rules. Asked of the fleet: run r0159, `bot_style = 16`, `bot_mix = one`, 400 seeds, named quartermaster-one; its ore and smelted lines against r0155's will say whether a Quartermaster whose side builds the smelter delivers what it mines. Nothing is read from it here.

## 135. The clone: the courses with an enemy in them, and the squad head trained apart, 3 November

Paul: "For the clone, a record of the courses with an enemy in them, or the squad head trained apart from the fight." Both tried while the fleet runs r0158 (the first minute, 400 generations) and r0159 (one Quartermaster beside two of the rules), which were still running at this writing.

**The courses with an enemy in them.** `scenarios/training/13-g13-with-an-enemy`, `-g14-`, `-g17-`: the three squad gauntlets with the far sitter replaced by a scripted Commander on Auto eighteen tiles off, for the record and not the gauntlet. A thousand runs: 126,097 samples, 1,052 mines, 366 shots, moving 63.5% (the gauntlets' 37.5%): the fight is on the record beside the mine. The fleet-map courses recorded the same way (three hundred runs of nine seats, 245,866 samples) carry 170 mines and 35 shots, the guard of a dealt map mining about as seldom as in a dealt match. The clone of the forty matches, the fleet courses and the enemy courses together, the fights weighted five (`bc6`): matches drive 77.4, gun 83.7, squad 96.4; the enemy courses drive 77.2, gun 94.4, squad 99.1 (floor 99.1). On the gauntlet it keeps the fight (G1 6, G2 10, G3 5, G8 7) and mines nowhere (G13, G14, G17 0), where `bc5`, from the same courses without the enemy, mined 2, 3 and 9 and lost the fight. With an enemy in the course the scripted brain's run is the fight first and the mine after, and the clone learned the first.

**The squad head trained apart.** `TRAIN_HEADS=squad` in `tools/bc`: only the named heads in the loss, from a `START` clone. From `bc3` on the forty matches and the thousand enemy-free runs (`bc7`): the squad head reads 96.2 and 99.5 (floor 98.8), and the drive head, out of the loss, fell from 78.0 to 34.7 on the matches and to 18.2 on the courses. The hidden layers are shared: training one head moves what every head reads, and the others, out of the loss, drift wherever the squad's gradient takes the layers. On the gauntlet `bc7` fires (G1 10, G2 10) and mines nowhere, and G4 fell to 0. A head trained apart wants the hidden layers frozen, which the trainer does not do; the fix is a flag on the layers, not another recording.

**The reading of the four clones of the day.** `bc3` (matches) fights and holds; `bc5` (matches and the squad courses) mines and loses the fight; `bc6` (with an enemy in the courses) fights and holds; `bc7` (the squad apart) fires and drifts. No clone has both, and the net trained by reward on the five courses has both. The clone's road to the mine is a frozen trunk or a separate net for the squad head; neither is built, and neither is needed while the reward-trained net plays. `bc6` and `bc7` are not shipped; the data files are under `build/bc/` on this Mac. The `13-*-with-an-enemy` files stay as recording courses.

## 136. The fleet's two reads: the first minute at 400 generations, and one Quartermaster beside two of the rules, 3 November

Paul: "pool the census team lines, write LR 136." The two runs asked in section 134 came back from the fleet by early afternoon: r0158 (saskatchewan, the first minute, 400 generations, 3 h 57 m) and r0159 (macmini, the mixed-team census, 400 seeds).

**The first minute, 400 generations.** From `nets/logistics.bin` on the five logistics gauntlets and the three first-minute courses with `armor_gained` paid one: the population's mean 4.66 at generation 0, 5.83 at 100, 5.46 at 200, 5.30 at 300, 6.21 at 350 and 5.43 at 399; the best of a generation between 5.4 and 7.9; the net's own pass share between 0.69 and 0.81 the whole run, where it began at 0.81. The checkpoint is `nets/first-minute.bin`. Held out on twenty seeds:

| course | passed of 20 | reward | at the start (10 seeds, LR 133) |
| --- | --- | --- | --- |
| G13 ore to the smelter | 20 | 9.42 | 10 |
| G14 oil to the refinery | 19 | 9.72 | 10 |
| G15 the convoy comes through | 20 | 6.00 | 10 |
| G16 the raider takes the convoy | 15 | 1.15 | 8 |
| G17 the chain to the city | 20 | 22.27 | 10 |
| 12 the first minute, industry | 14 | −1.61 | 7 |
| 12 the first minute, island | 14 | −1.51 | 7 |
| 12 the first minute, naval | 0 | 1.00 | 0 |

Four hundred generations read what forty read and what the start net read: seven of ten on industry and island, none on naval. The reward on the two passed maps is negative: the pillbox is taken (two) and the tank is dead by ninety seconds, the damage taken back at two hundredths a point outweighing the pillbox and the armour, so the potential paid on the armour did not give the search a gradient toward living, and the mean of the population wandered within a point of where it began. Naval has no pillbox within the squad's reach of the start, and the net sits alive for 1.00 every time: there is nothing on that map for ninety seconds to pay for, which is a fault of the course, not the net. The ten-seed gauntlet beside the logistics net: the first minute net keeps the squad (G13, G14, G15, G17 ten of ten; G16 10 where logistics has 8) and the fight (G2 10, G3 10, G4 10 where logistics has 7; G1 9), and loses a point on G5 (0 for 1) and G7 (1 for 3). It is the better net on the gauntlets and no better in the first minute. The search as run, 32 pairs and sigma 0.05 on 17,519 weights, does not find "survive ninety seconds among nine" from a reward that pays the pillbox once and the damage every tick; what the course wants is either a shorter horizon (the pillbox taken and then home) or the damage paid less and the ninety seconds alive paid as a potential too, and either is a change to the course before another four hours of a machine.

**One Quartermaster beside two of the rules.** Run r0159, `bot_style = 16`, `bot_mix = one`, 400 seeds on the twelve maps, finished on macmini. The pooled score of the trial team is **−5.05 ± 0.47 a seat** against the defaults, where the whole team of Quartermasters read −30.71 (section 133). By map: naval +0.13 and constanine −0.47 inside the noise; island −3.2, fortressislesx −3.4, generated −4.2, fidos-airstrip −4.7, industry −6.0, fortressisles2 −6.9, atlantic −7.8, europe −8.5, big-lizard −10.5, every one outside the noise. The lines, pooled over the 1,200 matches' team lines (the trial team's lines are the whole team's: two of the rules and the one Quartermaster; the seat's own share is the difference between the columns):

| line | one Quartermaster, two of the rules | the default teams | difference | r0155, a team of Quartermasters |
| --- | --- | --- | --- | --- |
| score | 42.45 ± 0.74 | 47.50 ± 0.55 | −5.05 | 20.53 |
| kills | 13.41 ± 0.21 | 16.60 ± 0.17 | −3.2 | 4.37 |
| deaths | 17.58 ± 0.19 | 15.23 ± 0.14 | +2.3 | 16.39 |
| built | 10.54 ± 0.32 | 13.61 ± 0.29 | −3.1 | 0.49 |
| road | 6.05 ± 0.25 | 8.18 ± 0.24 | −2.1 | 0.00 |
| **ore** | 3.99 ± 0.25 | 4.26 ± 0.21 | −0.3 | 7.78 |
| **smelted** | 2.25 ± 0.20 | 3.42 ± 0.19 | **−1.2** | 0.46 |
| **oil** | **0.58 ± 0.06** | 0.01 ± 0.00 | +0.6 | 5.05 |
| supply | 2,011 ± 59 | 2,098 ± 44 | −86 | 1,668 |
| held | 3.99 ± 0.08 | 4.10 ± 0.06 | −0.1 | 2.54 |
| workers lost | 0.77 | 0.91 | −0.1 | 0.24 |
| workers taken | 2.29 | 2.25 | 0.0 | 2.08 |
| pillboxes taken | 2.45 | 2.33 | +0.1 | 1.92 |

The question of section 134 was whether a Quartermaster whose side builds the smelter delivers what it mines: it does not. With the leader and the guard of the rules on its team the smelter stands (built 10.5 a match, where a team of nets built 0.5), the team's ore is what a team of the rules mines (4.0 for 4.3), and the team's smelted line is two thirds of the rules' (2.25 for 3.42). The seat the Quartermaster took was one of the rules' ore runners (every tank of the rules runs ore once after each fill-up), and in its place the net mines about as much and delivers 1.2 shells less a match: the ore it carries does not come to the smelter, which is what r0155 said at a larger scale (ore up, smelted a tenth) and the field of two does not say (G13 ten of ten). The oil line is the one thing the seat adds, 0.58 a match where the rules pump 0.01, and nothing uses it: the refinery of a ten-minute match seldom stands. The rest of the seat's cost is the fight: three kills fewer and two deaths more a match than a rules seat, and three builds and two road tiles fewer, which is the −5. So one Quartermaster costs a team five points a seat where sixteen cost thirty-one, and the saving is the rules' leader and guard, not anything the net does better in company.

Two notes on the read. The rules' own lines moved between r0155 and r0159 (ore 6.0 to 4.3, smelted 5.1 to 3.4, score 51.2 to 47.5 for the default teams), with no change to the rules between the two commits that was meant to move them; the two runs are compared within themselves above, and the drift is a thing to watch across the next censuses of game 8. And the trial team's lines in a `bot_mix` census are the team's, so a seat's share is read as a difference; a per-seat ore and smelted line in the census log would make the next such read direct.

**What is next.** The first-minute course wants its reward reshaped (the damage paid less, alive paid as a potential, or a shorter horizon ending at the pillbox) and a pillbox placed within reach on naval, before another train run. The Quartermaster's squad head wants the delivery, not the mine: a course where the smelter is the side's and far, with the ore aboard at the start, so the drive to the works is what the reward pays; and the census log a per-seat ore and smelted. `nets/first-minute.bin` is shipped as the better gauntlet net; style 16 stays the logistics net until a net reads better among sixteen.

## 137. The three follow-ups of 136: the first minute reshaped, the delivery course, and the census seat by seat, 3 November

Paul handed back the follow-up list of section 136 as the next job: "reshape the first-minute reward and put a pillbox within reach on naval before another train run; a delivery course for the squad head: the smelter far and the side's own, ore aboard at the start; a per-seat ore and smelted line in the census log, so a mixed-team read is direct." The fourth line, the rules' drift between r0155 and r0159, is a thing to watch, not to build.

**The first minute reshaped.** The three courses `12-the-first-minute-*` pay `alive_time` one (the share of the ninety seconds the tank lived, a potential the search feels every tick, where `alive` paid once at the end) and take back half a hundredth a point of damage (two hundredths in section 134, which outweighed the pillbox and the armour and made the reward of a passed run negative, −1.6). Held out, ten seeds, the logistics net: industry 7 of 10 at reward 0.58 (was −1.61), island 7 at 0.58 (was −1.51); the same shares as before, the reward now the right sign, so a run that takes the pillbox and lives longer is paid more than one that does not. The scripted brain on the same courses: industry 0 of 10, island 7 of 10. The scripted Commander on `defend_base` at seat 0 does not take industry's pillbox in ninety seconds at all; the net does, seven times in ten.

**Naval's pillbox.** Naval's starts are at sea on landing craft, and the `[[pillbox]]` placer walked from the start toward the centre asking for a land route from the anchor at every step, which a boat has to nowhere: "no open ground toward the centre" at every distance tried. The placer now skips the route when the anchor is afloat (`afloat`: a boat stands where the anchor is) and takes the first open ground toward the centre, where the craft lands; the course places one neutral pillbox fourteen tiles south of seat 0's start, on the island with the neutral depot. It stands and nobody takes it: the logistics net 0 of 10 at reward −1.05 (shelled on the way in), the scripted brain 0 of 10 at 1.00 in ninety seconds and at 0.41 in a hundred and eighty (it lands, is hit, and takes nothing). The course is honest now and no brain passes it, so it stays out of the train run below until the landing is a thing a brain does; the naval map's first minute is a landing, not a drive out of a ring.

**The delivery course.** `scenarios/training/14-the-delivery`: G13's shape with no deposit, the tank starting with eight ore aboard (`ore = 8` on a `[[tank]]`, new) and the side's smelter far to the west with its depot beside it, empty, two minutes; passed when a shell is smelted; the drive paid as the `closer` potential, the unload by `ore_in` (new: the ore the seat unloaded, from `OreUnloaded`, an expectation and a reward term), the shell last. The distance was found by reading three: with the smelter at twenty-four tiles the logistics net delivers 10 of 10 (reward 19.0), at forty 6 of 10 (6.55), at sixty 0 of 10 (0.48); the scripted brain 10 of 10 at every distance (about 20). The course is set at sixty. The net learned the drive to a works eight tiles off (G13) and does not carry it past forty: the senses hold the side's nearest working smelter as a bearing and a nearness, and at sixty tiles either the nearness has gone to its floor or the works is outside what the seat observes, and the net has no run in its training that began that far away. This is the gap r0155 and r0159 read among sixteen: in a dealt match the smelter the leader builds stands where the base is and the net mines where the deposit is, and the way between is the forty tiles the net does not drive. The course is the lever.

**The census seat by seat.** `fleet.rs` prints, after the trial team's line and only when a style is on the trial, a line for each of its seats: `seat N (<style> | rules): score, kills, deaths, built, ore, ore in, smelted, oil, supply`, with `styled` computed once from the same `bot_mix` rule the seating uses (the rule itself is hoisted out of the seating closure to serve both). `ore in` is the ledger's new `ore_in`; `smelted` stays the smelter owner's, as the ledger credits it, which is why a seat's delivery is its ore in and not its smelted. The lines begin with `seat`, so orrery's readers of `team (\d)` lines (`tools/terrain.py`, the fortify report) read past them.

**Asked of the fleet.** Three runs, after this commit was pushed so the machines build it: r0163, `train` `first-minute-2`, the five logistics gauntlets and the industry and island first-minute courses from `nets/first-minute.bin`, 400 generations; r0164, `train` `delivery`, the five gauntlets and the delivery course from `nets/logistics.bin`, 300 generations; and r0165, the census of one Quartermaster beside two of the rules again (`quartermaster-one-seats`, 400 seeds) for its seat lines, which say directly what r0159 said as a difference. Nothing is read from them here.
