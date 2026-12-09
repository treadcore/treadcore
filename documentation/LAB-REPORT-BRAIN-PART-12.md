# The brain, part 12 of 12: sections 152 to 170, 6 November to 4 December

Part 12 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 152 to 170, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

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


## 152. The Gladiator reads a maze net: nav_senses, the two kept numbers, and the rules' answer round a wall, 6 November

Paul: "How would we give a sensor to the AI net, and Brinz such that it has enough information to pass the maze." And of orrery's question which treadcore change to build: "nav_senses for the Gladiator".

**Why.** Crucible's maze build (`NAV`, orrery's report *Round the Corner*) gives a net nine inputs more and two outputs it reads back: 64 in, 48, 48, 6 out. The game reads a GPU net through the Gladiator (slot 17, `Duelist`), whose senses were crucible's 55 (`world_senses`). Until it read the other nine, orrery's bridge held the maze home's generations unread (`bridge_ready`): the card could elect them and the game could not credit them.

**What changed** (`styles.rs`):

- `Champion` reads a maze champion by its size (`NAV_CHAMPION_WEIGHTS`, 5,766 floats); `world()` holds for it and `nav()` names it; `think` gives six numbers, a four-output champion's last two nothing.
- `nav_senses`: the world's 55, then from 55 the bearing to the way's next point (sine, cosine), the way's length over RANGE, 1 when the enemy is walled off, how far the tank could drive along three arcs over 1.5 s (left, ahead, right, at half its turn rate), and the two kept numbers. The way is the map's own route (`route_kept`, the planner the rules drive by) where crucible searches a 32 by 32 grid; a clear line (`line_clear`) is the way itself, as crucible's `route_from` has it; an empty route is walled.
- THE ERRAND: when the straight line to the enemy is shut and there is a way round, the rules' answer the net reads (inputs 32 and 33) turns toward the way's next point at full throttle, as crucible's `errand` does and as the Commander goes round a wall by its route. In the open it is the script, so a world net reads what it read.
- `Duelist` keeps the two numbers between its decisions and forgets them when no enemy is in reach: a duel's begin at nothing, as each of crucible's runs does.

