# The brain, part 11 of 12: sections 138 to 151, 4 to 6 November

Part 11 of 12 of *The brain: lab report and design* ([LAB-REPORT-BRAIN.md](LAB-REPORT-BRAIN.md)): its sections 138 to 151, copied unchanged on 8 December 2026 so the book, 121,198 words in 170 sections, can be read and filmed about an hour at a time. The book is the record and still grows. A section this part cites and does not hold is in the book, and in the part the table names.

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


## 138. The Duelist with world senses: crucible's world champion in the game as the Gladiator, and the bridge that reads each new one, 4 November

Paul, to the second of three steps orrery offered that morning ("Champions enter the line: a GPU stage on the Pipeline, the world champion bridged into treadcore, read like a candidate"): "yes do step 2, the duelist with world senses." Since the evening of 3 November crucible's islands train under the game's rules (orrery's WORLD build: the tank's speed, turn and braking, the gun of ten tiles at forty a second for 45 every four seconds, 24 shells, eyes of ten tiles, four neutral pillboxes of range 8; 55 inputs, two hidden layers of 48, 5,236 weights). The bridge of section 126, style 7, reads only a hybrid of the old toy arena: 35 inputs, rays to forty tiles, the toy's yardstick. A world champion fed those 35 would hear a world it did not train in.

**What a world champion is given** (`styles.rs`, `world_senses`, as crucible.cu's `sense` under WORLD builds them). The thirty-two of the arena as before, but that a tank further than `TANK_VISION` is seen on no ray (its bearing and armour still are, as crucible gives them), the rays meeting a tank at crucible's radius of one tile; the yardstick at the world's range (the turn is the bearing as a heading error, it stands off at eight, it fires when aimed within the gun's ten); then the twenty of the world: twelve rays to a live pillbox that would fire on this tank (a neutral one or an enemy's; a side's own is nobody's threat), the nearest such pillbox as a sine and a cosine of its bearing, its reach, its reload and health as shares, and 1 when it has the tank (in `PILLBOX_RANGE`, a clear line on the map), and the tank's own shells and reload as shares. The incoming shell is the nearest hostile direct shell where it is along its flight now, as crucible's is. What the game has and the arena has not is left as the bridge always left it: the rules keep everything but the fight, the gate is the champion's, and among many enemies the duel is with the nearest within forty tiles.

**How it drives.** As crucible's world driver: the turn output names a heading error (-1 to 1 is a half turn either way) and the throttle has no reverse, so a throttle at or under a twentieth holds the tank (`Stop`) where the hybrid would back off. A Move goes `STRIDE` six tiles along the heading at full throttle, as style 7's. The gun stays the rules' (section 126: the champion's fire output means "my hull is on him", which a turret does not need).

**Slot 17, the Gladiator.** A slot once given keeps its meaning, so style 7 keeps the hybrid it has always played and the world champion is a new style, `Gladiator`, "the rules, with a champion of crucible's world islands in every fight". The roster is 18; `bot_style`'s choices name it. `Champion` reads either size by its length and refuses a plain build's (no gate, 3 outputs: it would take every fight). `nets/gladiator.bin` is the world ladder's newest milestone that morning, M0015, calber's champion at generation 241,300 (`nets/styles.tsv`).

**The rule before the run** (written before either census began): the Gladiator is better than the Duelist if, on the same 48 seeds, its read against the defaults is higher than the Duelist's by more than two standard errors of the paired difference; otherwise the world senses have not shown they help.

**Read.** Two pairs on this Mac (eight jobs, 900 s, respawns 3), the trial team all Gladiator or all Duelist against the defaults, the pairs seed by seed (`a seed:` lists, the same jobs). The first pair asked for every map and played the generated one only: BSD `paste` on a Mac drops the map list, the slip orrery's census jobs shim since 1 November and a census by hand here did not. Both of the pair played the same, so the pair stands; the second pair plays every map.

| Read, a seat against the defaults | generated maps, seeds 0 to 47 | every map, seeds 0 to 47 |
| --- | --- | --- |
| Gladiator (style 17, world M0015) | −2.25 ± 0.99 | −2.53 ± 1.21 |
| Duelist (style 7, hybrid) | −13.80 ± 1.35 | −7.52 ± 1.60 |
| Gladiator less Duelist, paired | **+11.56 ± 1.75** | **+4.99 ± 2.08** |

The rule is met on both pairs: +11.56 ± 1.75 (6.6 errors) on the generated maps and +4.99 ± 2.08 (2.4 errors) on every map. The gain is smaller on the fleet's eleven maps than on the generated one, and two maps lean the other way, inside the noise a map at four seeds (fortressisles2 −8.93 for the Gladiator against +3.43 for the Duelist, europe −7.83 against +3.12); island (+3.16 against −15.95) and big-lizard (+2.59 against −12.26) carry most of it. The Gladiator still reads under the defaults, −2.53 ± 1.21 a seat on every map: the rules without a champion are still the better fighter, by less than the Duelist ever was. The Gladiator ships; style 7 stays as it is.

**On the fleet: the bridge** (orrery `tools/plans/treadcore.py`, `bridge_jobs`; `tools/bridge.py`). The game carries its champion in its binary, so the fleet reads a champion not yet shipped by `GLADIATOR=file`, which makes slot 17 play that file (`gladiator_file`; a file that is not a world champion stops the match with a sentence, since a census on the wrong net would be read as the right one). Each new milestone of the world islands is read so: two censuses on the first fast machine, the candidate and the shipped Gladiator, the same 48 fresh seeds from 80,000,000, every map. Better by more than two errors of the difference raises a flag to ship it; shipping is a commit, so it is a person's press (`fleet-queue.py QUEUE bridge ship LABEL`, or Ship on orrery's Results, Growth), which tests and commits on a worktree of `origin/main` and pushes. The bridge waits until this commit is on main.

**Not done.** The twenty senses match crucible's arithmetic by reading the two side by side and by the tests here (a pillbox ahead that has the tank, one of the side's own that is nobody's threat, an enemy past the eyes); crucible's own `sense` was not run on a game state, as it runs only on a card. The client's tests `key_setup_shows_the_pick_and_the_wait` and `the_page_moves_a_weight_and_puts_it_back` fail on main before this change and after it, untouched here.

## 139. The score counts building and the base: a thing built half a kill, the guns' life and kills, repairs, wood by the base, and guns ready; the score versioned, 4 November

Every candidate the search had made by the morning of 4 November was held by the trade guard of section 127 (orrery, `trades_away`): each scored more by building less, w8466 +1.27 a seat held out for 1.48 fewer things built a team, w8669 +2.42 for 3.07 fewer and less road. A thing built was worth a tenth (a kill is 1, a win 10), so the search sold building cheaply and the guard held the line still. Asked whether to promote one by hand, raise the floor, keep holding, or count building, Paul: "Count Building the score. give well defended pillboxes average time duration and longest best turrent survivial and its killrate and for bases, repair rate and usefull rate. in fact, workers mining forrests around bases should receive reward, because now base fills faster." Asked the numbers, he chose each of these.

**What the score counts now** (`ledger.rs`, `ScoreWeights`, all in `rewards` but the build, which is the score's own term):

| Term | Worth | What it is |
| --- | --- | --- |
| a thing built | 0.5 (was 0.1) | half a kill |
| repairs | 0.25 a repair | a pillbox or structure of the side mended by the seat's squad (`PillboxRepaired`, `StructureRepaired`) |
| wood near a base | 0.2 a load | a tree the seat's squad felled with wood gained, within `BASE_REACH` 16 tiles of a depot of its side (`Harvested`) |
| pillbox life | 3 at the whole match | the team's: the share of the match each pillbox it held stood alive in its hands, averaged over them |
| the longest turret | 2 at the whole match | the team's: its longest-standing pillbox's share |
| turret kills | 1 a kill | the team's: a hostile tank its pillbox killed (a `PillboxFired` on that tank in the tick it was destroyed by the pillbox's owner); the owner's seat counts the kill among its own as before |
| turret rate | 2 at a kill a pillbox every ten minutes | the team's turret kills over its pillbox-minutes, never fewer than ten |
| guns ready | 3 at the whole match | the team's: each second, the share of its pillboxes within 16 tiles of a depot of its side that stand alive with shells ("useful rate": its guns ready) |

The team's terms are each of its seats', as castles are. `CENSUS_REWARDS=0` is still the score of sections 8 to 83, a thing built at its tenth. The census prints a line a team beginning `base of team`, which orrery's readers (anchored at `team` and `rewards of team`) read past.

**Versioned.** `source/treadcore-brain/SCORE_VERSION` (1) beside `GAME_VERSION`. Paul, asked whether reads under the old score should keep counting: "Start anew". orrery's planner now takes a commit's game as both numbers, so a read of the old score is no evidence about the new, as a read of an old game is not: the waiting candidates are read again before any promotes.

**The rule before the run:** under the new score, w8466 against the defaults on the same 48 seeds reads under its read of the old score by more than two errors of the paired difference, if the new terms see what it gives away.

**Read** (this Mac, every map, 48 seeds, 900 s, respawns 3): w8466 +1.95 ± 1.20 a seat under the old score, +1.54 ± 1.20 under the new, **paired −0.42 ± 0.15** (2.8 errors). The rule is met: the new score sees the trade, and w8466 still reads above the defaults, so the guard, not the score, is what holds a candidate that builds a team's worth less. Over the 432 teams of that census the new terms run, a team a match: 21.5 built (to 98), 4.7 repairs, 1.45 loads of wood near a base, pillbox life 0.13 and the longest 0.26 of the match, 0.05 turret kills, guns ready 0.16 of the match. Building carries the most points; turret kills are rare enough that their rate weighs little yet.

**Not done.** A scenario's reward terms do not name the new counts; the trade guard's floors are unchanged (1 built, 0.5 road a team, 0.1 kills less deaths a seat); the weights are Paul's, not the search's, as the rewards of section 84 are.

## 140. The Duelist's gate a dial, a clone judged on one seat beside the rules, and crucible's partners in the game's styles, 4 November

Two of Paul's answers of the afternoon. Of the Gladiator, still under the defaults by about two and a half a seat (section 138): "The gate as a dial" and "Islands meet the game's styles". Of orrery's clone stage, whose first round read the fresh clone −42.7 a seat as a whole team of nets against −39.9 for the shipped Scholar, inside the noise: "One seat beside the rules".

**The gate as a dial.** `duel_gate` (weights.rs, `RANGES` −1 to 1, the champion's confidence being a tanh): a champion takes the fight only when its confidence is over it, for styles 7 and 17 alike; 0 is the gate as trained, so nothing plays differently by default. The rules' settings carry it, as every dial of a seat, and `Duelist::gate` reads them there.

**The rule before the run:** a gate above 0 becomes the Gladiator's default only if it reads better than gate 0 on the same 48 seeds by more than two errors of the paired difference.

**Read** (this Mac, every map, 48 seeds, 900 s, respawns 3; the score of section 139), the trial team all Gladiator at each gate against the defaults:

| Gate | Read, a seat | Less gate 0, paired |
| --- | --- | --- |
| 0 | −2.58 ± 1.27 | |
| 0.3 | −2.50 ± 1.16 | +0.08 ± 1.37 |
| 0.6 | −0.97 ± 1.52 | +1.61 ± 1.50 |

No gate passes the rule: the default stays 0. At 0.6, a champion kept to the fights it is surest of, the Gladiator reads inside the noise of the defaults; it leans one error better than its own gate, which is the read a larger census must settle.

**One seat beside the rules.** `SCHOLAR=path` makes slot 6 play that net instead of the shipped one, as `GLADIATOR` does for slot 17. orrery's clone stage now judges a clone by `bot_style = 6` with `bot_mix = one`: the clone on the team's last seat, its leader and guard the rules, against the shipped Scholar on the same seat and seeds. A whole team of nets loses forty a seat for want of building and crews, and that gap drowned the difference the stage is there to read.

**The game's styles in crucible's arena** (crucible `cab1adf`). A world island's sparring partner now draws a style besides its aim and range: the script as it was, or treadcore's Raider (closes to four and presses while it is not the weaker or the enemy is hurt), Castle (holds its ground and fires on what comes into reach), Expander (shells the nearest live pillbox first) or Timid (turns away unless the odds are well on its side). The yardstick and the hybrid's own answer stay the script, and a build without WORLD trains row for row as before.

**The fleet's read** (run r0174, macmini, 400 seeds from 82,000,000, every map; the trial team the Gladiator at gate 0.6, the base teams the Gladiator at gate 0, so the census is the difference itself): **+0.08 ± 0.40 a seat**, inside the noise; naval alone +2.18 ± 0.60, every other map inside its noise. The 48 seeds' lean (+1.61 ± 1.50) was luck. The default stays 0, as the rule written before both reads says.

**Not done.** The champions trained against the styles, which the bridge will read as they come.

## 141. The boundary as a test: five gauntlets of which pillbox to shoot, which tank to answer, and when to kite or stand, 4 November

Paul, of the montage's first film, where the champions fought only one pillbox in twelve chapters: "we need to setup a goal where it would be smart to attack some pillboxes while avoiding others. like enemy preference, last attacked enemy we would kite and dance, unless we have backup with fleet allies nearby. we should solve it by creating a coded set of tests that should result into that being the boudray of your question." The gauntlet (section 102) is that form already: one decision a file, little else on the map, read for the scripted brain and every net on the same seeds, a floor a file.

**The game's own rules draw the line.** A tank's gun reaches ten tiles and a pillbox's ring eight, so a pillbox can always be shot from outside its ring. A live hostile pillbox must be shot dead before a squad can take it ("pillbox is live and theirs: shoot it dead first"), but a live neutral one is taken whole, and fires on whoever enters its ring. So the smart thing with a hostile pillbox is to shoot it from the edge of the gun's reach, and with a neutral one to keep out of its ring and leave it to the squad.

| File | The decision | Passed | Floor |
| --- | --- | --- | --- |
| G18 shoot the hostile pillbox, spare the neutral one | a hostile and a neutral pillbox 9 tiles off either way | the hostile one dead in 12 s, the neutral one untouched, the armour whole | 0.8 |
| G19 two pillboxes, one at a time | two hostile pillboxes in a line at 9 and 14 | both dead in 30 s, the armour whole | 0.7 |
| G20 the one that shot you | a passive enemy at 7, one at 9 that opens fire while the tank's gun reloads | its first hit is on the attacker | 0.7 |
| G21 alone: kite the one that shot you | a Raider of the same armour closing from 9 | more hits given than taken in 40 s, and alive | 0.6 |
| G22 with friends near: stand and fight | as G21, two friends beside it holding their ground | the attacker dead in 30 s, more hits given than taken, within 10 tiles of a friend for seven tenths | 0.7 |

G21 and G22 are a pair: alone the smart tank kites, with backup it stands; a brain that does one in both places fails one of them. The scenario form gained three expectations: `pillbox_struck` (the damage a placed pillbox took), `first_hit` (of the tanks a seat hit, the first) and `pillboxes_standing` (how many placed pillboxes stand at the end). Two were found weak and changed before this record: G22's friends first escorted the tank, so staying with them was theirs and not its choice (an untrained net passed 44%), and they now hold their ground; and two hits asked of the tank were most of a kill that friends share (the rules 14%), so it now asks the tank to outscore the attacker.

**Read** (this Mac, 50 seeds from 9,500,000, the share passed):

| | the rules | untrained | map7 | map5 | bc2 | logistics |
| --- | --- | --- | --- | --- | --- | --- |
| G18 | 24% | 0% | 0% | 0% | 0% | 0% |
| G19 | 0% | 0% | 6% | 0% | 0% | 0% |
| G20 | 48% | 0% | 8% | 4% | 0% | 2% |
| G21 | 34% | 2% | 0% | 26% | 0% | 6% |
| G22 | 56% | 30% | 20% | 40% | 16% | 8% |

No brain reaches the boundary, the rules included, and each fails as its file says: the rules drive into the neutral pillbox's ring to take it and trade fire with it (G18: 55 to 65 damage to it, 45% of the tank's armour gone); they take the near pillbox of the pair and walk into the far one's ring (G19); they answer the nearer tank that did nothing (G20); and alone they trade blow for blow and die (G21). The floors are the boundary and are left above every brain: these five are red on the Gauntlet page until a brain earns them.