**Tests**, six new: a maze champion read by its size; one widened from a world champion (crucible's `widen`, every new weight nothing) answers as the world one did; round a wall the way leaves the straight line, is longer than the crow's distance, the straight arc is cut short and the rules turn with it; a walled-off enemy reads walled and the script stands; in the open the world's 55 are unchanged and every arc free; the kept numbers are read back and forgotten after the fight. treadcore-brain: 174 passed.

**Read in the game.** Crucible's trained maze champion (the errand arm, 30 generations; 0.660 mean share on the CUDA gauntlet) played eight games of 300 s as the Gladiator (`GLADIATOR=`, `bot_style = 17`) without a fault: -2.61 +/- 1.05 against the defaults, from this Mac, whose census plays one map of eleven. It is a check that it plays, not a read of how well: the bridge's census (192 seeds, every map) is that read.

**Not built here.** The Gladiator's net still has its say only in a duel, an enemy within RANGE; the mazes away from an enemy remain the Commander's. Crucible's two kept numbers are written every step; here at each decision (five a second), and only in a duel.

## 153. The intrusion dial: w_breach, a wall shelled by choice, the press temper moving it, 6 November

Paul: "We need to ammend the brainz coding to consider intrusion given its weights (and maybe temperment of bio)." And of orrery's question which treadcore change to build: "w_breach intrusion dial".

**Why.** The rules already breach, but only as a side effect: the mortar aimed at a pillbox inside a compound brings down the wall between (G33, 95.5%). A walled base with no gun inside, or a long way round to a base's gate, was never broken into by choice.

**What changed.**

- A dial, `w_breach` (`weights.rs`, `RANGES` 0 to 4, `pinned.weights` 0). A tank storming a base, with no hostile gun left to shell, finds the first impassable tile on the straight line to the base (`breach_wall`, `lib.rs`). If it is a wall, and the way in is shut or longer than `w_breach` times the straight line, the tank shells that wall from inside the mortar's reach and holds, or moves to a firing position `INDIRECT_MIN_RANGE + 2` tiles back along the line. A mortar's splash brings a wall down, so the tank goes through when it falls. Concrete or water first on the line is no breach: a splash only cracks concrete to a wall, and water stays.
- THE TEMPER (`commander.rs`): where the press row of the temperament matrix is set, it moves the breach's bar as it moves `press_odds`: `breach = w_breach x row(press)`. A tank in a pressing mood goes through sooner.
- 0, the default, never breaches by choice: the brain plays as it did until a census finds a value and promotes it.

**Tests**, two new (`lib.rs`): a shut base is breached at the first wall on the line, and there is no breach without a map; a gate on the line is driven through, and a gate round the far side is worth a breach at 1.5 and not at 4. treadcore-brain: 176 passed.

**Not measured.** A storm begins after long contact with an enemy, so no single scenario shows the dial at work; the census does, and the line's search may now try it.

## 154. A wall takes the gun: two direct hits open a gap, as crucible's walls do; the breach by the gun in range; game 9, 6 November

Paul: "continue unifiying the motor and the types of direct fire to take down a wall. Treadcore's rules should match crucible. Crucible is made for Cude GPU equivalanet to train and compare with existing gladdiators and ai brinz." Asked which way to unify, he chose: "Treadcore takes direct fire".

**Why.** The two games felled walls differently. Treadcore's walls fell only to a mortar's splash (a wall tile within 0.7 of the splash radius becomes rubble, concrete becomes wall); crucible has no mortar, and its gauntlet's walled base (B1) was breakable by its gun as a stand-in. A net trained on the card and a brain played in the game should meet the same walls.

**The rule** (`treadcore-sim`, `WALL_HEALTH` 90, game 9):

- A direct shot aimed at a wall tile, the first tile on its line that stops fire, is taken (`wall_shot`); a shot at anything behind a wall is still refused, as before.
- Its shell takes `DIRECT_DAMAGE` (45) from the tile it strikes and from its neighbour along the wall, on the side of the tile it met (`hit_wall`); at nothing both are rubble. Two hits open a gap two tiles wide, a tank's way through. What each tile has taken is kept (`World::wall_hits`, serialized with a default) and forgotten when the tile changes.
- The mortar's splash fells walls at once, as before. Concrete is not hurt by the gun.

**Crucible matches** (crucible, the forest branch): every wall takes the shell that stops on it, in training and in every gauntlet file, and at `WALL_HP` (90) gone a gap of 3 tiles opens where it struck instead of the whole bar falling; what stands on either side is whole again. Crucible's tank is 2 tiles wide where treadcore's is 1.5, hence 3 for treadcore's 2. Crucible's shells stop on any wall they meet, aimed or not; treadcore's gun is refused unless aimed at the wall. That difference is kept: crucible's tank fires along its hull, with no aim point.

**The brain.** The breach (`w_breach`, LR 153) uses the gun when the wall is within direct range and in its sight (`wall_in_sight`), the mortar beyond, and moves to two tiles inside the gun's reach otherwise. The brain aims at a wall only there, and `w_breach` is 0 by default, so the defaults play as they did on game 8's walls unless a shell is aimed at one.

**Tests**, three new: two direct hits open a wall two tiles wide and the other side stands; a shot at what is behind a wall is still refused; the wall on the line is in the gun's sight and one behind it is not.

**Game 9.** `GAME_VERSION` 8 to 9: the census of game 8 does not count for game 9 (the planner splits them); queued `weights` jobs of game 8 are moved to `stopped/` and the running transform cancelled when it ships.

**The guides say it.** `HOW-TO-PLAY.md` (the wall tool) and `MAPS.md` (the terrain table) state game 9's rule: a wall falls to a mortar's splash or to two flat shots aimed at it, and concrete is not hurt by a flat shot. `BRAIN-MAP.md` is written again (`make brainmap`): 636 functions and 194 tests with LR 152 to 154's.

## 155. The census's probe seeds: eight seeds the same for every candidate, on the maps that tell a verdict soonest, played first, 6 November

Paul, of orrery's question whether to order the census's maps by how soon they tell and to give every census the same first seeds: "Map order first, Probe seeds". And of the two maps LR 151 added to the rotation: "how much worse is it to do them all. and keep a history and a passrate."

**Why.** Every census plays fresh seeds (its SEED0 is the job's number times 10,000), so no seed is ever played by two candidates and no seed's own telling power can be read. A map's can: over 10,793 censuses (orrery's `seed_sense.py`), naval, constanine, island, industry and the generated map agree best with the verdict for the least noise a seed; a naval seed is worth about fourteen of europe's toward it.

**What changed** (`scripts/census.sh`): with `MAP=all` a census first plays `PROBE` (8) probe seeds, then `SEEDS - PROBE` of its own from `SEED0`. Seed n plays map (n mod k), so the j-th probe is (10^9 + j) x k + the index of its map in `PROBE_MAPS` (naval, constanine, island, industry, generated, round again): the same numbers, on the same maps, for every candidate, far past any census's own seeds. They run first, a seed a job, so a sequential census's first look reads them; a re-read plays fresh seeds alone. `run.env` names them (`PROBES`). `PROBE=0`, or any other `MAP`, is the census as before. A census of 55 seeds on 8 cores takes about one seed's time more.

**The thirteen maps.** `MAP=all` is every map file but the world, since LR 151 the proving ground and A Flame War Modified too (`common.sh` now says so). Kept, at Paul's word, with their telling and pass rate written every six hours to orrery's `plan/maps-history.jsonl`. They cost: the two take 15% of a census's seeds and tell almost nothing, so a verdict on all thirteen needs 18% more seeds for the same confidence, its standard error 8.6% wider at the same seeds. The proving ground's pass rate is also its own: a candidate beats the defaults there 27% of the time, against about 40% on the rest.

**Tried.** `MAP=all PROBE=3 SEEDS=6 SEED0=5` on this Mac: the probes 13000000002, 13000000017 and 13000000027 played naval, constanine and island; seeds 5 to 7 fidos-airstrip, A Flame War Modified and fortressisles2; all pooled by map as before.

**What it will tell.** Once a few hundred candidates have played them, each probe seed's difficulty and discrimination can be read as an exam's items are, and the census can play the most telling seed next.

## 156. Two client tests read what they expect from the game, not from the day they were written, 6 November

Paul, of orrery's question which housekeeping to do: "Fix 2 old client tests".

**Why.** `treadcore-client`'s `keys::key_setup_shows_the_pick_and_the_wait` and `tune::the_page_moves_a_weight_and_puts_it_back` had failed since before LR 152. The first took the last action for `key-setup`; the fleet messages and `buy-stores` were added after it. The second expected alpha a step up to read 0.45, from a default of 0.4 that a promotion has since moved (0.1495).

**What changed.** The key test asks for `key-setup`'s own row (`Action::ALL`'s position of it). The tuning test expects alpha's default plus one step, rounded as `Settings::nudge` rounds, and looks for that value on the marked row. treadcore-client: 34 passed.

## 157. `w_smooth` split: each yes-or-no part of smoothing a choice of its own, 13 November

Paul, of orrery's report *Always Forward* and its first step: "then the smooth. Do your recommendation."

**Why.** `w_smooth` is one number doing five things. The move's desire vector and the retreat thresholds blend by it, and above 0.5 four yes-or-no behaviours turn on together: the turret's confirmation, the stance's advance scalar, resupply by the doctrine alone, and the rung's confirmation (`Settings::smooth_on`, four places in `commander.rs`). The fleet read `w_smooth = 0.525` held out thirteen times from 5 to 10 November at +2.00 to +4.32 a seat on the score, and each time it gave up 0.30 to 1.33 kills less deaths a seat, and orrery's trade rule refused it. Nothing could say which of the five carried the gain and which the loss.

**What changed.** Four choices at the table's end, `smooth_turret`, `smooth_stance`, `smooth_supply` and `smooth_rung`, each `with_w_smooth | off | on`, and `Settings::smooth_part(W)`, which the four places now ask. At the defaults every part follows `w_smooth`, so no game plays differently: the pinned brain names the four at 0. The blend stays `w_smooth`'s own. orrery's A/B trials read every version of every choice each generation, so each part is read on by itself, against the defaults, with no other part moved.

**Proved.** `each_part_of_smoothing_follows_w_smooth_until_its_own_choice_says`: as built, all with `w_smooth`; past a half, all on; off and on each that part's alone; `smooth_turret = 2` parses and leaves `w_smooth` off. treadcore-brain: 178 passed.

**Still open.** Which part carries the +3 and which the lost fights: the fleet's reads will say. The blend is not split (the desire vector's share and the retreat thresholds' are one number still).

## 158. A small drop passes and moves its floor; a collapse does not, 13 November