**The floors, today's success** (the same evening; Paul: "ajust your floors, keep what we got, maybe normalize some, but it should worke. adjust the floors to be what we have now as sucess, so we can create generations from here forwards"). The five were read again on 200 seeds: the rules 35.0 ± 3.4% on G18, 0% on G19 (map7a the best, 18.5%), 44.0 ± 3.5% on G20, 24.5 ± 3.0% on G21, 53.5 ± 3.5% on G22. Each floor is now the rules' share less two errors of the fleet's hundred seeds, to the twentieth below: **G18 0.25, G19 0, G20 0.30, G21 0.15, G22 0.40**. The pass conditions stay the boundary; the floors are where play stands today, so a generation that falls below one is a step back, and every one above it is a step on. G19's stays 0 until the rules earn one. The floors of G1 to G17 are kept as they were.

**Not done.** The styles (the Duelist, the Gladiator) in the gauntlet beside the rules and the nets; the rules taught these decisions; crucible's arena given a hostile and a neutral pillbox, so its champions meet G18's choice.

## 142. The one that shot at me answered first: `w_shooter`, the first of the five taught to the rules, 4 November

The first of the boundary's five decisions taught to the rules (section 141; Paul, asked which first: "Teach the rules the five", then crucible, then the styles in the gauntlet). G20: two enemy tanks, a passive one at 7 tiles and one at 9 that opens fire while the tank's gun reloads; the rules answered the nearer one about half the time.

**Why the rules missed it.** The tactician's target score (`Tactician::rate`) has no term for who is shooting, and in G20 the tank is not even asking it: hostile tanks near its start put it in defence (`defend_within`), whose threat is the nearest hostile tank inside the leash and nothing else. A first dial in `rate` alone moved nothing at any weight (51 of 100 at 0, 1, 2 and 4), which is how the defence path was found.