Paul: "I want to accept the world, the best suggested way to move forward ... and adapting the tests to just pass with current numbers. Then we can progress forward." Asked which tests, he named all three kinds (the brain's unit tests, the gauntlet's floors, the families' floors); asked what a drop should do, "pass on a small drop".

**Why.** A floor was a wall. A brain better by points a seat and a point under one file's floor was refused whole: seven candidates in a week on the gauntlet's G20 at 58% against 60%. And the day's own test of the split of `w_smooth` (LR 157) parsed `smooth_turret = 2` and expected `w_smooth` off, which is true only while the default is under a half: the promotion of `w_smooth = 0.525` failed on it the same morning.

**What changed.** `every_family_holds_its_floor` reads `FLOOR_GIVE`, a share: a family under its floor by no more than that holds, and its line says "holds, a small drop"; under by more it is UNDER as before. `scripts/floors.py` reads the families' lines and the gauntlet's table against the scenario files: every file on its floor, or under it by no more than the give (0.05 unless said), passes, and with `--write` each small drop's floor is moved down to what it scored less a hundredth; anything under by more is a collapse, exits 1, and nothing is written. Floors only move down there; raising one is a person's. The test of the split names `w_smooth` where it means it.

**Proved.** `floors.py` on a family at 52.0% of a 55% floor: passes, floor to 0.51; on `a-raid-on-the-held-ground` at 0 of 400: a collapse, exit 1, nothing written. treadcore-brain: 178 passed.

**Still open.** A floor moved down stays down until a person raises it: a run of small drops can walk a floor a long way, five points at a time. orrery's watch lists what moved.

## 159. Deployables, settlements and loadouts: a plan in phases, 2 December

Paul asked for upgrades for pillboxes and the rewards for their kills, placement taught as in a tower-defense game, base calls that tanks answer, logistics (crawlers, jump-pack quadcopters, metal from forges), settlements that draw refugees, a trailer a tank can tow, classes chosen at spawn, the net widened to set an upgrade goal, and what it all changes in orrery. He asked for it as a lab report in phases first, and later sent a transcript on layered point defence (the Phalanx replacement).

**What changed.** A subject report of its own: `LAB-REPORT-DEPLOYABLES.md`. It has goals D-G1 to D-G9, each with its confirming result; an inventory of what exists, so the plan builds on supply, `Command::Buy`, `Command::Tow`, Defend pings, `Job::Request`, smelters and carriers instead of duplicating them; the architecture (metal and the Forge, pillbox mods with upkeep, kill credit and bounties, `BaseAlarm` and `Job::Upgrade`, crawler and quad carriers, settlements and refugees, classes with "Line" exactly today's tank, and from the transcript one mount and one weapon: Gun, Launcher, Laser and Rack, with a C-RAM trailer); the placement scorer `site_value` and an oracle that plays every candidate tile, with regret as the metric; a DEPLOY sense block of 32 and a Build head of 6, appended and masked; gauntlets G34 to G43; orrery's changes; phases D0 to D9.

**Proved.** Nothing. It is a plan, and no code changed.

**Answered the same day.** Weapons stack on a pillbox's hardpoints, limited by the feed its base can carry. A crew not revived within its 20 s becomes refugees. The pillbox and its upgrades are optimized together by a planner (greedy by value per cost, the report's 5.2b), checked by an oracle that plays the best builds.

**Still open.** Two questions in its section 12 (classes in the census; the order of the phases), and the go for D1.

## 160. The placement planner and its oracle (D4a): one pillbox within 5% of the best, a pair not, 2 December

Paul: "yes census all-Line is fine. commit push, then start D4", then "continue. iimpliment. assume my agreement", "yes push to orrery too, option 2", "yes, do a and b". The record, read by read, is `LAB-REPORT-DEPLOYABLES.md` section 13; the check-in is CI-107.

**What changed.** `siting.rs`: a greedy planner that places pillboxes by a site's worth over the attackers' routes (cover, saturating at 0.8; support; sight; fed within `PILLBOX_SUPPLY_REACH`; less exposure to a gun that outranges it; guard, whole within 6 tiles of home and nothing at 8). `plan_joint` was tried and set aside. `scenario.rs`: `[[pillbox]] exact` and `planner`, `SITE_OVERRIDE`, `pillbox_kills`, `worth` (damage over a tank's armour), `placed_worth`, `play_out`. `learn.rs`: `PLACEMENT=1`, the oracle: every candidate played, the optimum, regret, the planner's top three measured, every site with its terms to `placement-sites.tsv`; `PLACEMENT_FILES`. `scenarios/placement/` P1 to P3; `scripts/fit-siting.py`. orrery 53d2e3a: the harness kind `placement`. No rule and no default of any bot changed.

**Proved.** On the fleet (20 seeds a site, a 2-tile grid; the tables match to the digit across machines): P1 regret 0.044, P3 0.045, P2 0.247 and 0.269. The rule, restated before the run it judged, asked ≤ 0.25 in all four cases and the planner's top three within two standard errors of the optimum on two files of three: not confirmed (0.269; one file of three). The measure was corrected three times on the way: the bait's death ended the match; a kill was counted twice; an unfed pillbox's 8 shells capped every site. The brain's tests pass, and the planner's six.

**Still open.** A pair, which does best clustered deep by home. D4b, and whether the planner or the oracle's labels teach the brain.

## 161. The castle's road pillboxes where the placement planner puts them (D4b), 2 December

Paul: "do 1, D4b for single placements". The rules brain's single placements are a capped castle's road pillboxes (`castle_road` 2; the two inside are decreed). They stood beside the road every four tiles out, 8 and 12 tiles from home, the forward, lone site the oracle measured worst (LR 160).

**What changed.** `Plan::score_road_sites` (fortify.rs) puts each where siting.rs's greedy planner puts a single pillbox, the castle's pillboxes standing, against the plan's threat, outside the wall and off the plan's tiles; the Commander scores them once with the map in hand (`think_on`). `place_scored` (choice: beside_road | planner), default planner, range 0 to 1; `pinned.weights` names it. No rule changed.

**Proved.** The census (r0361-00, jaguaribe, 5ce3d54, 55 seeds by 3, 900 s, every map; `place_scored = 0` against the defaults, `adopt=no`): −0.01 ± 0.02, within the noise. The families on defaults@5ce3d54 (f0488): all nine hold. The brain's 185 tests pass, one new (`the_road_pillboxes_go_where_the_planner_says`). Confirmed by the rule written before the run.

**What it says.** It does no harm and seldom runs: in 53 of 55 seeds the games are bit-identical either way. The road pillboxes are the last thing a castle does, and 900 s seldom reaches them.

**Still open.** A census on the castle maps alone, 1800 s, to read whether the planner's sites help.

**The castle census (r0363, boburner, 1800 s, the five castle maps; both sides on 70561c4's values).** +0.00 ± 0.00 over 55 seeds: no measurable effect, exercised in 1 seed (constanine). Castles are held in 134 of 165 games, but where their road pillboxes stand almost never changes a game. It stays on, doing no harm.

## 162. Metal, the forge and the pillbox's mods (D1, game 10), 2 December

Paul: "do both, census on the fleet and start D1". The first rule phase of the deployables plan (`LAB-REPORT-DEPLOYABLES.md` 4.2, 4.3; its section 13 has each choice and its cause).

**What changed (game 10, `GAME_VERSION` 10).** A **forge** (`StructureKind::Forge`, 5 material) stands beside a deposit as the smelter does and takes the ore a tank unloads beside it: `FORGE_ORE` (2) for one **metal** every `FORGE_MAKES_EVERY` (3 s), into its owner's `Player::metal` (seen in `Observation::metal`). A pillbox carries `mods: PillboxMods`; `Command::Buy { upgrade: Upgrade::Pillbox(Mod), at: pillbox }` buys the next level, the tank within `MOD_REACH`, paid in supply and metal from the side (`Mod::price`; level 2 costs twice level 1). Calibre +1 range a level (2), plating +15 health a level (2), autoloader reload ×0.7, flak air reach ×2, magazine twice the shells. **Upkeep:** the gun's mods (calibre, autoloader, flak) work while the pillbox holds a shell, and each shot that uses them burns one shell a level. Lifting dismantles mods; towing and capture keep them. F7 (`buy-mod`) is the person's key; the HUD shows METAL beside SUPPLY; the forge has its voxel model. Radar waits for D3.

**Proved.** Four new sim tests: `a_forge_turns_ore_into_metal`, `every_pillbox_mod_buys_and_works` (each level's price, each effect, a starved pillbox's mods dark), `a_mod_is_refused_far_short_or_not_ours`, `calibre_reaches_further_while_fed_and_burns_its_upkeep` (and a bare pillbox's shot is still free). The whole workspace passes: the sim's 72, the brain's 185 (17 ignored, as before), the client's and server's 52.

**What it says.** Nothing a bot does changes: no bot builds a forge or buys a mod until D3, and a bare pillbox is today's number for number. The families on the D1 commit are the check that it is so: f0496 (defaults@4ab3f8b, aa0dc28 with auto's replayed r0362 weights) against f0491 (defaults@57829c9, the same weights without D1): all nine hold, every count identical. Confirmed. The census that measures mods is D3's.

## 163. A pillbox's kills: credit, veterancy and the bounty (D2, game 11), 3 December

Paul: "more. continue. next". The deployables plan's D2 (`LAB-REPORT-DEPLOYABLES.md` 4.4; section 13 has each choice and its cause).

**What changed (game 11, `GAME_VERSION` 11).** A pillbox whose shot finishes a hostile tank has the kill: `Event::PillboxKill { pillbox, owner, tank, bounty }`. It gains a level of veterancy (`Pillbox::veterancy`, up to `VETERAN_MAX` 3), each +5% damage (`VETERAN_DAMAGE`; `Pillbox::shot_damage`). A modded pillbox's kill also pays its owner the bounty `BOX_KILL_SUPPLY` (8), on top of the kill's own `SUPPLY_KILL`, which every pillbox kill already paid. The ledger's `turret_kills` counts the event, not a same-tick guess. The newswire says "X's pillbox has the kill: bounty 8".

**Proved.** `a_pillbox_kill_pays_its_side`: a bare and a modded pillbox each finish a tank; the event names the pillbox; veterancy 1 and its damage; the bounty paid only for the modded one; a veteran of three does 15% more. The workspace passes: the sim's 73, the brain's 185 (17 ignored), the client's and server's 52.

**Confirmed.** Veterancy changes bot games, so the families were the guard: f0498 (defaults@9a94ee2, 90c0a2c with the line's weights) against f0496, all nine hold with every count identical, likely because a family seldom reaches a pillbox's second kill.

## 164. The base calls: the alarm and its answer (D3a, game 12), 3 December

Paul: "more. continue. next". The deployables plan's D3, split: D3a is the alarm, D3b the rules brain buying mods (`LAB-REPORT-DEPLOYABLES.md` 4.5; section 13 has each choice and its cause).

**What changed (game 12, `GAME_VERSION` 12).** A pillbox of a seat hit by a hostile raises `Event::BaseAlarm { owner, at, level }` for its side, heard by the side alone, the owner too. It comes one a side every `ALARM_EVERY` (5 s), at a level of 1 to 3 by the hostile tanks within `ALARM_COUNT_R`. The Commander hears it as a Defend call (`hear_pings`) within `answer_base × ping_defend_reach`. `answer_base` is a new weight, 0.6, range 0 to 1, pinned; 0 never answers. The newswire shows the call to a person.

**Proved.** `a_hit_pillbox_raises_its_sides_alarm` (the event, its level, the side alone, the rate, no shooter no alarm). G37 `g37-the-base-calls.toml`, the rules on 200 seeds: 91.5% ± 2.0% answered, 2.5% ± 1.1% with `answer_base = 0`; floor 0.88. The workspace passes: the sim's 74, the brain's 185 (17 ignored), the client's and server's 52.

**Still to read.** The census `answer_base = 0` against the defaults, and the families on the D3a commit.

## 165. Crates: what a destroyed tank carried, left where it fell (game 13); and crucible's endless files, 3 December

Paul: "on the gaunlet and maze, when the pillbox is taken down, a second appears somewhere else. infinatly. and at the point, the tank should continue to try to take the pillboxes and colelct crates. also crates need to exsit in thetreadcore world. as in. when a tank is killed. its resources are dropped on the map like crates." From orrery's session, branch `crates-endless` (on `crucible-ammo`).

**What changed (game 13, `GAME_VERSION` 13).** A tank destroyed on land leaves a `Crate` where it fell, with its shells and its squad's material, ore and oil (`Event::CrateDropped`); the wreck keeps nothing, so a tank revived from it comes back empty. Any living tank of any side within `CRATE_RADIUS` (1.2 tiles) takes what it has room for (`Event::CrateTaken`); a crate lies `CRATE_TICKS` (60 s). A tank sunk at sea leaves none. A player sees the crates its eyes see (`Observation::crates`). The Commander takes a crate in sight with something it has room for within `crate_reach` (a new weight, 10 tiles, range 0 to 30, pinned), when no hostile tank is within `FIGHT_NEAR`, before the road home; 0 never.

**crucible** (switches, off in a file that names none of them): `endless` with `[[site]]` places and `take_pay`: once the camp's stages are done, the pillbox taken stays the learner's and pays, and a new one, the other side's, rises at the next site in turn, its guard beside it, risen if it fell; the learner rises at its depot whenever it falls, and under 40% armour mends there first. `drops`: a fallen tank leaves a crate of its shells (and the learner's ore). A trace's step is 40 floats (the pillboxes' places, the crates, the endless takes after the 22 of before).

**Proved.** `a_destroyed_tank_leaves_a_crate_that_a_tank_takes`, `a_tank_sunk_at_sea_leaves_no_crate` (the sim's 76), `a_tank_short_of_shells_goes_for_a_crate_in_sight` (the brain's); the workspace passes. `crate_count` (8 seeds of naval, 16 tanks, 8 minutes): 28 to 39 kills a match, 18 to 29 crates, 97 to 278 shells moved by crates, most taken by the fallen tank's own side (an ally that revives a wreck stands on its crate). crucible: all 24 gauntlet files the same as main to the bit; the 24 gauntlet files read as main's to the bit (mean share 0.844 both, read twice, before and after the endless learner's rise); P4, which names none of the new switches, reads as before run for run; on P5 the endless siege (orrery trial 0022, twelve generations, 8 runs, 300 s) every run that took the house played on to the end and took up to four pillboxes (M0054, twice), 32 takes in all; before the rise and mend-first (trial 0021) no run took a second: the learner came out of the house at 10 armour and fell to the next guard.

**Decided (Paul, 3 December: "first to the wreck gets it.").** The crate goes to the first tank to reach the wreck, of any side, the reviver included; the revived tank keeps nothing. As built.

**Read: the census `crate_reach = 0` (orrery run r0365, 3 December).** 55 seeds, 900 s, every map, three respawns, against game 13's defaults at ba13ccf on whitewolf. Turning the detour off read **+2.71 ± 1.73**, inside the noise, so it shows no gain from `crate_reach` at 10. Six maps read outside the noise, each over only three or four seeds: five of them for 0 (europe +14.0, fortressislesx +14.2, fortressisles2 +10.5, proving +9.4, generated +4.5), and atlantic for 10 (−9.4). The weight stays 10 until Paul decides; the read is the evidence for that choice.

**Still to read.** The families (`defaults@ba13ccf`).

## 166. Ready before the fight: the empty gun's house taken, 3 December

Paul, after the backlog was read to him ("Say go and I'll start on P3"): "ok. right seems they are computing." The backlog's first item: on orrery's P3, the empty gun, every generation armed, fetched the refugees and delivered its ore, and none took the house. From orrery's session, branch `crucible-ready`.

**Why none took it.** A trace of every run from the delivery to the end (orrery trial 0018): the learner delivered its ore from 2.9 tiles, inside the smelter's 3 and outside the depot's 2, so it never mended; it drove to the gate with 40 armour, and the castle's first shell (45) ended it before it fired. Its last chance rose with the file's load, no shells; the rules went for the house all the same and parked at the gate's east corner with an empty gun, and the castle shot it three times.

**What changed (crucible `READY`, on; `R_READY=0` as before).** Going for a pillbox that stands, in a file with a depot of the learner's, the route goes home first when the living guard's one shell would end the learner (armour at or under `DAMAGE`, 45) or it has `READY_SHELLS` (4, the Commander's `LOW_SHELLS`) or fewer, and on when it has `MEND_FULL` (90%) of its armour, while the guard lives, and a full gun. Out of a fight, never from one: a guard alive, in the gun's reach, seen and in a clear line holds it. The progress a run is paid for is still measured to the pillbox. In an endless file it replaces the mend under 40% armour. In `treadcore-brain`, `OneNetBrain::ready_goal` (onenet_brain.rs) mirrors it for a pillbox goal; treadcore's Commander already goes home this way (`needs_home`). No game rule changed.

**Two forms that failed.** Turning for home whenever low, the learner arriving at 85 armour took the castle's first shell, turned before it fired back, and the castle stood at 100 every trip: P4's house fell in no run of 96 (15 before, trial 0024). Out of a fight only, it went home from the rubble it had just made, with 4 shells, before driving onto it, and fell on the way: P4 12 runs (trial 0027). A pillbox felled is not a fight.

**Proved (orrery trials, twelve generations of the maze home M0020 to M0083, 8 runs each).**

| Map | READY off | READY |
|---|---|---|
| P3 the empty gun (180 s): runs that took the house | 0 of 96 (0023) | 80 (0028), by 11 generations, 7 or 8 of 8 each but M0020 (3) and M0054 (0) |
| P4 the siege (180 s): runs that took the house | 15 (0023) | 15, the same runs, stage for stage (0028) |
| P5 the endless siege (300 s): pillboxes taken | 32 (0025) | 68 (0029); the house in the same 15 runs |

With `R_READY=0` the trials replay the earlier ones run for run (0023 as 0018, 0025 as 0022). The house falls a life at a time: the learner and the castle trade down to 10 armour each, the learner falls, rises, rearms at home and returns, and the castle, which does not mend, falls to one shell. M0054 delivers at 138 s and is rearming for its second trip when the 180 s end. The 24 gauntlet files read as main's to the bit (256 runs each, M0083, mean share 0.843 both, the first form and as built), as they must: none has a depot. `a_maze_net_short_of_armour_or_shells_goes_home_before_a_pillbox`; the workspace passes (the brain's 204, the sim's 76, the client's 34).

**Found on the way: the route's cost.** The GPU islands' generations have played 55 to 85 s since 11:40 on 3 December, against 14 to 15 s before (calber's own logs; the other islands alike). 11:40 is when the first segment received crucible-pac's source. One generation of the islands' own run, played on calber's card beside its segment (the maze home's `island.state`, its ladder and 24 tasks, eps 256): 30.9 s for the source before crucible-pac (ab615a8); 31.7 s for main with `R_CLEARANCE=0`; 90.8 s for main as built; 118.9 s with `NEAR`. The hull's route (`CLEARANCE`: `hull_clear` along the field's path and over the cells in sight, every third step) triples a generation's cost, and NEAR's second `route_from` for the bend adds about a third. The ammo work and game 13 cost nothing measurable. What CLEARANCE buys was measured (69 s of 120 pressed on walls on the pac-maze to 7.7); what it costs was not, until now. Recommended, and Paul's word: the hull's route worked out again only when the tank has moved to another cell or reached its waypoint, and the bend only when the waypoint changes, behind a switch, read against main.

**Still open.** P1 to P5 into training is Paul's word; the castle in the trial maps does not mend, so the lesson is attrition, which a mending guard would not allow; the route's cost.

## 167. The route's cost: the same answers in 44% less time, 3 December

Paul, on LR 166's finding (the hull's route triples a GPU generation's play): "yes continue. fix the speed". From orrery's session, branch `crucible-speed` (on `crucible-ready`).

**Where the time went.** A counting build of one generation of the islands' own run (whitewolf: the maze home's population, its ladder and 24 tasks, eps 256): 57.3 million route readings, 36.5 million routes worked out and 16.6 million bends; 694 million hull tests, 20.9 billion samples. The path down the field tested about five cells from its far end before one cleared; 18.2 million times none did and the cells in sight were tried, half of them finding none after trying every one. Each sample asked every wall, pillar and grove.

**What changed (crucible `ROUTE_NEAR_ONLY`, on; `R_ROUTE_NEAR_ONLY=0` as before).** The hull's test asks each wall, pillar and grove only at the samples along its own stretch of the line: the line within its box grown by `TANK_R + CLEAR_MARGIN` (the most room a sample asks), a circle's chord. The arena's edge is asked at the first and last sample only: the inside of a box along a line is one stretch. The arcs and NEAR's whiskers ask only the walls and pillars within their reach. The tank's own room (the start's clearance) is worked out once for the straight test and the route. NEAR's bend (the route from the waypoint) is worked out again only when its waypoint, goal or field (`Nav.ver`) has changed. Each is the same test of the same points.

**Proved.** The 24 gauntlet files in the islands' build (NEAR, M0083 widened, 256 runs each): byte for byte main's (boburner; and whitewolf, with the keep below off). Orrery's trial of the pac-maze and the fast lap (twelve generations, 8 runs, 120 s): main's traces and the branch's byte for byte (trials 0034, 0035). One generation of the islands' own run: boburner 194.3 s to 108.1 s, whitewolf 160.3 s to 90.5 s, the same scores; with `CLEARANCE` off whitewolf's is 49.6 s.

**Tried and dropped: the route kept.** A waypoint kept between readings while the hull still reached it (at most 1.5 s) brought whitewolf's generation to 81.3 s, but the tanks drove to a waypoint that no longer moved ahead of them: on the pac-maze 3.00 tiles a second through turns fell to 1.50 and its fitness 1.51 to 0.90 (0.6 s against 9.0 on walls); worked out again within 4 or 6 tiles of the waypoint, 1.30 and 1.36; and F2 1.00 to 0.98, F3 0.41 to 0.28. Not kept: every change here answers as main does.

**Still open.** The rest of the hull route's cost (90.5 s against 49.6 without it on whitewolf): the path's far cells and the cells in sight that do not clear. `OneNetBrain` needs nothing: nothing it computes changed.

## 168. The lock: SENSES-71, the anchor and the challenger, 4 December

Paul, deciding the questions of orrery's *Where the Tank Looks* (third edition, Section XVII; "wow. looks like we should start a plan. lets impliment"): M0083 the anchor and calber 4348 the challenger; the 71 senses locked as they are, the enemy's compass tested before it changes; brain-3 to pin crucible's source; boburner for the attention trial. The plan's L1 and L2.

**Why lock.** The world ladder has held M0083 against 282 elections since 30 November; the NEAR home's candidates beat it head to head by 27 to 33 standard errors and fall under C7 and T3. The 71 senses use 6,102 of the 6,144 weights two nets may have in 48 KB of shared memory, so none can be added. Locking writes down what already holds, so that improvement is measured from a fixed point.

**What changed.** `SPEC-BRAIN-2.md` gains SENSES-71: the 71 inputs by index and how each is measured, and the flags that feed them (`CLEARANCE`, `NEAR_RANGE` 4, `READY`, `ROUTE_NEAR_ONLY`). In orrery, `tools/nets.py` registers crucible's milestones beside the CPU's nets and writes `TCNET2`; M0083 and calber 4348 are kept in the vault as `TCNET2` spec 1 with their roles, their weights byte for byte the islands' files (sha e51b1df9edd0 and be09dbdeca9a). No code in treadcore changed; no rule; GAME_VERSION stands.

**Still open.** brain-3 (L3): each segment ships the live `crucible.cu`, so the lock of the senses' meanings holds only by convention until the source is pinned. E1 and E4 (the census and the compass) need a census build's switches (M1).

## 169. The census's switches, and the anchor's first census, 4 December

Paul, after the lock ("so. continue. improvements. look at back log. continue coding."). The plan's M1 and E1's first read (orrery's *Where the Tank Looks*, Section XIII).

**What changed (crucible, `R_CENSUS=1` builds only).** `--champions A.bin@GROUP:OP+...` plays a net with its senses altered: zero, hold, scale, offset, noise, stale (up to 10 steps), the compass masked by sight, the ray slots turned, shuffled or mirrored (the net's turn mirrored back). The groups are SENSES-71's blocks or index ranges. The gauntlet already pairs every champion against the first, run for run, so a variant's loss comes with its standard error and the files it is lost on. A training build compiles none of it.

**Proved.** On boburner, through orrery's bench (a job between two segments, its own directory): the census build with no switch passes the anchor exactly as the training build does, 24 files of 24, 256 runs each (the acceptance test). The switches' logic was first checked off the card: the same code compiled natively on the Mac and every switch driven by hand.

**The anchor's first census** (M0083, every group taken away in turn, 24 files x 256 runs, paired):

| Taken away | Loss (mean share) | se | z | Files most (runs lost) |
|---|---|---|---|---|
| body:zero | +0.3372 | 0.0061 | 55 | C2 256, C7 238, K2 228 |
| memory:zero | +0.1833 | 0.0050 | 37 | T3 238, T2 233, M3 226 |
| rays:zero | +0.1530 | 0.0047 | 33 | T3 255, C7 216, M1 194 |
| arcs:zero | +0.1017 | 0.0039 | 26 | C7 238, T3 176, T1 121 |
| rules:zero | +0.0999 | 0.0039 | 26 | T3 255, C7 239, M0 62 |
| route:zero | +0.0975 | 0.0039 | 25 | T3 255, C7 181, T1 138 |
| compass:zero | +0.0931 | 0.0039 | 24 | T3 255, C1 99, N1 76 |
| slot:zero | +0.0882 | 0.0038 | 23 | T3 255, C7 203, K3 46 |
| compass:sight | +0.0830 | 0.0037 | 22 | T3 255, N1 76, C1 64 |
| prays:zero | +0.0257 | 0.0022 | 12 | C7 137, T3 26, C8 2 |
| whiskers:zero | +0.0000 | 0.0000 | 0 | - |
| 69-70:zero | +0.0000 | 0.0000 | 0 | - |

The body group (24-31) holds the enemy's compass (27-29) and the constant 1 (31), which is the first layer's other bias and not a sense; the second census takes 24-26 and 30 apart. Whiskers and 69-70 cost nothing, as they must: M0083 was made at 64 senses and widened with zeros, the census's own control. T3, build a base, falls with almost anything taken away: 255 runs of 256 for seven of the groups, the compass masked by sight among them. The anchor's base-building is brittle, not bound to one sense. Masking the compass by sight costs 0.083, nearly all of zeroing it (0.093): M0083 uses the bearing mostly when the enemy is out of sight.

**The second census and the challenger's, the same afternoon** (boburner; both acceptances 24 of 24 again).

| On M0083 (E3, and the body split) | Loss | se |
|---|---|---|
| own speed, armour, gun zeroed (24-26) | 0.216 | 0.005 |
| rays turned 90 deg (turn=3) | 0.104 | 0.004 |
| rays shuffled | 0.075 | 0.004 |
| rays turned 30 deg (turn=1) | 0.064 | 0.003 |
| mirrored (every left-right sense, the turn flipped back) | 0.044 | 0.003 |
| rays 1 s late (stale=10) | 0.038 | 0.003 |
| route 1 s late | 0.030 | 0.002 |
| the enemy shell's nearness zeroed (30) | 0 | 0 |

The prediction written in orrery's report before the test held: the MLP fails a turn and a shuffle (each slot has weights of its own). The mirror is nearly passed: all its lost runs are on B1 (256), so elsewhere M0083 has learned left as right.

| Taken away | M0083 | calber 4348 (NEAR) |
|---|---|---|
| own speed, armour, gun | 0.216 | 0.061 |
| rays | 0.153 | 0.064 |
| memory | 0.183 | 0.042 |
| arcs | 0.102 | 0.124 |
| rules | 0.100 | 0.051 |
| route | 0.098 | 0.064 |
| compass | 0.093 | 0.051 |
| slot | 0.088 | 0.051 |
| compass by sight | 0.083 | 0.044 |
| pillbox rays | 0.026 | 0.027 |
| whiskers | 0 | 0.002 (C7 29 runs) |
| bend, waypoint distance (69-70) | 0 | 0.005 |

N1's answer: the challenger holds C7 in 0.37 of its runs and T3 in 0.79, against M0083's 0.93 and 1.00, and taking NEAR's senses away loses it more C7 runs, not fewer. NEAR's senses are not what costs the floors; N2 should win them back by task weights or a curriculum.

**Still open.** E2 (Paul's moderate ranges, D4: noise sd 0.05-0.3, scale 0.5-1.5, offset +-0.2, a delay of 1-10 steps), asked on calber and whitewolf; sight and NEAR's range need a build flag the bench does not yet vary.

## 170. ATTEND on the card: the anchor expanded plays as itself, 1.37 times the cost, 4 December

Paul, deciding *Where the Tank Looks* ("lets impliment"; D5 "boburner (Recommended)") and then "so. continue. improvements. look at back log. continue coding." The plan's A2 to A6, from orrery's reference `tools/report/attend.py`.

**What changed (crucible, `R_ATTEND=1` builds only; with NAV and NEAR).** `think_attend`: the 71 senses as 23 tokens with their bearings (12 rays, 5 whiskers, 3 arcs, the enemy, the pillbox, the waypoint); one latent of 8 a token, by one matrix a kind; turned by the bearing through the angle-sum rule; four heads, each with a query from the tank's own 11 values, normalised, at a temperature of its own (a gene); an online softmax over the tokens and a cache of 8 moments (the heads' mean read plus the decision, one each 5 steps, turned by age); the tail on all 71 inputs and the heads' 32, so 71+32-48-48-6. ATTEND-plus, 8,298 genes (32.4 KB). Every net such a build reads (a milestone, an import, a migrant, a NEAR state) is expanded as it is read: today's weights where they were, the heads' columns zero, so it answers exactly as before. The learner sits in shared memory (33,192 bytes), its opponent is read from global memory. `--parity-attend FIXTURE OUT` plays orrery's fixture through the card.

**Proved on boburner** (GTX 1070 Ti, through orrery's bench, one job between two segments):

| Test | Result |
|---|---|
| A5: M0083 expanded through the gauntlet, against the training build | 24 of 24 files the same passes, 256 runs each (mean share 0.838) |
| A4: the card's `think_attend` against attend.py | 60 recorded steps, worst difference 1.92e-6 |
| A6: two generations from boburner's own state (pop 2048, eps 256) | play 85.4 s a generation against 62.4 s: 1.37 times |
| Registers (the play kernel) | 128 a thread as before; 2 blocks of 256 an SM (occupancy 25%, as before); spills 2,192 B stored against 1,596; stack 11.9 KB against 9.8 KB |

The forward pass had already been held to attend.py off the card (random genes within 2.05e-6; M0083 expanded over 300 recorded steps, bit for bit today's `think`). This branch is rebased onto the census's: with `CENSUS=0` the source preprocesses to the one tested, but for the host's `--champions` parsing.

**Decided the same afternoon** (Paul, 4 December, D4: "1 to 16, start 4 (Recommended)"; T1: "Start now (Recommended)"). The heads' temperatures start at 4 (`ATTEND_T0`) and breeding holds them to 1..16 (`ATTEND_T_MIN`, `ATTEND_T_MAX`): at 1 a head attends almost evenly, at 16 almost only to its best token. The trial's island is boburner, set in orrery's planner (`crucible.attend`, A7); calber and whitewolf go on with NEAR.