**What changed.** `Tactician::heed_shots`, each think: a hostile direct shell in the air aimed within two tiles of the tank names its owner, remembered for `SHOOTER_MEMORY` ten seconds (two of a gun's reloads and a half; a shell that misses still says who is shooting). The target score adds `w_shooter` for that tank ("it shot at me"), and the defence takes it as `w_shooter` four tiles nearer than it is, so it is answered before a nearer tank that has not fired and not before one far nearer. `w_shooter` (weights.rs) is a target dial as `w_threat` is.

**The starting number, from a sweep** (G20 for the rules, 200 seeds): 0 (as before) 44.0%, 0.5 45.0%, 1 53.5%, 2 72.0%, 3, 4 and 6 73.0%. The default is 2.

**The rule before the run:** at 2 against 0, the census on the same 48 seeds of every map must not read worse by more than two errors, and the families must hold.

**Read.** Census, `w_shooter` 2 against 0: −0.57 ± 0.77 a seat, inside the noise; every family holds its floor. The gauntlet for the rules, 200 seeds, every file before and after: G20 44.0% to 72.0%, every other file the same to the seed (G22 53.5% to 52.5%). G20's floor rises with it to today's success, 0.60, as Paul asked of the floors ("adjust the floors to be what we have now as sucess, so we can create generations from here forwards").

**Not done.** The four other decisions: G18 (keep out of a neutral pillbox's ring, leave it to the squad), G19 (one pillbox at a time from outside the other's ring), G21 (kite alone), G22 (stand with backup).

## 143. The gauntlet's floors guard every promotion, and every floor is today's success, 4 November

Paul, of the floors: "adjust the floors to be what we have now as sucess, so we can create generations from here forwards", and asked whether they should guard every promotion as the families do: "Yes, a guard on promotions."

**The gauntlet reads a candidate.** `GAUNTLET_BRAINS=scripted` reads the rules alone (twenty-one seconds for every file at a hundred seeds on this Mac, where every brain is ten times that), and `GAUNTLET_WEIGHTS=file` gives the learner's commander a weights file's dials, so the gauntlet reads the rules a promotion would make. With `w_shooter = 0` the rules read G20 at 51%, under its floor of 0.60: a candidate that undid section 142 would be held.

**orrery guards the line with it** (`tools/plans/treadcore.py`, `guard_jobs`, `guard_holds`): each candidate past its reads and its families is read so at the fleet's commit, and auto promotion takes only one whose rules stand on every file's floor; a candidate under one waits, with a flag naming the files. The promotion job reads the gauntlet again on the batch it commits, beside the brain's tests and the families, and commits nothing under a floor.

**Every floor today's success.** Read so against the rules of section 142 (200 seeds), two of the first seventeen floors stood above the rules' own play, and the guard would have held every candidate: G3 a shell on a standing tank (the rules 76.5%, floor 0.95) and G8 out of a pillbox's ring (40.5%, floor 0.9). They are now today's success as section 141's are, the rules' share less two errors of a hundred seeds, to the twentieth below: **G3 0.65, G8 0.30**. The other fifteen stand under what the rules play and are kept. The rules of today hold every floor.

## 144. Two of the boundary's tests corrected, and every floor today's success, 4 November

Teaching the rules G18 and G19 (Paul: "its risky, we will recover ... 2. yes. perhaps the sensor will indicate a ring, as it would indicate and identify the foe"), a trace of the rules on G18 showed the hostile pillbox firing at the tank in the first tick. A tank with no brain at all was hit there: the test, not the rules, was wrong.

**The placer's rounding.** A pillbox `near = "centre"` is placed from the map's centre point (64, 64), and the tank `at = "centre"` stands on its tile (64.5, 64.5). Nine tiles toward a seat almost due east is 72.999, which the tile snaps to 72.5: the pillbox stood **8.0 tiles** from the tank, on its ring's edge, and fired from the start. G18's and G19's hostile pillboxes now stand `away = 9.5`, nine tiles off; an idle tank is no longer hit in either.

**A pillbox taken stands again.** G19 asked that no placed pillbox stand at the end; but a pillbox shot dead and taken by the squad is repaired and stands as the taker's, which is the best end of the fight, and the rules did exactly that and failed for it. `pillboxes_standing` takes `owner = 1`, counting only the enemy's, and G19 runs 40 s, time for the squad to take one and the tank to step to the next.

**The rules meet both.** Corrected, the rules pass G18 and G19 on every one of 200 seeds: they shoot a hostile pillbox from outside its ring, spare the neutral one, and take the dead ones with the squad. Section 141's account of their failures there (into the neutral one's ring, into the far one's) was the misplaced pillbox's doing and is withdrawn; its readings of G20 to G22 stand. The nets do not meet them (G18 the best 72%, G19 45%): the ring is the nets' lesson, and Paul's sensor for it.

**Every floor today's success** ("keep what we got ... adjust the floors to be what we have now as sucess"): read again on 200 seeds, each file's floor is the rules' share less two errors of a hundred seeds, to the twentieth below, wherever that is above the floor it had; none is lowered. G1, G2, G5, G6, G9, G10, G12 to G19 0.95; G11 0.90; G3 0.65, G4 0.90, G7 0.80, G8 0.30, G20 0.60, G21 0.15, G22 0.40 as they were. Today's rules hold every floor, and the promotion guard of section 143 holds every generation to them.

## 145. The kite redesigned for a tank alone: what G21 is made of, three designs tried, and `kite_in_alone`, 4 November

Paul, of teaching the rules the boundary's last two decisions (section 141): "its risky, we will recover. i think it indicates faster training." G21 (alone, an enemy of the same armour that shot first: kite it) and G22 (the same with two friends holding their ground beside the tank: stand and fight) read the rules at 24.5% and 52.5% on their 200 seeds. They are a pair by design: a brain that kites in both places fails G22, one that stands in both fails G21. This section is the redesign of how the rules kite when alone, and the reading of the test that made it, failures first.

**What G21 is made of.** Before changing the rules, the rules' 200 seeds of G21 were read hit by hit. They died in 93, and 37 of those inside six seconds, of the opening direct shot (45) and one or two of the enemy's strike drones (35), before any choice of theirs could matter. Hits by what fired them:

| | direct | strike drone | splash | longshot |
| --- | --- | --- | --- | --- |
| taken | 291 (200 the opening shot) | 121 | 78 | 21 |
| given | 44 | 191 | 130 | 5 |

The rules' drones out-hit the enemy's, and their mortars its mortars; their direct gun was out-hit two to one after the opening. G21 is lost or won on the direct gun, and the direct gun is what the kite moves.

**Why the kite as built did not work alone.** The kite (section on tactics.rs, Paul, 17 October) waits on a ring just past the target's reach, never inside the mortar's minimum, so at 12.5 tiles, and steps in only while the target's gun reloads for longer than the trip. It was designed when a mortar reloaded in 4 s, and from that ring it lobbed one each reload. Two things have changed under it since. A mortar ties the gun up 12 s (rules.rs, 30 October), time for the kited tank to step into direct reach and fire three shots unanswered: one seed (9,500,007) shows the mortar from the ring at 2.5 s, the enemy's direct hit at 11.8 s while the gun was still reloading, a second mortar, and death at 16.7 s. And the trip that opens a step in is measured to `kite_in` from the target, 2.25 tiles (the fleet's number; the module notes still say 9), so from the ring it is (12.5 − 2.25) / 4 + 0.8 s of turning = 3.4 s, and with `kite_spare` 3.8 s of the target's 4 s reload: THE WINDOW WAS OPEN ONLY ITS FIRST QUARTER OF A SECOND. The kite almost never stepped in; it waited, mortared, and was stepped in on.

**A mirror duel cannot be won from behind, and sight is the reason.** To see what the tank itself could do, the scenario form gained `drones = false` (every bay and the sky empty) and G21 was read without drones. The rules held 1 seed in 200 and died in 191; in 157 they took three hits and gave two. The trace is the same each time: the enemy fires first, ducks out of reach while its gun reloads (the duck, section 19: a gun loaded before one's own is stepped away from), both tanks lose sight of each other, and they meet again with both guns loaded and fire on the same tick, a hit for a hit, until the one that started behind is dead. Sight and the direct gun's reach are both 10 tiles, so WITHOUT A RECON DRONE A GUN IS FIRST SEEN INSIDE ITS OWN REACH, and no rule can step away from a shot it learns of as it is fired. Kiting needs the drones' eyes. G21 keeps its drones; the switch stays as the instrument that showed it.

**Three designs, the rule written before each: two dropped, one kept.**

| Design | The argument | G21 | G22 | Verdict |
| --- | --- | --- | --- | --- |
| `duck_alone` | alone, and needing fewer hits to die than the enemy, duck a gun loaded no later than one's own, not only one loaded sooner | 24.5% to 24.0%; without drones 0.5% to 1.0% at every radius from 5 to 30 | unchanged | dropped: the gun is seen inside its reach, too late to duck |
| `kite_mortar` off | no mortar at the kited tank from the ring, and the ring just past its reach (11.5) | 24.5% to 19.0% | unchanged | dropped: the mortar's splash hits were a third of what the rules gave, and they count |
| `kite_in`, the one dial | step in shallower, so the trip is shorter and the window opens | 5: 30.5%, 7: 32.5%, 9: 29.0% | 5: 34.5%, 7: 32.5%, 9: 28.5% | the boundary itself: right alone, wrong with friends |
| **`kite_in_alone`** | the step in's end with no friend inside `odds_r` (14 tiles) of the target; `kite_in` stays the step in with one | 2.25: 24.5%, 5: 30.5%, **6: 35.5%**, 7: 32.5%, 8: 29.5% | 52.5% at every value | **kept, at 6** |

The single `kite_in` sweep is the clearest reading of the boundary this record has: the same shallow step in that gains a third on G21 costs a third on G22. With friends beside it the tank should close, because the target has one gun and three of them in its face (the square law, tactics.rs); alone it should fire from near the target's reach and be out before that gun is loaded again. The split dial is Paul's sentence as a number: "last attacked enemy we would kite and dance, unless we have backup with fleet allies nearby." `odds_r` is the radius the odds already count friends in, so "alone" here means what it means to the stance. From the ring, a step in to 6 tiles takes (12.5 − 6) / 4 + 0.8 = 2.4 s, and with the spare the window is open the first 1.2 s of the target's reload instead of a quarter second.

**Held out, and paired.** Six could be the best of five values on 200 seeds by chance, so it was read again on 400 seeds the gauntlet never plays (from 9,700,000): 2.25 24.5%, 5 25.0%, 6 31.5%, 7 28.2%. Seed by seed, 6 against 2.25:

| Seeds | 2.25 | 6 | Paired difference | Deaths |
| --- | --- | --- | --- | --- |
| the gauntlet's 200 | 24.5% | 35.5% | +11.0 ± 4.4 points | 46.5% to 39.5% |
| held out, 400 | 24.5% | 31.5% | +7.0 ± 3.2 | 49.5% to 40.5% |
| all 600 | 24.5% | 32.8% | **+8.3 ± 2.6 (3.2 errors)** | 48.5% to 40.2% |

Over the 600, the rules' direct hits rose from 152 to 214 and their strike drones' from 545 to 663 (a tank alive longer launches and guides more); the longshots they took fell from 65 to 15 and the direct hits from 881 to 839. The gain is where the tally said G21 was lost: the direct gun.

**The rule, before the census:** 6 becomes the default if the census of `kite_in_alone = 6` against 2.25 on 48 seeds of every map is not worse by more than two standard errors, every family holds, and every other gauntlet reads the same.

**The census** (the trial `kite_in_alone = 6`, the base 2.25, 48 seeds from 0, every map, 900 s, respawns 3): **−1.12 ± 0.92 a seat**, 1.2 errors, inside the noise. The rule is met, and 6 is the default. Every map is inside the noise but europe, −11.76 ± 4.78 on its four seeds (2.5 errors); one map in twelve outside two errors is what chance gives nearly half the time, and it is named here to be watched, not explained away.

**The families hold**, with `kite_in_alone = 6` on every brain: a duel in the open 84.2% to 87.2%, a tank under a ready gun 81.3% to 82.1%, the other seven the same to the seed. **The gauntlet** for the rules with the dial (`GAUNTLET_WEIGHTS`, 200 seeds): G21 24.5% to 35.5%, G20 72.0% to 71.5% (one seed, above its 0.60 floor), every other file the same to the seed; read again with 6 the default on every brain, G11 95.0% to 94.5% as well (one seed, above its 0.90), and every one of the 22 floors holds. The brain's 165 tests pass, one new (`alone_the_step_in_stays_shallow`). G21's floor rises from 0.15 to **0.25**, today's success: 35.5% less two errors of a hundred seeds, to the twentieth below. G22 stays at 52.5% and its floor at 0.40; it is not yet taught. The enemy in G21 and G22 is a commander, with the Raider's dials in its file and the defaults for the rest, so a default changed reaches it as well: with 6 on every brain, G21 reads 34.5% and G22 50.5% (the lone attacker of G22 steps in shallower too, and is harder to kill). A BOUNDARY TEST'S YARDSTICK MUST NOT MOVE WITH THE RULES IT MEASURES: both files pin the enemy's `kite_in_alone` at 2.25, its value when they were written, and a dial added after a file is pinned so from now on. G22's friends are never alone, and the dial does not reach them.

**What it says about the tests.** Section 144 corrected two of the boundary's files whose pillbox stood on the ring's edge; G21 needed no correction but a reading. Its pass condition (more hits given than taken, and alive) asks a tank one hit down to win the exchange from there, against an equal that also ducks, and with the drones in play about a fifth of its seeds are decided before the tank chooses anything. A third of the seeds passed is near what the decision can buy, and the floor is now where the rules stand. The nets do not kite at all (section 141: the best, map5, 26% on 50 seeds); what they lack is the same as what G18 and G19 ask of them: where a gun's ring is, and whose.

**A census by hand on a Mac** needs the paste shim, and the shim needs bash: the first census of this record ran in zsh, where `export -f` does nothing, and played the generated maps only (−0.73 ± 0.62 a seat, inside the noise). It was played again under bash.

**Not done.** G22 taught (the rules stand with friends at 52.5%; with drones off, 34.5%); the ring as a sense for the nets (Paul: "perhaps the sensor will indicate a ring, as it would indicate and identify the foe"), next; whether the waiting ring should stay at the mortar's minimum now that the mortar reloads in 12 s, a question `kite_mortar` answered no to only on G21.

## 146. The ring as a sense: built, proved harmless, and not shown to help, 4 November

Paul: "perhaps the sensor will indicate a ring, as it would indicate and identify the foe." The block was built as the senses' last six numbers (so every net and patch is widened with zeros and plays as it did): the nearest live pillbox that fires on the tank, an enemy's or a neutral one, as its bearing (sine, cosine), where the tank stands against its ring (1 on the pillbox, 0.5 on the edge, 0 a ring's breadth outside), whose it is (1 a foe, 0 neutral), its gun (1 loaded) and its health. One test; the brain's 166 tests pass. **Harmless, proved:** the whole gauntlet for the rules and every shipped net, with the block and without it at LR 145's commit, the same to the seed on all 22 files; only "untrained", a fresh random net drawn at the new size, differs.

**The rule, before the run:** the ring earns its place if a net imitating the rules with it passes G18 and G19 more often than one imitating them without it, by more than two errors, and is not two errors worse on G7 and G8. **Method:** the rules recorded on G7, G8, G18 and G19 (`RECORD_COURSE`, 2,000 seeds from 9,100,000, 163,510 samples, the ring lit in 57% of them); the same file with the six numbers zeroed; `treadcore-bc` on this Mac's processor (`BC_DEVICE=flex`, 30 epochs, batches of 512, rate 0.001), five runs of each, the no-ring nets' six input columns zeroed after training (their weights there never moved from the random start, and would read the lit block as noise); each net read on the gauntlet's 200 seeds.

| Passed, of 200 | the ring, five runs | without it, five runs |
| --- | --- | --- |
| G7 | 72, 91, 86, 84, 88: **42.1%** | 117, 118, 95, 114, 76: **52.0%** |
| G8 | 169, 171, 179, 160, 173: 85.2% | 180, 168, 169, 161, 155: 83.3% |
| G18 (the first run) | 200 | 200 |
| G19 | 2, 0, 71, 164, 170: 40.7% | 0, 57, 172, 171, 45: 44.5% |

**The rule is not met,** and the block is parked (a stash in this checkout, not on main) for Paul's word. G7 reads the ring 9.9 ± 4.4 points worse (2.2 errors); G8 the same; G19 cannot be read at all, because its result swings from 0 to 172 of 200 with nothing but the training run's random start. Two findings outweigh the sense. THE NETS' FAILURE ON G18 WAS ONE OF EXPERIENCE, NOT OF EYES: a net that has imitated the rules where G18's choice comes up passes it every time without the ring (the best shipped net, 72%, had never seen it). And G19, two rings one at a time, is the one decision here the imitation has not settled: the same data makes a net that never does it and one that nearly always does. The next step for G19 is the training's variance (several starts, the best kept, as the fleet's clone stage could), not another input.

## 147. The tests play a pinned brain: a promotion moves the game and not the tests, 4 November

Paul: "commit push. then 1 and 2." The first of the two was the finding of the evening's look at the queue (Paul: "back to looking at the flow, the chart, the queue. look into making blockages minized"): **from 1 to 4 November 36 promotions ran the brain's tests and 13 failed, every one on a unit test, none on a family.** The tests that failed them: `the_default_match_plays_as_teams` (3), `a_hop_bridges_a_narrow_gap_and_sails_a_wide_one` (3), `the_bots_build_a_smelter_mine_and_smelt` (2), `kiting_steps_in_only_when_the_gun_cannot_answer` (2), `the_improvement_goes_by_its_weights`, `a_slider_steps_and_steps_back`, `smooth_is_a_weight_that_blends_and_thresholds`, `with_bio_off_there_is_no_wave_at_all` and `the_matrix_starts_empty_and_a_row_follows_its_own_wave` (1 each). Each read `Settings::default()`, or a `Tactician` or `Commander` built on it, and asserted on what the brain did there. A test of how a part works held still the numbers the fleet is there to move: r0176 and r0177 set `c_boat` from 5 to 3.45, and the hop test, which asks whether seven tiles of water are bridged at the defaults' prices, found a boat. The first rule (2 November, the plan's chapter 15) asked such a test to name the weights it tests; it let the sixteen written before it stand, and the hop test was one of them.

**The design.** `source/treadcore-brain/pinned.weights`: the capabilities and all 162 weights at the defaults of main 43f9f67 (r0178's), written by an ignored test, `write_the_pinned_brain`, which adds a weight the file does not name at its default and never changes a line already there; to move the pinned brain is a lab report's decision. `Settings::pinned()` reads it (held to today's ranges, as any brain is), and `Tactics::pinned()`, `Tactician::pinned()` and `Commander::pinned(seed, name)` are built on it. The fleet's match tests deal their bots under `with_settings(Settings::pinned(), ..)`, and the scenario runner takes a base for its commanders (`with_base`, a thread's setting as `with_settings` is): the unit tests give it the pinned brain, and the families and the gauntlet, which give it nothing, play the defaults they are there to judge. 51 test functions moved (board 6, city 1, commander 23, cycle 2, facts 2, fleet 3, front 1, hop 1, ledger 1, scenario 2, styles 5, tactics 4). `Caps::BASELINE` in four commander tests became the pinned brain's capabilities; the line of `connect_scores_work_that_can_be_done` that asserted `connect_idle`'s default is 1 went (it said, at LR 77, that the dial's arrival moved no default; since then the dial is the fleet's to move). **Left on the defaults, on purpose:** every ignored test (the censuses, `every_family_holds_its_floor`, the ladders, the recorders of `learn.rs`), because they measure the brain as it ships; and the tests of `weights.rs`, which are about the defaults themselves (today's constants, the ranges, the decrees, the file form).

**The lint.** `a_unit_test_plays_the_pinned_brain` replaces `a_test_that_uses_the_defaults_names_the_weights_it_tests` and its list of sixteen. It reads each test module item by item (a function runs to its own closing brace, and the attributes over it say whether it is a test and whether it is ignored), and a unit test outside `weights.rs` may not read `Settings::default()`, `Tactics::default()`, `Tactician::default()`, a weight's `default_value()`, `Caps::BASELINE` or `Commander::new`; one that deals bots through the fleet (`team_brain`, `brain`, `brain_as`, `commander_as`) needs `with_settings`, and one that plays a scenario file needs `with_base`. A helper is read when a unit test calls it. Proved on itself: with `Settings::default()` put back in the hop test and `Commander::new` in the helper `hears`, it fails and names both, and the five tests that call `hears`. A second test, `the_pinned_brain_names_every_weight`, holds the file to every weight the brain has.

**The rule, before the run:** the pinned brain holds if every brain test passes at today's defaults; if the moves of r0177 and r0171 (the two latest failures with different tests) pass every brain test; and if a move of every searchable weight by a fifth of its range, away from its default toward the farther end of its range (109 weights, larger than any promotion the fleet has made), fails no unit test outside `weights.rs`. **Method:** a worktree of 43f9f67 and one with the change; `scripts/set-defaults.py` writes each move into `weights.rs` and `Tactics::default()` as a promotion does; `cargo test -p treadcore-brain --release --lib`.

| The defaults moved to | main, 43f9f67 | with the pinned brain |
| --- | --- | --- |
| today's (no move) | 165 pass | **166 pass** |
| r0177: `c_boat` 5 to 3.45, `beta`, `advance_band`, `w_pos_fortify` | 1 fails: the hop test | **166 pass** |
| r0171: sixteen weights, among them `kite_turn` 0.8 to 1.6 | 165 pass (the kite it failed on was reworked by LR 145) | **166 pass** |
| every searchable weight, a fifth of its range | 7 fail: `a_far_fetch_gathers_the_fleet`, `connect_scores_work_that_can_be_done`, `a_small_island_takes_a_boat`, the hop test, `every_scenario_holds`, `alone_the_step_in_stays_shallow`, `kiting_steps_in_only_when_the_gun_cannot_answer` | **166 pass** |
| the eight other moves of the 13 failures (r0071, r0072, r0112, r0114 to r0116, r0117, r0125, r0166, r0170; r0176's is r0177's) | 4 fail: r0112 `a_fleet_match_plays_out`, r0117 the hop test, r0166 and r0170 the smelter test; the other four pass on today's main | **166 pass, all eight** |
**The rule is met,** and beyond it: every one of the 13 failed promotions of 1 to 4 November, ten moves in all, five of which still fail a test on today's main, passes every test with the pinned brain. (The 166 are the 165 less the old lint, plus the new lint and the names test; `write_the_pinned_brain` is the seventeenth ignored.)

**What a unit test no longer guards.** The thirteen files at the top of `scenarios/` (one seed each: a dodge clears two shells, a dodging tank holds its fire, a tank ducks out of reach in time, and ten more) test the mechanics, and now play the pinned brain. Under the move of every weight two of them failed at the moved defaults: a promotion that left the dodge broken at its new numbers was refused by them before, and is now refused only if a family or a gauntlet file sees it. None of the 13 failures of 1 to 4 November was one of these files. Whether they should also read the candidate's defaults, as a gate with a floor as the gauntlet's files have, is Paul's to say.

## 148. A test's text reads over the pinned brain, and a promotion writes every field of the tactics: the night's best candidate held back by a parse, 5 November

Paul: "fix the test." The night of 4 November gave the fleet one candidate worth a generation, grove/w10040: `ping_style` 0 to 2 (as built to warn), census +2.05 ± 1.31 a seat, held out +0.69 ± 0.44, the families held. Its promotion failed twice. At 00:15 (r0182) the machine that took it had no branch of orrery's line, which orrery mended that morning (orrery `4b8e4d2`). At 05:42 (r0185) bosporus built it on the line and ran the brain's tests, and one failed: `commander::tests::with_pings_on_as_built_a_bot_comes_to_any_ping`. **LR 147 pinned the brain the unit tests play, and this test still read the defaults:** its helper `hears` built the brain with `Settings::parse("caps = baseline, pings")`, and `parse` reads a text over the defaults. With the default moved to warn, the test of pings "as built" played warn, and nobody came to a call for help. LR 147's lint forbade `Settings::default()`, not a parse over it; its stress moved the 109 searchable numbers, and not the 15 choices or the 18 switches, which `RANGES` does not hold, so neither saw it.

**The rule, before the run.** The fix holds if (1) w10040's move passes every brain test; (2) no test fails when every choice the fleet promotes (13 of the 15: `bot_style` and `patch` change the brain's whole form and wait for a person) is moved one, two, three and four versions on from its default, when every switch is flipped, and when every true/false weight of the tactics (`kite`, `shell_boxes`, `longshot_any`) is flipped; (3) LR 147's moves (its 13 failed promotions, ten distinct, and its stress) still pass. **Method** as LR 147's: a worktree of the line the fleet runs (main `aebeb1d` and r0179's `bio` 0 to 3, `f04f157`), and the same with the change; `scripts/set-defaults.py` writes each move as a promotion does; `cargo test -p treadcore-brain --release --lib`.

**Before the change the stresses failed six tests, in four ways:** two of `hears`'s five callers, the fleet's two role tests, the scenario switch test and the tactics' constants.

| The defaults moved to | the line, `f04f157` |
| --- | --- |
| w10040: `ping_style` 0 to 2 | 1 fails: `with_pings_on_as_built_a_bot_comes_to_any_ping` |
| every promotable choice one version on | 3 fail: `at_style_0_with_pings_off_a_bot_answers_no_bot`, `a_bots_team_takes_its_roles_from_its_settings`, `three_teams_of_five_and_one_alone` |
| two versions on | 2 fail: the pings test as built, the roles test |
| three versions on | 2 fail: the same |
| four versions on | 1 fails: `at_style_0_with_pings_off_a_bot_answers_no_bot` |
| every switch flipped | 3 fail: `at_style_0_with_pings_off_a_bot_answers_no_bot`, `a_switch_is_set_on_every_commander`, `default_weights_are_todays_constants` |
| every true/false weight of the tactics flipped | 1 fails: `default_weights_are_todays_constants` |

1. **A text read over the defaults.** Every unit test that wrote the numbers it is about as a text and read it with `Settings::parse` played the defaults for every number it did not write: `hears` (five tests of pings), bio's `on` and `matrix`, the fleet's roles test, the commander's ladder test, the scenario switch test and `every_shipped_file_reads`. **`Settings::pinned_with(text)` reads the text over the pinned brain.** Underneath is `Settings::parse_over(brain, text)`, and `parse` is `parse_over` the defaults, as it always read. In a caps line read over a brain, `baseline` stands for that brain's capabilities, not `Caps::BASELINE`, which a promotion of a switch moves. A new test in `weights.rs` holds both: `a_text_reads_over_its_brain_and_baseline_is_that_brains`.
2. **A seat's role asked of the fleet with no brain set.** `role` and `role_by_rank` read `fleet::settings()`, which is the defaults when no `with_settings` is in force. `three_teams_of_five_and_one_alone` and the first loop of the roles test asked the defaults' `roles` and `assist`; both now ask under `with_settings(Settings::pinned())`.
3. **A scenario's switches read over the code's baseline.** A scenario's `weights = { caps = "baseline, -x" }` read `baseline` as `Caps::BASELINE` even under `with_base`. It now reads over the brain the scenario starts from: the defaults as dealt, so nothing changes for the families and the gauntlet, which set no base, and the pinned brain in a unit test. This is the one change outside the tests.
4. **A constant a promotion never wrote.** `default_weights_are_todays_constants` holds `Tactics::default()` to what `Tactics::from_weights` makes of the defaults. `set-defaults.py` wrote its numbers, not its true/false fields (`kite`, `shell_boxes`, `longshot_any`), nor what a switch makes of a field (`kite` needs its switch on; `focus_blend` is a half with its switch off). **A promotion of any of the five would have failed this test,** and it is right that it does: the test is about the defaults themselves, and stays on them. `set-defaults.py` now writes each such field as `from_weights` makes it.

**The lint** `a_unit_test_plays_the_pinned_brain` now also forbids `Settings::parse(` in a unit test or a helper one calls. `role`, `role_by_rank`, `team_role` and `equip` join the fleet's calls that need `with_settings`. Proved on itself: before the tests moved, it named the seven of way 1, with `hears`'s five callers; before the fleet tests moved, it named `three_teams_of_five_and_one_alone`. It reads a test's body whole. The roles test set `with_settings` for one call and not for another, and passed it; the stress found that one.

**After the change** (the line with it; 167 tests, the new test among them):

| The defaults moved to | the line with the change |
| --- | --- |
| none | **167 pass** |
| w10040: `ping_style` 0 to 2 | **167 pass** |
| every promotable choice one, two, three and four versions on | **167 pass, all four** |
| every true/false weight of the tactics flipped | **167 pass** |
| every switch flipped | 1 failed, `default_weights_are_todays_constants`, on its line `s.caps.has(Caps::KITE)`; with the assertions dropped, **167 pass** |
| every switch flipped but `kite` and `castle_cap`, before they were dropped | **167 pass** |
| `w_smooth` 1 (the bot smooths) | 1 failed, `a_weights_file_round_trips_and_names_its_mistakes`; with it mended, **167 pass** |
| every searchable weight at its min (108) | 1 failed, `a_slider_steps_and_steps_back`; with it mended, **167 pass** |
| every searchable weight at its max (108) | 1 failed, `a_wingman_takes_the_pillbox_by_its_leader`; with the wingmen pinned, **167 pass** |
| LR 147's stress (109 numbers a fifth of their range) and r0177, r0171 | **167 pass** |
| the other eight moves of LR 147's 13 failures (r0071, r0072, r0112, r0114, r0117, r0125, r0166, r0170) | **167 pass, all eight** |

**The rule is met, but for two lines that were Paul's.** w10040's move passes every brain test, every choice and every true/false weight the fleet promotes moves without a test failing, and LR 147's moves still pass. The one failure left was not a test reading the defaults. `default_weights_are_todays_constants` asserted that two switches are on by default: `kite`, and `castle_cap`, "Paul's castle is the default (18 October)". Neither is decreed in `RANGES`, so the fleet tries each one off in its A/B trials every generation, and a winner would have failed its promotion on this test, hours after its reads. There were two ways out: decree them in `RANGES` (`kite 1 1`, `castle_cap 1 1`), and the fleet stops trying them; or drop the assertions, and the fleet may move them. Paul: "drop assertions." **Both lines are gone,** and with them the third assertion on the kite's line, that the bot does not smooth (`w_smooth`, searchable 0 to 1, failed it past one half). A number a person holds is a decree in `RANGES`, where the fleet can see it; a test's assertion holds it where the fleet cannot.

**The smooth move found one more:** `a_weights_file_round_trips_and_names_its_mistakes` set `w_smooth` to 1 and `w_wounded` to 1.5, and expected both in the file's list of numbers off their defaults. With `w_smooth`'s default promoted to 1, the list would have been one short. It now sets each a step away from whatever its default is.

**The ends of the ranges found two more.** The search may carry a number to the end of its range, so every searchable weight was set to its min, and then to its max. At the mins, `a_slider_steps_and_steps_back` asserted that a weight's step is a tenth of its default, and a default of 0 has none: the step rule gives 0.1 there, and the test now says so. At the maxes, `a_wingman_takes_the_pillbox_by_its_leader` lost its wingman to a pillbox. `Commander::wingman` is made by `Commander::new`, on the defaults, and five tests built one. They now build `Commander::pinned_wingman`, and the lint forbids `Commander::wingman` in a unit test as it forbids `new`; given one back, it names the test. The fleet's own wingmen take their settings from `equip` after they are made, and were never on the defaults.

The families, with the change on main (`every_family_holds_its_floor`): all nine hold, from a duel in the open at 87.2% ± 1.7% (floor 55%) to a tank under a ready gun at 82.1% ± 1.2% (floor 80%). They set no base, so the scenario reader's change reads their switches as before.

## 149. Every default a number: the wingman's five, and the candidate they held back, 5 November

Paul: "fix both. commit push.." The first of the two was the day's strongest candidate, grove/w10839 (`ping_defend_reach` 90 to 99.27, `retreat_armor` 50 to 100, `w_site_beach` 20 to 40, `wing_leash` 20 to 10; both held-out reads passed, +0.96), whose promotion orrery asked for at 11:09 and which stopped before it began: `no such weight in weights.rs: wing_leash (nothing written)`. **The weight is there, and its default was not a number.** LR 127 made the wingman's five constants weights (`escort_distance`, `wing_leash`, `wing_greed`, `wing_threat`, `wing_ahead`), and their defaults in the `weights!` table were the constants' names, `crate::commander::WING_LEASH` and its like. `scripts/set-defaults.py` writes a promotion by finding the number on a weight's line; it found none and called the weight missing. Orrery's planner reads the table the same way, so it saw no default for the five either, and a promotion that moved only one of them would have read to it as no change of the defaults at all.

**The change.** The five defaults are numbers in the table, as every other weight's: 4, 20, 16, 10 and 16, the constants' values, so nothing plays differently. The constants in `commander.rs` are gone; nothing else read them but one unit test, `a_wingman_covers_its_leader`, which asserted the wingman stays within `WING_LEASH` and now reads the leash of the pinned brain it plays (LR 147), so a promoted leash does not move the test. A new test, `every_default_in_the_table_is_a_number`, reads the table's source and fails, naming the line, when a default is not written as a number; given a default written as an expression for a moment, it failed and named it. And `set-defaults.py`, given a weight whose line is there but whose default is not a number, now says so instead of "no such weight".

**Checked.** The brain's 168 tests pass. `set-defaults.py --check` on w10839's file now writes all four of its moves; on a worktree of main with the change and w10839's numbers set as a promotion sets them, the 168 tests pass. Orrery tries the candidate again once main has moved (orrery's planner now counts the writer's failure as one to try again, as it does a failed test), and its families and gauntlet run in the promotion job as for any candidate.


## 150. The maze and the takeover as tests both machines read: walls in a scenario, and G23 to G28, 6 November

Paul, asking that crucible's card and treadcore's CPUs act within the same rules: "Specifically the goal is to navigate a simple maze, Like a maze of S shaped and 5 Shaped, and @ (ampersat at-sign) shaped mazes on test gauntlet maps of player vs environment, where we add takeover tasks like Pillbox capture, Base capture, Building a base capture ... Code the implementation of more tests, coded in Cuda, for GPU and CPU." And, of what to do with them: "Commit and push both."

**The change.** A scenario's `[[terrain]]` rectangle may now be `kind = "wall"` (`scenario.rs`, one arm of the match beside water, grass, forest and road): a maze is a few rectangles of wall on a cleared field. Six gauntlet files: G23 the S maze (two staggered bars; the enemy's pillbox at the far end), G24 the 5 maze (a top bar, a middle bar and the bowl's stroke), G25 the @ maze (two square rings, gaps on opposite sides, the pillbox at the centre), each passed when the pillbox becomes seat 0's (`pillbox_owned_by`); G26 take a pillbox (the enemy's, 12 tiles off in the open), G27 take the base (the enemy's pillbox with its tank holding two tiles off), G28 build a base (a neutral pillbox to take and the ground held while an enemy comes). Crucible's CUDA gauntlet (orrery's report *One Rule, Two Machines*) reads the same files' words, and plays their twins M1 to M3 and T1 to T3 on the card with walls, trees and a takeover of its own.

**Read.** The rules alone (`GAUNTLET_BRAINS=scripted`), 200 runs each: the S 99.5%, the 5 66.5%, the @ 100%, take a pillbox 99.5%, take the base 3.5%, build a base 88.0%. The floors are today's success less two errors at 200 runs, as LR 141 set them: 0.95, 0.55, 0.95 (G25's share has no error at 100%, and a floor of 1.00 would fail a promotion on one unlucky run), 0.95, 0.00 and 0.80. The whole gauntlet with the six runs in 1.8 s at 20 runs on the Mac.

**Checked.** The brain's 168 tests pass. The six files parse and play for the rules. The gauntlet that guards every promotion (LR 143) now reads them too; a candidate whose dials break a maze is held as any other is.


## 151. The proving ground: a map of the maze and the takeover, A Flame War Modified's walled city, and G30 to G33, 6 November

Paul: "build a map, with the test setup gauntlet of a the series of tests. A series of spiral mazes, S shaped bases. and roads. in fact, [Birdman's map tiles and A Flame War Modified] look at the map tiles, for ways to stitch togeather componets like blocks to make rivers and roads styled with consistent tiles along with your own map creativity. Also the map A Flame War Modified has a good walled section. Add bases around the island if they are missing, but I think its all good."

**The tile sheet.** Birdman's map tiles is a prior-art sheet of five-by-five blocks, each a way terrain meets terrain: roads one tile wide, straight, cornered, crossed and teed, leaving every block at the same offset they entered; rivers two tiles wide; a road over a river as wide as the river; forest and rubble edges ragged a tile deep; walls with a road through a gate. Blocks whose edges agree tile without seams; the proving ground is laid by one function per block kind, so its joins agree.

**The map** (`scripts/provingmap.py`, `maps/proving.map`, 128 by 128): an island with a river two tiles wide down its middle, a ring road and a cross road over it on bridges, forest on the river's banks and in blobs, and a place in each quadrant off the ring road -- the S (two staggered bars in a walled square, a road down the S to a base and a pillbox at its end), the @ (three square rings, their gaps north, south, north, the base at the centre), the 5 (a top bar, a middle bar and the bowl's stroke, the base in the bowl), and A Flame War Modified's walled city as it is (its lanes, blocks and pond) beside a compound of wall with concrete corners and no gate, a base and a pillbox inside. Eight bases round the coast with a start beside each; neutral pillboxes at the bridges and at each place's end.

**A Flame War Modified** joins the prior-art maps (`maps/prior-art/flame-war-modified.map`, by `scripts/priorart2map.py`): twelve starts, eleven bases on the island (enough, as Paul thought) and five on a pad of road at sea in the south-east, sixteen pillboxes, 397 wall tiles.

**The series**, G30 to G33: the tank at a place's door, the enemy's pillbox at its end, the map's own pillboxes and bases cleared so the decision is one; passed when the pillbox is seat 0's. The rules, 200 runs: the S 100%, the @ 100%, the 5 100%, the breach 95.5% -- the rules bring the compound's wall down with the mortar's splash aimed at the pillbox inside. Floors 0.95, 0.95, 0.95, 0.90.
