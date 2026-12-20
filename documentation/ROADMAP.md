# Roadmap

Where treadcore is going, set out as goals. Each goal says what the
game should be when it is met, what already meets it, and the steps
still between here and there; each step says what it changes, what it
must not change, and how it is proven. The constraint under all of it
is unchanged: the simulation stays headless and deterministic, and
every layer above it drives it through `step` and `observe`.

Rewritten 18 October 2026. Steps 0 to 11 as they ran, with every proof
and finding, are kept word for word in `archive/ROADMAP-STEPS-0-11.md`; the
journal and the changelog cite those step numbers, and they keep their
meaning. The brain work of goal 4 is designed in `LAB-REPORT-BRAIN.md`,
and in the shared document it was drafted in,
[Treadcore: Status Update & Brain AI Lab Report](https://claude.ai/code/artifact/97f399bf-9abe-4094-a060-6a9666f273bd);
section numbers below (LR 5, LR 6.2) are that report's.

Each check-in with Paul has an IEEE-form report in `checkins/`: the
prompts word for word, the decisions they caused, the methods and the
results (CI-001: each switch alone, the posture, a review of the
brain). `BRAIN-MAP.md` indexes every function of the brain
(`make brainmap`).

What is archived and what is current: `archive/README.md`. The brain's
methods, old and new, are registered in `archive/BRAIN-METHODS.md`:
archived (replaced as the default, most still one switch away),
current with an improved challenger still off, and shown impossible.

| Goal | What it means | State |
| --- | --- | --- |
| 1. One world, many machines | playable, editable, networked, programmable: the prior art's idea on today's network | met (steps 0 to 9) |
| 2. The battlefield the war made | indirect fire, drones over every tank, industry under drones | met (step 10) |
| 3. Command, not only driving | goal modes, fleets, castles, pillboxes that move, a coordination screen | half met (step 11) |
| 4. Bots that think as a team | one tunable decision pattern on shared memory, cheap enough to run sixteen | being finished: every part on by default since 20 October (LR 55, Paul's rule of LR 54), -0.85 +/- 0.59 against the parts off; new parts land on; tuning once the features are in |
| 5. Longer, truer matches | real numbers, upgrades, towns that see, matches past sixteen minutes | open (11f, 11g, 11j) |
| 6. In players' hands | packages, a release, two real routers | waiting (Actions paused since 13 October) |


## Goal 1. One world, many machines (met)

A world that is at once playable, editable, networked and
programmable, as the prior art's was, without its ring: a
deterministic simulation (step 1, the replay; step 2, the world hash),
sixteen seats (0b), the Pillboys (3) and what they build (6c), maps
and their editor (5), teams, alliances and proposals (6, 6b), the
defender brain (6d), prediction (4), play across the Internet (7), the
headless server (8), sound, art and packages (9).

Still open from it: 7's and 8's proof across two real routers and two
machines, and a listening session for the sound.


## Goal 2. The battlefield the war made (met)

The tank as artillery with a drone crew: indirect fire, the bubble,
recon, strike and longshot drones, jammers, the works and industry
under drones (step 10, 10a to 10k). Met on 14 October; balance
continues through goal 5.


## Goal 3. Command, not only driving (half met)

A person commands a tank as well as drives it, allies are a fleet, and
the map grows walled bases with gates under guard towers.

Met: 11a goal modes (the Commander), 11b castles, 11h pillboxes that
move, turrets, defend base and the Auto ladder; and on 17 October,
rotation, the yard, boats, bridges and island hops, fleet commanders
with Lanchester odds, down and revived (wire version 16).

Steps left:

- [~] 11c the coordination screen. Not yet: allies' goals, which are
  not in the Observation. Goal 4's team board (12e) gives them a home.
- [~] 11d pings and fleet orders. Pings, dodging, kiting and the
  leader's ping as the fleet's order shipped on 17 October
  (CHANGELOG); left: orders from the coordination screen.
- [ ] 11e shared drones and transfers; a starved plan asks its rangers
  for material (journal 0036). 12f's job board carries the transfer.
- [ ] 11i build patterns over an area, declared by ping; the fleet's
  build list. 12f's base cycle is the bots' half of it.


## Goal 4. Bots that think as a team (step 12, the prototype built)

Bots that decide together, on one picture of the map, by one weighted
pattern a person can read, switch off in parts and tune with sliders;
that hold to a decision until it is confirmed, except to dodge or
retreat; that build economies, roads, forts and front lines; and that
cost little enough for sixteen at 4x game speed. The case for it is
`LAB-REPORT-BRAIN.md`. In short (LR 2, archived as the baseline): the
brain of 17 October was a stack of first-match ladders with 22
weights, all in combat; each tank decided alone on a full copy of the
world twenty times a second; the team shared nothing but one-tick
events. By the evening of 18 October the improved prototype (LR 20)
has every number as a named weight with a slider, 16 switches, a team
board, a crossing cache, a ledger, a fair census and a tuner; its new
behaviours are built and proven, and wait for the census to promote
them.

Rules for every part of step 12:

- Each part lands behind a bit of `Caps` or a weight, so it can be
  blended or switched off. Until 20 October a part stayed off until its
  census said on. Since then (Paul, 20 October: "keep all the new
  behavior. keep adding. we need to finish writing the brain. but
  ofcourse it still must work. even if slightly less. We will continue
  to adjsut scalars after all features are added. but we need to add
  them wile finding a sensible starting numbers") a part lands **on**,
  its numbers started where a scenario family or a short sweep puts
  them, and the census is the guard that the whole brain still works,
  at a small cost at most. Tuning the scalars follows once the
  features are in. The old method stays one switch away.
- *Must not change:* the sim's rules, the wire (version 16), the
  replay. The brain is above `observe`; where 12b touches `observe`
  itself, the world hash and every sim test must be unchanged.
- A part becomes the default only by beating the baseline over the
  fixed census (the ignored `quad_census`, `three_fleets_build`, the
  fleet match over seven seeds), as rotation was promoted on kills 249
  to 260, or by Paul's choice, as `castle_cap` was (18 October). The
  census puts every team in the trial seat on every seed (LR 14), since
  a trial team in one seat drew the better starts (LR 12: 12.66 against
  6.44 with every team the same); a fair null run reads exactly even.
- `make test` green at every commit.
- Every either/or is a scalar (Paul, 18 October: "should it x or y, we
  choose a scalar of how much x, and how much y is weighted"). Where a
  design question asks "x or y", the answer is a weight in `Settings`
  that blends them, its default the choice made today, and the ledger
  and the tuner (12g) say where it should sit. A question that cannot
  be blended (a count, a yes or no) is a weight rounded or thresholded,
  said so in its doc line.

### 12a. Measure (LR 5, "Measure first")

*Change:* `treadcore-brain::meter`: per-layer counters (thinks, Moves
issued, A* routes asked for, crossing searches, plan clones) gathered
by every brain and printed by the census tests; a microseconds-per-bot
figure from `std::time::Instant` in the ignored census only, never in
a test that asserts. *Proof:* the baseline census written into the
journal before 12b lands, and again after each part.

### 12b. Memory (LR 5; findings L2, L3, L4, L6)

*Change:*
- `MapFacts`: islands labelled once per map (a flood fill, `u16` per
  tile), area, forest count and shore length per island, refreshed
  when trees fall; the crossing cache keyed by from-tile and to-tile,
  failures included, so `Map::crossing` is asked once per pair a minute
  instead of four times a second.
- The plan answers `turret_slot` and `yard_left` without a clone.
- Given-up lists (`given_up`, `depots_given_up`, `revive_failed`,
  Hop's `bad_*` and `no_bridge`, the fleet's `fails`) expire, so a
  target is retried after a while: `brain::memory::Forget<T>`, a small
  ring with expiry ticks.
- The Tactician's reasons and the ladder's `why` built only when the
  screen asks (`Brain::status`), not every think.
- Later in the step: the Observation shared per team per tick instead
  of copied per bot (the one change that touches the sim; the hash
  must not move).

*Proof:* the counters of 12a fall (crossing searches per minute, plan
clones to zero); every existing brain test passes unchanged; the
census reads the same within noise.

### 12c. Weights and Caps (LR 4)

*Change:* `brain::weights`: `Weights`, a flat `[f32; N]` named by a
`W` enum, with defaults equal to today's constants; `Caps`, a `u64` of
capability bits; response curves (linear, quadratic, logistic) with
their parameters in `Weights`; the geometric-mean scorer with the
commitment bonus. `Tactics` reads its 22 weights from `Weights`.
Loaded from a TOML file (`--weights FILE`), shown and set from the
coordination screen. *Must not change:* behaviour, at the defaults.
*Proof:* `default_weights_are_todays_constants`; the census at the
defaults equal to 12b's.

### 12d. Intent and smoothing (LR 7)

*Change:* `brain::intent`: the held intent replayed between thinks;
desire vectors for the move and the advance (alpha 0.4, beta 0.3);
confirmation with hysteresis (beat by h = 0.15 for n = 2 thinks, 3 for
a turret target; commitment m = 0.1); the survival bypass for dodge
and retreat; one resupply threshold for the Commander and its
doctrine. *Proof:* `a_challenger_needs_two_thinks`,
`a_dodge_skips_confirmation`, `the_turret_holds_between_equal_targets`;
Moves issued per minute down in the census, kills not down.

### 12e. The team board and the team brain (LR 5, LR 9)

*Change:* `brain::board::TeamBoard`, one per team, rebuilt at 1 Hz:
16 x 16 sector grids (influence, territory, forest left, supply
distance), a job board of persistent jobs (replacing the one-tick
`Requested` as the record; the event stays as the signal), the
defence-point roster, allies' goals for 11c. Postures (Economy,
Fortify, Connect, Expand, Defend) scored at the team level; rotation
across the team (swap a hurt tank at a hot point for a fresh one at a
cold point when the gap is over 0.3). *Proof:* `the_front_is_where_
influence_crosses_zero`, `a_hurt_tank_swaps_out`, a missed `Requested`
event no longer loses its job.

### 12f. Behaviours (LR 6)

*Change:*
- 12f1 the base cycle: fill, one item, one improvement, connect by
  road, escort a pillbox home along it (LR 6.1).
- 12f2 islands: a small island's base site penalised by its forest
  and area; crossings priced, `C_bridge(L) = L (1 + s) + k (L - 6)^2`
  against `C_boat = 5 (1 + s) + 3`; bridges of 6 or fewer preferred,
  20 the cap; part-laid bridges finished as board jobs (LR 6.2).
- 12f3 column on a bridge: the leader straight at full speed, slots in
  file two tiles apart, the wedge back two tiles past the end (LR 6.3).

*Proof:* `a_small_island_takes_a_boat`, `a_short_gap_takes_a_bridge`,
`a_fleet_crosses_a_bridge_in_file`, `a_full_tank_gives_the_base_an_
item`, `a_road_reaches_the_next_base`; the census: bridges finished
over started up, starved-seconds down.

### 12g. The ledger and the tuner (LR 8)

*Change:* every match writes one JSON line per seat to
`reports/ledger/`: the genome (weights, caps, seed, role, parent) and
the result (won, kills, deaths, revives, territory-seconds, items
built, road tiles, bridges finished and started, pillboxes hauled,
time to the first castle, starved-seconds). `scripts/tune.sh`: a
(1 + lambda) evolution strategy over the census on fixed seeds, a
hall of fame of 16 per role rated by TrueSkill's mu - 3 sigma, the
promotion rule above. Role sets are genomes too, so the fair fleet
start (seat 0's team won five of seven, journal 0036) is measured.
*Proof:* a ledger line reproduces its match from the replay; one
tuning generation runs by hand.

### 12h. The answers as scalars, and pillboxes that connect (LR 10)

Paul's answers of 18 October to the report's open questions, each a
weight (the defaults are his answers):

| Question | Weight | Default | 0 means | 1 (or more) means |
| --- | --- | --- | --- | --- |
| The improvement slot before 11g: mend, mines or works? | `w_mend`, `w_mine`, `w_works`; `upgrade_vs_mend` | 1, 0.5, 0.5; 0.5 | that kind never | that kind as often as the others; `upgrade_vs_mend` 1 spends the slot on 11g's upgrades once they exist |
| A hauled pillbox: the castle or the road? | `castle_inside`, `castle_road` (counts); `post_spacing`, `posts_max` | 2, 1; 10 tiles, 4 | no pillbox inside / on the road | the castle holds this many inside and this many outside on its road, then pillboxes go to posts along the roads between bases |
| Posts at junctions? | `junction_clear` | 3 tiles | posts may sit on a junction | no post this near a road junction; posts sit beside the road, never on it |
| Road out to a pillbox or to a base? | `connect_bases` | 0.75 | the nearest of either | a base or castle preferred, its distance counted at a quarter |
| The score: elimination or holding ground? | `long_game` | 0.5 | the win and kills (short matches) | holdings over time (long matches) |
| The same roles for every team? | `assist` | 1 | a person's team dealt as a bots' team | a person's team gets a builder (thresholded at 0.5) |
| Sliders for players or the host? | (not a blend) | | | the host's `--weights` file is every bot's default; a player's sliders on the coordination screen change only their own team's bots |

The castle rule (Paul: "we in general want to move the pillboxes near
the castle, but we also stop filling the castle once it has ... 2 on
the inside, 1 on the outside along the road. They need to not stick at
junctions but connect bases and castles"), capability `castle_cap`:
the castle is drawn with `castle_inside` pillboxes inside its wall (the
gate's two towers first, then the rear) and `castle_road` slots outside
along its road; no bastions. Once those stand, the turrets rung carries
outlying pillboxes to road posts: every `post_spacing` tiles on the line
from the base to each other friendly base or castle, beside the road,
`junction_clear` tiles from any junction, at most `posts_max`, so the
roads between bases are covered end to end and no pillbox stands where
roads meet. *Proof:* `the_capped_castle_has_two_inside_one_on_the_road`,
`posts_line_the_road_and_keep_off_junctions`.

Order: 12a, 12b, 12c, then 12d and 12e (independent), then 12f, then
12g. 12a to 12d are one journal entry's work or two; 12e and 12f
two or three each.

Status, 18 October 2026 (journal 0037). Every part is built, tested and
off by default; none is promoted, because three seeds of the census
cannot yet tell a part from the dice (baseline against baseline: 13.95
to 8.93 a seat).

- [x] 12a measure: `meter`, printed by `brain_census` and `quad_census`;
  28 us a seat-tick on naval.map.
- [~] 12b memory: the plan copy gone (`Plan::turret_preview`), crossings
  cached with their failures (`facts::MapFacts`), reasons built for the
  winner only, given-up lists that can expire (`memory::Forget`,
  `forget`); the status as codes (LR 22, `status.rs`): logic, the
  census and the coordination screen read codes, the words kept for
  people; measured, the strings cost nothing, and a census match is
  identical before and after. Not yet: the Observation shared per
  team (the sim change).
- [x] 12c weights and caps: `weights::Settings` (56 weights and 13 bits, 68 and 14 after 12h, 70 and 15 by the sliders, 73 and 16 with the bridge jobs, 76 and 17 with the duck, 77 and 18 with the posture, 83 with its scores; 93 and 17 by LR 53, 96 by LR 57, 98 by LR 58, `smooth` a weight since LR 46),
  `--weights FILE` in the window, `default_weights_are_todays_constants`.
  The sliders, 18 October (LR 17): the coordination screen's weights
  page (`U`) for the player's own team, saved to
  `~/.config/treadcore/weights`; `a_switch_comes_back_and_a_slider_keeps_the_target`,
  `the_page_moves_a_weight_and_puts_it_back`.
- [~] 12d intent and smoothing (`smooth`): the desire vector in `go`,
  the turret's confirmation, one resupply threshold;
  `a_challenger_needs_two_thinks`, `a_dodge_skips_confirmation`; then
  the ladder's rungs confirmed and the advance scalar for the stance
  (LR 15). Measured fairly it cost 1.9 a seat (7.55 against 9.47, six
  naval matches), so it stays off for the tuner. A dodge for direct
  fire measured first (LR 19): a led direct shot cannot be dodged once
  fired, at any range (`a_led_direct_shot_cannot_be_dodged`); in its
  place the duck (`duck`, LR 21; `a_tank_ducks_a_gun_ready_before_its_own`):
  out of a gun's range or line before it is ready, seen or remembered;
  measured fairly at 7.01 a seat against 7.52, inside the noise, so it
  stays off. The dodge planned by the tank's own motion (LR 53):
  `drive_to`, the sim's motion foreseen exactly; `dodge_plan` (the point
  clear when the shell lands) and `dodge_release` (an errand back into
  the splash waits); +0.81 +/- 0.40 over 96 naval seeds, not
  confirmed on the fresh 48 alone; on by default, Paul's choice (LR 54).
- [x] 12e the team board (`board`, `team_rotate`):
  `the_front_is_where_influence_crosses_zero`, `a_hurt_tank_swaps_out`,
  `a_missed_job_is_still_on_the_board`. Not yet: allies' goals shown on
  the coordination screen. Measured alone (LR 24), the board changed
  no decision: only `team_rotate` and `bridge_jobs` read it. The
  posture read, 18 October (`posture`, `w_posture`; LR 24): the Auto
  ladder leaned by the team's posture, `(1 - w) order + w lean`
  (`Rung::pick`, `the_posture_leans_the_ladder`); its first match found
  Defend in 94% of picks, a long-tailed threat field, fixed
  (`the_team_defends_a_threat_at_the_base_not_far_off`); measured at 48
  seeds, -0.81 a seat with an error of 0.65, so it stays off. The
  posture as scores, the same day (LR 25; `posture_scored`, the five
  `w_pos_*`): `each_posture_scores_its_own_case`; 48 seeds, -1.04 with
  an error of 0.58, no different from the ladder's (-0.23 +/- 0.74
  apart); the two together -0.93 +/- 0.49, so the lean, not the
  posture, is the suspect (backlog 27). Which rungs it moves (LR 26):
  Fortify to Expand, Turrets -88%; with Economy off Turrets recovers
  half and the score does not move. The ladder decides 5.6% of a
  team's seat-seconds; 46.7% are dead. The front read, 20 October (LR
  58; `w_front`, `front_memory`): Expand's depot blended between the
  nearest the base and the nearest the front, the front kept on the
  hostiles seen in the last 30 s;
  `an-expanding-tank-takes-the-depot-at-the-front.toml`,
  `a_front_seen_is_remembered`. The guard posts at the front, 21
  October (LR 61; `w_front_push`, `w_front_post`): the rotation's push
  point and the guard's post leaned toward the front;
  `a-raid-on-a-guarded-base.toml`, `the_push_point_leans_to_the_front`.
  The territory read, 21 October (LR 68; `w_defend_ground`): a
  hostile on the held ground (the works' influence) beyond the base's
  alarm counts toward Defend, and the guard goes to the raided
  outlying work; `a-raid-on-the-held-ground.toml`,
  `a_hostile_on_the_held_ground_is_an_incursion`.
- [~] 12f behaviours: the base cycle (`cycle`,
  `a_full_tank_gives_the_base_an_item`), priced crossings and the island
  site (`priced_crossing`, `island_site`, `a_small_island_takes_a_boat`;
  since LR 62 also the beach a naval start lands on, `w_site_beach`,
  `a-naval-start-by-a-bare-islet.toml`),
  the column (`column`, `a_fleet_crosses_a_bridge_in_file`), the
  escort (`escort`, `a_far_fetch_gathers_the_fleet`: a far fetch
  gathers the fleet, which screens the carry home along the road; LR
  16; it never acted in a 900 s naval census, so it waits on longer
  matches); bridge jobs on the board (`bridge_jobs`, `bridge_wing`;
  LR 18; `a_teammate_finishes_a_part_laid_bridge`: a part-laid bridge
  is posted, taken by the next teammate with material, wingmen too,
  and laid; measured fairly at 7.31 a seat against 8.01 with `board`
  on for all, inside the noise, so it stays off). The crews' hand-out
  and the hop's bridge choice have tests of their own (LR 60:
  `each_crew_gets_its_own_item_and_a_late_one_is_given_up`,
  `a_hop_bridges_a_narrow_gap_and_sails_a_wide_one`).
- [x] 12g the ledger and the tuner: `brain_census`, `ledger_ratings`,
  `make tune`. The census's error (LR 24): the difference a seed, its
  standard error, "outside the noise" past two errors
  (`ledger::mean_se`); `make switches`, each switch alone;
  `CENSUS_SEED0` to split a census over the cores. Not yet: a tuner
  that can see what it selects (CI-001 VI: at two seeds it selects
  noise; backlog 23).
- [x] 12h the answers as scalars, the same day: the weights of the
  table above, `castle_cap` (`Plan::castle_capped`, road slots in place
  of bastions, `Plan::add_posts`, `Cycle::road_posts`), the improvement
  by weight (`Cycle::improvement`: mend, a mine on the approach, works),
  `connect_bases` in the road out, `assist` in the roles,
  `ScoreWeights::from_long_game`. Proof:
  `the_capped_castle_has_two_inside_one_on_the_road`,
  `posts_line_the_road_and_keep_off_junctions`,
  `the_improvement_goes_by_its_weights`,
  `a_capped_castle_fills_then_lines_the_road` (alone: the castle up with
  two inside, the road slot and a post toward the second depot filled
  by 371 s); the sliders (LR 17). Not yet: `upgrade_vs_mend` has no
  upgrades to weigh until 11g.
- [x] `castle_cap` the default, 18 October (Paul's choice; LR 12): the
  old castle one bit away (`-castle_cap`), its two proofs kept with the
  bit off. Paired against the null run, the old castle scored 0.96 a
  seat less over six naval seeds, inside the noise.

Done 18 October (LR 24, CI-001): every capability alone at twelve
seeds; none outside two errors; `board`, `island_site` and `escort`
never acted. The posture as scores (backlog 21, LR 25), no better. Which rungs the
lean moves (27, LR 26): the ladder decides 5.6% of the time, and half
of it is dead. What kills (28, LR 27): the dodge, 43% of deaths, and
the run for the beach, 20%. The dodge off reads -2.45 a seat (LR 29):
it pays ashore and, by the meter by team (LR 30), afloat a fifth of
the boats. The run for the beach priced by the guns in sight (30, LR
31): no change; and the boat saw its killer in 78% of those deaths
(32, LR 32). Standing off a covered beach (33, LR 33): it hardly fires.
Where the gun stands (34, LR 34): at the beach or along the run, seen
only in range. The board forgets each second (35, LR 35), but 46% of
those killers were seen near there earlier. Guns remembered (36, LR
36), with `landfall_shy` and `landfall_wait`: +2.31 +/- 0.58, landfall
deaths halved. The memory carries it, and each of the other two adds
(37, LR 37). On by default (LR 38); the reverse census reads even;
with every team on them the deaths move ashore, into the dodge, and
the matches run longer (38, LR 39). The dodge's numbers by SPSA (23,
LR 43): +0.88 +/- 0.51 over 96 unseen seeds, not promoted; on today's
brain over 192 fresh seeds +0.25 +/- 0.32, the lead closed (LR 69). Scenarios
(24, LR 48 to 52) test a behaviour in seconds; over many seeds they
found the circle at the edge of sight (LR 50) and a dodge into water
(LR 52). The dodge planned by the tank's own motion (44, LR 53):
`drive_to` foresees the world exactly; `dodge_plan` and `dodge_release`
take two scenario families from 89.6% and 96.2% to 100%, and the
census reads +0.92 +/- 0.47 (naval) and +1.20 +/- 0.60 (generated).
On 48 fresh seeds +0.70 +/- 0.66, not confirmed;
on by default, Paul's choice (LR 54). Every part on (LR 55, -0.85 +/-
0.59); the dodge against every shell and the duck foreseen (45, 46; LR
56, 57). The front read (49, LR 58): Expand toward the front, the front
remembered 30 s; -0.14 +/- 0.42, inside the noise. The families held to
floors (47, LR 59); allies' goals shown when hosting (50); the crews
and the hop tested (26, LR 60). The guard posts at the front (51, LR
61): the push point leaned 0.75 of the way, the post 0.5; -0.27 +/-
0.64, inside the noise. `island_site` where a naval start chooses (20,
LR 62): the beach priced by its island, `w_site_beach` 20; +0.82 +/-
0.69, inside the noise. The starting numbers (48, LR 63): `make parts`,
each part off; only the dodge past two errors, and it pays; the halved
posture and swap gap +0.61 +/- 0.60, the defaults kept. The bottom of
the table at 48 seeds (53, LR 64): `kite`, `duck`, `dodge_fire`, none
past two errors. The kite counted (54, LR 65): 4.7% of the seconds
alive, mostly holding, nearly all of it a rally's. The kite's hold in
a duel (55, LR 66): won 63.0% with the kite, 51.5% without; its
numbers on a flat top, the defaults kept. The tuning leads of the
parts table are spent; every part on stands as the starting numbers.
The bot skill dial (56, LR 67): `skill`, `SKILL=`, for the bots
against a person. The territory read (57, LR 68): the held ground
defended, `w_defend_ground` 1; -0.36 +/- 0.27, inside the noise. Every
part of 12e is now read.
Twelve seeds resolve a point a seat; a half point takes 10 to 300 seeds
by the part (CI-001 IV.A), one night's census for all of them.


## Goal 5. Longer, truer matches (open)

Matches end today in eight to sixteen minutes by elimination; Paul
asked for longer ones. Steps:

- [ ] 11f real numbers and tuned ranges. Open: replace the game's
  numbers, or ship them as `--game-type real`.
- [ ] 11g upgrades, designed 18 October (Paul: "think of more base
  upgrades and ways for users to purchase them"). In-match, bought for
  **supply**, a new count a side earns from what it holds (each
  pillbox and depot a little a minute, the ledger's `held_s` made a
  currency) and from kills, and installed by the squad at the base
  for material, as a structure is. A rules and wire change, so a
  proposal first (GOVERNANCE.md section 5), then a sim step of its
  own. The proposal is written: `PROPOSAL-UPGRADES.md` (18 October:
  supply's earning rates, sixteen upgrades with prices, `Command::Buy`
  and `PillboyTask::Install`, wire version 17, the proofs and the
  traces it needs); next, posted for its seven days, and the two traces
  of its section 6. Trace 1 run 21 October (its section 7,
  `fleet::tests::supply_trace`): 48.8 supply a team-minute, the first
  60 at a median of 97 s, depots 60% of it, the leader's running away;
  the draft suggests halved rates and a bounty of 5. The post drafted
  for Paul (CI-033). Trace 2 needs a prototype behind
  `Scenario::upgrades`.

  | Upgrade | Levels | What it does | Bought |
  | --- | --- | --- | --- |
  | Hardened walls | 1 | the castle's wall tiles become concrete | supply + 1 material a tile |
  | Pillbox calibre | 2 | the base's pillboxes reach 9, then 10 tiles | supply |
  | Pillbox plating | 2 | the base's pillboxes 75, then 90 health | supply |
  | Watchtower | 1 | 11j's flag: the town sees 12 tiles round the pedestal | supply + material |
  | Radar mast | 1 | the base's alarm at 24 tiles, not 16; incoming shells shown | supply |
  | Gatehouse | 1 | the gate opens for the side and shuts for the rest | supply + material |
  | Depot stores | 2 | the depot refills faster and holds more material | supply |
  | Yard workshop | 1 | pillboxes and walls inside the wall mend slowly | supply + material (a workshop on the yard) |
  | Minefield | 1 | the squad lays the moat's mines for half price | supply |
  | Dock | 1 | boats at the base cost 3 material, not 5; a launch site by the wall | supply + material |
  | Bridge works | 1 | bridge tiles next to the side's roads cost half | supply |
  | Supply road | 1 | the side's tanks drive faster on its own roads | supply |
  | Tank: plating, bay, squad, hopper | 2 each | armour 100 to 120; one more drone of each; a fifth Pillboy; material 8 to 12 | supply, at a depot |

  Ways to buy: at any depot of the side, from the coordination screen's
  works tab (`Command::Buy`, validated by the world: cost, place, the
  level before); a fleet commander's bot buys for its team by the
  improvement slot (`upgrade_vs_mend`), by utility, the team's posture
  leaning it (Defend: plating and calibre; Connect: roads, bridge
  works, the dock; Economy: stores); a person's ally can pool supply
  with them (11e's transfers). Not carried between matches; a veteran's
  list across matches is a later question.
- [ ] 11j the flag and the town's vision (a pedestal that gives a
  walled town sight; the radius open).
- [ ] The match score of 12g weighted toward territory held over time,
  if longer matches are the goal.


## Goal 6. In players' hands (waiting)

0.1.0-rc.6 was the last candidate; it speaks wire version 12. GitHub
Actions were paused from 13 October to 26 October, when Paul lifted
the pause ("Fully tag. Tag it. Marge for deploy."): **0.2.0**, the next
minor version and the first release, on wire 16 (PROTOCOL.md brought
to 16 first), tagged on day 0 (26 October); `make publish` and the
draft release published on day 1 or later, by Paul (`DEPLOY.md`).


## Backlog

Proposals in waiting, each with the goal it serves. New items go at
the end with a date.

1. Fair fleet start: deal every team the same roles (journal 0036,
   seat 0's team won five of seven). Goal 4, measured by 12g.
   Done 18 October (LR 10, LR 14): every bots' team is dealt the same
   roles, a person's team too while `assist` is under a half, and the
   census seats each team in the trial seat in turn.
2. A boat on naval.map at (61,102) keeps choosing (60,102) and sails
   in place (CHANGELOG, Unreleased). Goal 4, 12f2.
3. Most bridges left part-laid; the road on from a bridge about a tile
   a match. Goal 4, 12f2. Answered in part 18 October (LR 18): a
   part-laid bridge is a job on the team board (`bridge_jobs`, off);
   the road on is still about a tile a match.
4. Revives fell from 113 to 63 over a census (CHANGELOG). Goal 4.
5. Kiting even at best; plain RuleBot kiting tried and off. Goal 4,
   12c then 12g.
   Done 21 October (LR 64 to 66): the kite is on, counted, and its hold
   wins the duel; alone, `kite_in_alone` (LR 145).
6. The RuleBot attacking a castle, unproved (journal 0036). Goal 3.
   Still unproved 5 November, and the wording dates it: the bots are
   Commanders now, and no family or gauntlet file has a Commander take a
   castle.
7. A wingman in a headless server's seats (journal 0034). Goal 3.
8. Direct fire is never dodged before it lands (LR 2). Goal 4, 12d.
   Measured 18 October (LR 19): it cannot be, once fired; backlog 17
   holds what could be done instead.
9. A Hunt target given up after twelve bearings is given up for good
   (LR 2). Goal 4, 12b.
   Done (12b; on by default 20 October, LR 55): with `forget` on, a
   target given up is tried again after `forget_for`.
10. Done 18 October (LR 23): `partial_cmp().unwrap()` in the brain
    panicked on a NaN; see 19. Goal 4, 12b.
11. PROTOCOL.md says wire version 14; the source is at 16. Goal 6.
    Done 26 October (0.2.0): PROTOCOL.md describes wire version 16.
12. `make test` not recorded since 17 October's commits (journal 0036
    has the last). Goal 4, 12a. Recorded again 18 October: brain 34
    passed, 6 ignored before step 12; journal 0037 has the run after.
13. The open questions of LR 10, answered 18 October as scalars (12h):
    the improvement slot (`w_mend`, `w_mine`, `w_works`,
    `upgrade_vs_mend`); the castle holds 2 inside and 1 on its road,
    then pillboxes go to posts along the roads between bases, never at
    junctions (`castle_cap`, `castle_inside`, `castle_road`,
    `post_spacing`, `posts_max`, `junction_clear`); road toward bases
    first (`connect_bases`); the score between elimination and holdings
    (`long_game`); the builder for a person's team (`assist`); sliders
    for the host's file and each player's own team.
    Done 18 October (LR 11): built as step 12h; the sliders are 15.
14. Upgrades and the ways to buy them (11g), designed 18 October; the
    proposal written the same evening (`PROPOSAL-UPGRADES.md`). Left:
    post it for the seven days, run its two traces, then the sim step.
    Goal 5.
    Done in part 2 November (LR 129, game 7): supply and the first
    upgrade, the depot's stores. Left: the seven days' post, trace 2,
    the other upgrades.
15. Done 18 October (LR 17): the sliders, the coordination screen's
    weights page (`U`), one row per capability and weight, for the
    player's own team, saved beside the keys file. Goal 4.
16. Done 18 October (LR 14): the census puts every team in the trial
    seat on every seed (`CENSUS_FAIR`); a null run reads exactly even,
    and the capped castle measured again at -0.72 a seat for the old
    one. Goal 4, 12g.
17. Done 18 October (LR 19, LR 21): direct fire is denied, not
    dodged. Paul chose the duck: `duck`, with `w_duck`, `duck_ready`
    and `duck_memory`; off, measured inside the noise. Goal 4, 12d.
18. Measured 18 October (LR 24): each switch alone at twelve seeds,
    none outside two errors; see 22 for the seeds a half point needs.
    As asked: the census at twelve seeds or more for each switch
    alone (`forget`, `board`, `team_rotate`, `priced_crossing`,
    `column`, `cycle`, `island_site`), none measured alone yet; and
    longer matches for the parts that pay late (`escort`,
    `bridge_jobs`, `cycle`); and `duck`, which acted little in 900 s.
    Goal 4, 12g; goal 5.
19. Done 18 October (LR 23): all 74 calls in the brain, and 19 in the
    window and the sim, are `total_cmp`;
    `a_nan_does_not_panic_the_brain` fails on the old code and passes
    on the new, and a census match is identical before and after.
    Goal 4, 12b.

From item 20 each item is written in the form of CI-001 section VIII:
cause, goal and step, hypothesis, proof (with the seeds a census needs,
(2 sigma / delta)^2), cost, state.

20. `island_site` where a naval start chooses. (18 October; cause: LR
    24, it never acted.) Goal 4, 12f2. Hypothesis: a fleet leader
    choosing its first landing by site score (forest, island size)
    builds more and starves less. Proof: a test where a small bare
    islet is nearer than a large forested island and the leader lands
    on the island; the census with `island_site` reading nonzero
    seat-seconds, then d and its error at 36 seeds (sigma unknown until
    it acts). Cost: 108 matches, 6 min. State: done 21 October (LR 62).
    The choice is the beach, not the depot: ashore, Expand takes the
    depot nearest. `w_site_beach` (20 tiles a point of site score,
    while the side holds no depot) in `RuleBot::landfall_order`. A
    family of a boat 9 tiles off a bare islet, the forested island 15
    to 33 tiles off: 100% land on the island, 0% at 0. The census: 89
    trial seconds a match afloat with beaches priced; +0.82 +/- 0.69 a
    seat over 48 seeds; built 16.7 against 16.2 a team, no difference.
21. The posture as scores. (18 October; cause: LR 24, CI-001 A3; Paul's
    rule, every either/or a scalar.) Goal 4, 12e. Hypothesis: the
    board's posture, a first-match ladder on thresholds, scored as LR 9
    designed (each posture a 0..1 score, the blend picks), reads the
    match better and lets `posture` pay. Proof: a test per posture's
    score; the census of `posture` at 48 seeds against LR 24's -0.81 +/-
    0.65. Cost: 144 matches, 8 min. State: done 18 October (LR 25):
    scored, the ladder kept at `posture_scored` 0; -1.04 +/- 0.58,
    no different from the ladder's; see 27.
22. 18 October: the switch census at 200 seeds a switch, one night,
    so a half point a seat is outside two errors for every part (CI-001
    IV.A). Goal 4, 12g. Proof: `SEEDS=200 JOBS=3 make switches`. Cost:
    6,600 matches, about 6 h. State: idea; supersedes the seed count of
    18.
    Done 22 October (LR 73): at 200 seeds a switch on every map, each
    switch alone read nothing to see, so each default was taken off
    instead.
23. An honest tuner. (18 October; cause: CI-001 VI.B, the tuner selects
    noise; Paul: "ways to test and grow these genetic algorithms".)
    Goal 4, 12g. Hypothesis: re-evaluating the parent on fresh seeds and
    accepting a child only past two errors, then SPSA on the paired
    census, finds weights that hold on new seeds. Proof: the planted
    test (CI-001 VI.D): from `w_wounded` 0 the tuner returns toward
    1.2; a found genome confirmed on 48 unused seeds and a second map.
    Cost: about 600 matches a generation, 35 min. State: SPSA built
    19 October (LR 40): `CENSUS_BASE_WEIGHTS`, `scripts/spsa.sh`
    (`make spsa`). The planted test on `landfall_memory` from 5 s (LR
    41): not passed, a walk in the noise; the plant sat on a flat.
    Again at C 1.0 (LR 42): partly passed, 5 to 11.8 s, six steps of
    eight the right way (+0.92 +/- 0.62). Next: the dodge's numbers,
    a long run (24 seeds, 16 steps, about 2.5 h), confirmed on 48
    unused seeds. Done 19 October (LR 43): the end point horizon 2.05,
    margin 1.52, clear 3.73 reads +1.24 +/- 0.75 on 48 unused seeds,
    promising, not confirmed. The second fixed batch (seeds 48 to 95):
    +0.53 +/- 0.69; the 96 pooled +0.88 +/- 0.51, 1.74 errors. Not
    promoted; the defaults stay. Done: SPSA built and tried. Read
    again 21 October on today's brain (LR 69), 192 fresh seeds:
    +0.25 +/- 0.32, 0.79 errors; the point dodges twice as often for
    nothing the score sees. Not promoted; the lead closed.
24. Scenario files: a playtest described in text and run headless at
    85x. (18 October; cause: Paul, "is there a way to create description
    and try to attempt these via playtests faster".) Goal 4; goal 1.
    Hypothesis: a TOML file (map, tanks, terrain, board, caps,
    weights, expectations; CI-001 VII.B) and `make scenario` replace a
    hand-written Rust test for each new behaviour. Proof: three of
    today's tests rewritten as scenarios pass and fail as they do.
    Cost: a step. State: done 20 October (LR 48): `scenario.rs`,
    `scenarios/`, `make scenario`; three tests ported, agreeing with
    their Rust forms unmutated and under two deliberate breaks.
25. The census on more than one map. (18 October; cause: CI-001 A8,
    every census since LR 11 is naval.map.) Goal 4, 12g. Hypothesis: a
    part's difference holds on a generated map as on naval.map.
    Proof: `CENSUS_MAP` over a list; promotion asks two maps. Cost:
    doubles a census. State: done 21 October (LR 71): `CENSUS_MAP` a
    list or `gen`, `MAP=all` eleven maps, `make census` and
    `scripts/pool.sh` by map. First reading, the dodge on against off
    over 176 seeds: +5.94 +/- 0.38, ten maps of eleven past two errors
    and none against (fortressisles2 +2.29 +/- 1.15); naval.map is
    mid-table.
26. 120 of 337 brain functions have no doc comment (`BRAIN-MAP.md`;
    CI-001 A9); `crew.rs` and `hop.rs` have no tests of their own (A10).
    Goal 4. Proof: `make brainmap` reading fewer; a test each for the
    crew's job hand-out and a hop's bridge choice. Cost: a step. State:
    the tests done 20 October (LR 60), each failing broken; crew.rs,
    hop.rs and board.rs documented, 99 of 392 functions left without a
    doc comment (`commander.rs` 23, `lib.rs` 21, `weights.rs` 14 the
    most). Done 21 October (LR 70): the other 71
    documented; 29 trait methods listed as their trait's
    (`brainmap.py`); 0 of 403 without a doc comment.
27. Which rungs the posture's lean moves. (18 October; cause: LR 25,
    leaning the ladder reads -0.93 +/- 0.49 in both forms of the
    posture.) Goal 4, 12e. Hypothesis: Economy, read 37% of the time
    from material spent, leans tanks from Fortify and Turrets to
    Expand, and that costs the point. Proof: the census counts the
    trial team's seat-seconds on each rung, with the lean and without;
    then the leanings as weights (a 5 x 6 table, 0 or 1 today) for the
    tuner. Cost: one 48-seed census, 10 min. State: done 18 October
    (LR 26): Fortify to Expand 84% of changed picks, Turrets -88%;
    Economy off restores half of Turrets and none of the score (+0.13
    +/- 0.47); not confirmed. The ladder is 5.6% of the time.
28. Survival: half the team's time is dead. (18 October; cause: LR 26,
    46.7% of the trial team's seat-seconds dead, 3.4 deaths a seat
    against 3 respawns.) Goal 4. Hypothesis: what a seat was doing when
    it went down, read by code, names the two or three situations that
    kill most, and a fix there moves the score more than any part so
    far. Proof: a census histogram of the code a seat held in the 5 s
    before each death (`CENSUS_ACTS`); then the part, with its test and
    48 seeds. Cost: one 16-seed census to look, 5 min. State: looked
    19 October (LR 27): the dodge is the code held last at 43% of
    deaths (4.5% of the time) and `landfall` at 20% (3.2%); afloat, a
    dodge ends in a kill one time in six. `dodge_hold` 1 (LR 28):
    -1.18 +/- 0.55 at 48 seeds, the dodged shell's hits unchanged; it
    stays 0. `-dodge` (LR 29): -2.45 +/- 0.67, so the dodge pays and
    stays on; ashore it nearly halves the dodged shell's hits, afloat
    it changes nothing. State: done; the dodge afloat is 31,
    `dodge_horizon` and `dodge_clear` go to the tuner (23).
29. A census in which late parts act. (18 October; cause: LR 26, the
    census measures attrition; the escort, the cycle, bridge jobs and
    the turrets pay late.) Goal 4, 12g; goal 5. Hypothesis: with
    unlimited respawns (or 1,800 s), the late parts read differently
    from LR 24. Proof: `CENSUS_RESPAWNS=254` (or `CENSUS_SECS=1800`)
    on `make switches`, beside LR 24's table. Cost: 396 matches, 25
    min (twice that at 1,800 s). State: unlimited (255) read 20
    October (LR 44): the late parts inside the noise, `smooth` -3.32
    +/- 1.47 outside; at 3 respawns under today's defaults the late
    parts inside too. Done: not confirmed. Three of 24 readings
    outside two errors (about one expected by chance): `smooth`,
    negative in all four readings on record; `bridge_jobs` +1.68 +/- 0.70
    and `duck` -2.26 +/- 1.05, one pass each.
30. The run for the beach. (19 October; cause: LR 27, 165 deaths of
    819 on `landfall`, 132 of them a boat sunk by direct fire.) Goal 4.
    Hypothesis: `landfall_order` prices a beach by the threats near it
    but not the boat's run past a gun in range; a boat in a tank's
    direct range turns away from it (a weight, `landfall_shy`, blending
    the nearest beach and the safest) and the deaths there fall by a
    third. Proof: a test of the turn; the landfall deaths and the score
    at 48 seeds. Cost: a step. State: done 19 October (LR 31), not
    confirmed: `landfall_shy` (0, Paul's default) built and tested; at
    1, +0.65 +/- 0.69 and landfall deaths 169 against 165. The boat
    cannot price a gun it does not see (sight = direct range = 10).
    On by default since 19 October (LR 38).
31. The dodge afloat. (19 October; cause: LR 29, with the dodge off an
    undodged boat is hit by the shell about as often as a dodging one,
    8% against 7.6%, and killed no more often.) Goal 4. Hypothesis: a
    boat's dodge costs its crossing and saves nothing; a weight,
    `dodge_afloat` (1, today's), the share of a boat's shell dodges
    taken, at 0 keeps the boat sailing and gains a share of LR 27's 165
    landfall and 65 sailing deaths back as time ashore. First the meter
    counts would-be dodges apart from taken ones, by team. Proof: a
    test that a boat at 0 holds its course under a shell; 48 seeds.
    Cost: a step. State: the meter by team done 19 October (LR 30);
    measured exactly, a boat's dodge cuts its kills by a fifth (18.2%
    to 14.7%), so LR 29's premise is withdrawn and the gain, if any, is
    the crossing time traded for that fifth: after 30.
    Bypassed 21 October (LR 71): on every map the dodge cuts the deaths
    after it by a quarter afloat (three fifths ashore), so
    `dodge_afloat` was never built; the crossing time it costs is the
    A/B's and the search's to weigh.
32. The beach a teammate saw covered. (19 October; cause: LR 31,
    pricing the guns a boat sees saves none: sight and direct range are
    both 10 tiles.) Goal 4. Hypothesis: `landfall_order` priced by the
    guns the team has seen in the last `duck_memory` seconds (the
    duck's remembered guns, or the board's sightings) moves the 548
    landfall deaths of LR 31's 48 seeds. First, read it: of the
    landfall deaths, the share whose killer a teammate had seen within
    10 s before. Proof: that share; then `landfall_shy` over the
    remembered guns, 48 seeds. Cost: a step to read, a step to build.
    State: read 19 October (LR 32), closed: the boat itself saw its
    killer in the 10 s before in 128 of 164 landfall deaths, a teammate
    only in 1. LR 31's "unseen" explanation withdrawn.
33. Standing off a covered beach. (19 October; cause: LR 32, boats on
    landfall die to guns they have seen.) Goal 4. Hypothesis: a boat
    with a hostile gun in sight within its direct range plus a margin
    of its chosen beach stands off out of that range, by a weight
    (`landfall_wait`, the seconds it will wait; 0 is today's, land
    anyway), and lands when the gun has gone or the wait is spent.
    Paul's default to ask. Proof: a test of the stand-off; landfall
    deaths and the score at 48 seeds. Cost: a step. State: done 19
    October (LR 33), not confirmed: `landfall_wait` (0, Paul's
    default) built and tested; at 10, -0.51 +/- 0.63, landfall deaths
    184 against 165; the stand-off fired under 0.07% of the time. The
    gun is rarely at the beach.
    On by default, at 10 s, since 19 October (LR 38).
34. Where the gun that sinks the boat stands. (19 October; cause: LR
    31 to 33, three parts on the landfall that each assumed where the
    gun is, none moved the deaths.) Goal 4. Hypothesis: the killers of
    boats on landfall stand ashore along the boat's run, nearer the
    boat than its beach, so the choice that matters is the crossing's
    route or the beach's coast, not the beach. Proof: at each landfall
    death, the killer's distance to the boat and to its chosen beach,
    and whether the killer is ashore or afloat. Cost: a read, 16 seeds.
    State: read 19 October (LR 34), closed. The killer stood a median
    8 tiles from the boat (inside its range; sight is 10), 38% within
    reach of the beach, 60% nearer the boat than the beach, 9%
    afloat: out of sight until in range, at the beach or along the
    run. LR 32's "not blind" withdrawn.
35. The landfall priced by what the team knows of the coast. (19
    October; cause: LR 34, a boat sees its killer only once in range.)
    Goal 4, 12e. Hypothesis: the team board's hostile influence
    (`board.rs`, read by nothing since LR 24), at the beach and along
    the run, prices the coast before the boat is in range, and the
    landfall deaths fall. A weight (`landfall_board`, Paul's default
    to ask), needs `board`. Proof: first a read, the board's hostile
    influence at the killer's position at each landfall death against
    the coast's; then the part, its test, 48 seeds. Cost: a read and a
    step. State: read 19 October (LR 35), closed: the board clears
    itself each second and cannot know a gun out of sight. But the
    team had seen the killer 10 to 60 s before, near where the boat
    died, in 76 of 164 landfall deaths (46%).
36. Guns remembered for the landfall. (19 October; cause: LR 35, 46%
    of landfall killers seen near there earlier, then lost.) Goal 4.
    Hypothesis: the landfall's guns include each hostile tank where it
    was last seen, for `landfall_memory` seconds (a weight, Paul's
    default to ask; 0 is today's), and with `landfall_shy` and
    `landfall_wait` reading them the landfall deaths fall. Proof: a
    test that a gun seen and lost still prices a beach; the landfall
    deaths and the score at 48 seeds, the three weights on together.
    Cost: a step. State: done 19 October (LR 36), confirmed:
    `landfall_memory` (0, Paul's default) built and tested; memory 30,
    shy 1, wait 10 together read +2.31 +/- 0.58 a seat over 48 seeds,
    landfall deaths 165 to 82 on the null's seeds.
37. Which landfall weight carries the gain. (19 October; cause: LR 36,
    +2.31 with three weights on together.) Goal 4. Hypothesis: memory
    carries it, through the beach's danger and the run's heading, and
    `landfall_shy` and `landfall_wait` add little. Proof: three 48-seed
    runs, each with one of the three back at 0. Then Paul chooses the
    defaults. Cost: three censuses, 40 min. State: memory off read 19
    October (LR 37): -1.08 +/- 0.53, landfall deaths those of the
    null; the memory carries the gain. Done 19 October: shy off +1.50
    +/- 0.67, wait off +0.69 +/- 0.64; all three together best. On by
    default 19 October, Paul's choice (LR 38). The reverse census, the
    old defaults against the new: -0.08 +/- 0.45, not the mirror.
38. The landfall's three when every team has them. (19 October;
    cause: LR 38, forward +2.31, reverse -0.08.) Goal 4. Hypothesis:
    the gain is relative to opponents that land where the guns are;
    with every team on the new defaults the landfall deaths a seat
    still fall, but the relative score cannot show it. Proof: an
    absolute reading, the landfall deaths a seat and the dead share,
    with all teams on the old defaults against all on the new, the
    same 48 seeds. Cost: two censuses with `CENSUS_ACTS`, 25 min.
    State: read 19 October (LR 39), on 16 seeds against LR 27's null:
    landfall deaths 165 to 89, dodge deaths 354 to 434, the death rate
    the same, matches 4.5% longer, living time +13%. The deaths move
    ashore. Next: the dodge's numbers to the tuner (23).
    Its Next done 19 and 21 October (LR 43, LR 69): the dodge's numbers
    went to the tuner twice, and the defaults stayed.

39. Confirm `bridge_jobs` and `duck`. (20 October; cause: LR 44, each
    outside two errors in one pass of 24 tests and inside in the
    other.) Goal 4. Hypothesis: `bridge_jobs` (with `board`) helps and
    `duck` hurts, under today's defaults. Proof: 48 fresh seeds each
    (96 to 143), the rule set first: past two errors on those seeds
    alone. Cost: two censuses, 25 min. State: done 20 October (LR
    47), neither confirmed: `bridge_jobs` +0.07 +/- 0.41; `duck` +1.25
    +/- 0.52, past two errors the other way.
40. `smooth` as a weight. (20 October; cause: Paul, "give it an
    insignificant coefficient".) Goal 4. `w_smooth` 0 to 1, default
    0.05: the blendable parts (the desire vector, the retreat
    thresholds, the stance) scale by it; the yes-or-no parts (the
    rung's and the turret's confirmation, the own resupply off) act
    above 0.5. The capability goes; a file naming it parses as
    `w_smooth` 1. Proof: a test of the blend; the null against today
    within the noise. Cost: a step. State: done 20 October (LR 46):
    the old play against the default 0.05, +0.47 +/- 0.60 at 48
    seeds.
41. A frozen census binary. (20 October; cause: Paul, "is there an
    improved and faster way for you to test"; every census rebuilds
    the brain, so no code can change while one runs.) Each script
    copies the built test binary and runs the copy. Proof: a census
    unchanged while the tree is edited. Cost: small. State: done 20
    October (LR 45): `census_bin` in common.sh; switches, spsa and tune
    run the copy; a run finished identically with the source broken.

42. Does `duck` help? (20 October; cause: LR 47, +1.25 +/- 0.52 on
    seeds 96 to 143, after four readings of either sign.) Goal 4.
    Hypothesis: `duck` helps under today's defaults. Proof: 96 fresh
    seeds (144 to 239), past two errors positive, the rule set first;
    and the duck's own count (direct-fire deaths a seat) moving with
    it. Cost: four censuses, 50 min. State: idea.
    Answered 24 October (LR 76): on by default since LR 55, `duck` taken
    off reads +0.03 +/- 0.25 a seat over 200 seeds of every map; it
    neither pays nor costs.

43. A Commander at sea that never prices a beach. (20 October; cause:
    LR 49.) State: withdrawn 20 October (LR 50). The afloat branch
    runs before the ladder; the 5 s trace missed a boat that landed in
    under 5 s. Found instead: `Commander::new` left the landfall's
    weights at 0 (fixed), and without memory a boat circles at the
    edge of sight (LR 50).

44. The dodge planned by the tank's own motion. (20 October; cause: LR
    52, a tenth of ashore dodges still caught by their own shell after
    the water fix.) Goal 4, 12d. Hypothesis: the point across the
    shell's line ignores the tank's heading, speed and the world's
    route, so a rolling tank turns back into the splash; and at
    `dodge_hold` 0 a tank arrived early is sent straight back under the
    shell by its errand. A dodge that foresees where the tank will be
    (`drive_to`) mends both. Proof: two scenario families over 1,000
    seeds each, then the census at 48 seeds and on 48 fresh ones. Cost:
    a step. State: done 20 October (LR 53): `drive_to` exact over 96
    drives; `dodge_plan` and `dodge_release` (both 0, today's); the
    families from 89.6% and 96.2% to 100% and 100%; the census
    +0.92 +/- 0.47 on naval.map and +1.20 +/- 0.60 on a generated map,
    own-shell catches ashore 10.1% to 5.7%. On 48
    fresh seeds (240 to 287) +0.70 +/- 0.66, not confirmed on the
    score; the mechanism repeated (6.3% against 10.2%); the 96 naval
    seeds pooled +0.81 +/- 0.40. On by default 20 October, Paul's
    choice (LR 54).
45. Two shells at once. (20 October; cause: LR 53, the plan scores the
    one shell it dodges; a salvo or two guns on one tank are common in
    the quad.) Goal 4, 12d. Hypothesis: a candidate scored against every
    hostile shell in flight (clear of each at its own landing), and the
    release checking all of them, holds a family of two to three shells
    where the one-shell plan does not. Proof: a family with
    `[[shell]]` twice, `scatter` 3, over 1,000 seeds, at the plan of LR
    53 and the plan over all shells. Cost: a step. State: done 20
    October (LR 56): `dodge_every` (on), `drive_path`; two shells 76.5%
    and 79.9% to 100%, three 67.7% to 100%, four 56.6% to 99.7%.
46. The duck by `drive_to`. (20 October; cause: LR 53, the dodge's two
    failures were the point chosen without the tank's motion and an
    errand let go too soon; the duck (LR 21) picks its point the same
    way and reads either sign, LR 47.) Goal 4, 12d. Hypothesis: the
    duck's point foreseen by `drive_to` (out of the gun's reach before
    it is ready, not merely aimed there) makes `duck` pay. Proof: a
    scenario family of a tank and a hostile gun about to be ready, the
    duck at today's point and at the foreseen one; then backlog 42's
    96 fresh seeds. Cost: a step. State: done 20 October (LR 57):
    `duck_plan` (on), the point held while safe, else foreseen out of
    reach or line by the gun's ready tick: the ready-gun family 76.6%
    to 83.4%; and `dodge_fire` (on), found on the way: a tank has no
    turret, a shot turns the hull, and a dodging tank firing back ran
    into the splash. The guard with LR 56: +0.21 +/- 0.68; own-shell
    catches ashore 6.1% to 1.6%, afloat 4.0% to 0.5%.
47. Scenario families kept and run. (20 October; cause: LR 53, two
    families measured a part in seconds that the census needed 25
    minutes to read near two errors.) Goal 4; goal 1. Hypothesis: a
    `scenarios/families/` directory, each file with a `floor` (the
    share it must hold over `runs` seeds) and `make families`, keeps
    every behaviour's rate under watch as the brain changes. Proof:
    the two dodge families with floors at today's defaults, failing
    when the dodge is broken. Cost: small. State: done 20 October (LR
    59): `runs` and `floor` in each family, `make families` (31 s for
    five at 1,000 seeds); each falls under its floor with its part
    broken.

48. Starting numbers for the brain with every part on. (20 October;
    cause: LR 55, every part on reads -0.85 +/- 0.59 against LR 54's
    defaults.) Goal 4, the tuning phase. Hypothesis: one or two parts
    carry the cost (by history the posture's lean and `team_rotate`),
    and their weight halved (`w_posture` 0.25; `swap_gap` 0.6) gives it
    back. Proof: each part off from the all-on brain at 12 seeds (the
    reverse of `make switches`), then the halved weights at 48. Cost:
    about 80 min, then 30. State: done 21 October (LR 63), the
    hypothesis not supported, the defaults kept: `make parts` (each
    part off from the all-on brain, 31 parts at 12 seeds) finds one
    part past two errors, the dodge, and it pays (+5.20 +/- 1.91); the
    posture +1.82 and `team_rotate` +0.83 read as paying. The halved
    weights read +0.61 +/- 0.60 at 48 seeds, `landfall_wait` 5 (the
    lowest row) -0.09 +/- 0.46. The bottom of the table at 48: 53.
49. The front read. (20 October; cause: LR 24 and LR 55, the board's
    influence, front and territory are built every second and read by
    nothing.) Goal 4, 12e. Hypothesis: the Expand rung's target picked
    toward the nearest front sector (our sector beside theirs) and the
    guard post of Defend and Turrets at it, blended with today's pick by
    a weight (`w_front`, a starting number from a family), puts tanks
    where the map is contested rather than where the next pillbox is.
    Proof: a family with a board and two teams' tanks, where today's
    Expand drives past the front; the guard census. Cost: a step.
    State: Expand done 20 October (LR 58): `w_front` 0.5 and, since the
    board knew a front at only 2.5 picks a match, `front_memory` 30 s;
    a scenario that fails at 0; the guard -0.14 +/- 0.42 a seat over 48 seeds. The guard posts: 51.
    Done 21 October (LR 61, item 51). Off by default since 24 October
    (LR 75): the three front weights at 0 read +1.13 +/- 0.19 a seat.
50. Allies' goals on the coordination screen (11c). (20 October; cause:
    roadmap goal 3, "not yet: allies' goals"; the board holds them.)
    Goal 3, 11c. Proof: the screen's test shows a teammate's rung and
    target. Cost: a step, the window. State: read 20 October (LR 59): a
    hosting window has shown every allied bot's status under FLEET
    since 15 October; proven by
    `the_screen_shows_an_allys_rung_and_target`. A joining window needs
    the wire: 52.
51. The guard posts at the front. (20 October; cause: LR 58, the rest
    of 49's hypothesis.) Goal 4, 12e. Hypothesis: the Guard rung's post
    (`Commander::post`, the base today) and the rotation's push point
    blended toward the nearest front sector by a weight (`w_front_post`,
    a starting number from a family) meet attacks before they reach the
    base. Proof: a family of a raid on a base with the front known; the
    guard census. Cost: a step. State: done 21 October (LR 61):
    `w_front_push` 0.75 and `w_front_post` 0.5, two weights, not one
    (the post moves 6 tiles at most). The family met the raid beyond
    the base's ring at 85.5% against 50.5% at 0, all of it the push
    point's; the post acts only with a raider at the base, about 8 s a
    match. The guard -0.27 +/- 0.64 a seat over 48 seeds.
    Off by default since 24 October (LR 75); the raid family sets
    `w_front_push` 0.75 itself.
52. Allies' goals in a joining window. (20 October; cause: LR 59, the
    bots think on the host and their goals are not in the
    Observation.) Goal 3, 11c; goal 6. Hypothesis: each bot's status
    code (status.rs, an `Act` and a target) carried to its team in the
    Observation lets every window show the FLEET lines. Needs the wire
    (version 17), which goal 4 must not change: after goal 4, with
    goal 6. Proof: a networked test where a client's screen shows a
    host bot's rung. Cost: a step, the wire. State: idea.
53. The bottom of the parts table. (21 October; cause: LR 63, `kite`
    -1.76 +/- 1.04, `duck` -1.57 and the dodge's `dodge_fire` -1.42
    read below zero at 12 seeds, none past two errors; `landfall_wait`
    -2.03, but halved it read -0.09 +/- 0.46 at 48.) Goal 4, the
    tuning phase. Hypothesis: one of them costs a half point a seat on
    naval.map. Proof: each off at 48 seeds (`PARTS="-kite -duck
    dodge_fire=0" SEEDS=48 JOBS=3 make parts`); a part past two errors
    goes to its family, to find the case it loses. Cost: about 50 min
    for the three. State: done 21 October (LR 64), the hypothesis
    not supported, the defaults kept: at 48 seeds `kite` off -0.94
    +/- 0.77, `duck` off +0.12 +/- 0.60, `dodge_fire` 0 -0.19 +/-
    0.58; none past two errors. The kite's lean: 54.
54. The kite counted. (21 October; cause: LR 64, `kite` off reads
    -0.94 +/- 0.77 at 48 seeds, and the meter counts no kiting.) Goal
    4, the tuning phase. Hypothesis: the kite acts seldom on naval.map
    and its lean is noise; if it acts often, the seconds it holds a
    tank out of the fight are what it costs. Proof: a meter of seconds
    kiting and kills won and lost while kiting, read in a 12-seed
    census; then, if it acts, its numbers (`kite_margin`, `kite_in`)
    in a family of a duel. Cost: a step. State: done 21 October (LR
    65): `meter::kite`, seconds alive by kite step; the trial seat
    kites 4.7% of its seconds alive, about 114 s a match, 62% of it
    holding past the target's reach and 9% stepping in. The hold: 55.
55. The kite's hold in a duel. (21 October; cause: LR 65, the kite
    acts about 114 s a trial match and spends 62% of it holding past
    the target's reach, 9% stepping in.) Goal 4, the tuning phase.
    Hypothesis: the hold waits for a window that seldom opens, and a
    shorter wait (a smaller `kite_spare`, a nearer `kite_in`) scores
    more in a duel without losing more tanks. Proof: a scenario family
    of one tank against one at its reach, scored by hits given and
    taken, swept over the kite's numbers; the census at 48 for a
    number the family moves. Cost: a step. State: done 21 October (LR
    66), the hypothesis not supported, the defaults kept: the kite is
    the rally's (1,092 of 1,187 s); a family of a duel in the open
    (scenarios take `pings` and `outscores`) is won 63.0% with the
    kite, 51.5% without; its numbers on a flat top, `kite_spare` 0
    64.0%. Floor 0.55.
56. The bot skill dial. (21 October; cause: Paul, after the autopilot:
    "the game is hard"; `--rookies` is a yes or no, and in a teamed
    match, `make run`'s, it reached no bot.) Goal 4's either/or rule;
    PLAYABILITY item 9. Hypothesis: one weight, `skill`, blending each
    of a rookie's traits by how much, gives a dial whose win rate falls
    steadily, with no default changed. Proof: the duel family swept
    over the Commander's skill; every family's count unchanged at 1.
    Cost: a step. State: done 21 October (LR 67): the duel 63% at 1,
    52% at 0.75, 24.5% at 0.6, 7.8% at 0.5, 0 under; `--skill`,
    `SKILL=`, the bots against the person only.
57. The territory read. (21 October; cause: 12e, "territory read by
    nothing"; LR 9, Defend when there is "threat in our territory".)
    Goal 4, 12e. Hypothesis: a hostile on the side's held ground (the
    influence of its works alone) beyond the base's alarm, counted
    toward Defend, with the guard sent to the raided outlying work,
    defends ground the base's alarm does not reach. Proof: a family of
    a raid on an outlying pillbox while the team is away; the census.
    Cost: a step. State: done 21 October (LR 68): `w_defend_ground` 1;
    the family 100% against 0% at 0; the census -0.36 +/- 0.27; the
    guarded-base raid 85.5% to 81.8%, above its floor.
58. A dedicated census machine. (22 October; cause: LR 71, 3.4
    CPU-hours run in 2 h 45 min at a third of a core a job; Paul, "I
    can put you on a server".) Goal 4, 12g. Hypothesis: a census needs
    cores only (5 MB a job), so a many-core machine makes a 200-seed
    reading on every map an hour's work. Proof: LR 71's census again
    on the machine, its time against the estimate (LR 72). Cost: the
    setup. State: the manual (`CENSUS.md`), `RESUME=` and `run.env`,
    `JOBS` from `nproc`, `CLAUDE.md` for a session on the machine,
    done 22 October (LR 72); the machine itself waits on Paul.
    Done 22 October (LR 73): an i7-13700F of 24 threads read LR 71's
    census the same to every digit, about ten times faster.
59. Read sooner: a sequential census. (22 October; cause: LR 72, the
    dodge was settled by seed 20 of 176.) Goal 4, 12g. Hypothesis: a
    sequential test (stop when the reading passes a bound, as chess
    engines' testing frameworks do) spends seeds on close calls only,
    and the rule set first stays honest. Proof: replayed on LR 63 and
    LR 71's logs, it reaches their verdicts with fewer seeds. Cost: a
    step. State: replayed 24 October (LR 78; LR 63 and 71's logs gone,
    44 censuses of LR 72 to 76 in their place): O'Brien-Fleming, eight
    looks, 76% of the seeds, 43 verdicts of 44 (LR 73 `-column` stopped
    out at 100 seeds, inside at 200); not adopted by its rule. Done 25
    October (LR 79): an early stop read again on fresh seeds,
    `LOOKS=8 make census`; false alarms 2.8%, but 106% of the seeds
    and less power on close calls, so an option for large effects,
    not the default.
60. Profiles and their round robin. (22 October; cause: Paul, "we can
    have competitions, and variations of game attitudes and game play
    style ... profiles in a rock paper scissors like game. Cause there
    is no single method that works".) Goal 4, 12h; goal 5. Hypothesis:
    four profiles as weights files (Turtle, Raider, Expander, Navy)
    are not ordered: the round robin's payoff matrix has a cycle past
    two errors on some maps. Proof: `make census` for each ordered
    pair, `MAP=all`, the matrix with its errors; a three-way census
    (three brains, one a team) as a second form. Cost: 12 censuses,
    about 3 h on the machine. State: done 25 October (LR 77): no cycle,
    turtle first (+1.34 +/- 0.39 over the defaults, +1.40 +/- 0.18 on
    400 fresh seeds), folded into the defaults with team_rotate off
    (+1.75 +/- 0.19 together); the old defaults are
    `profiles/classic.weights`.
61. Rotation as a meta-strategy. (22 October; cause: Paul, "Perhaps a
    rotation to strategies is even a meta strategy".) Goal 4, 12h.
    Hypothesis: a brain that mixes the profiles by the matrix's solved
    shares (between matches), or switches on what it reads of the
    opponent (within one), ties or beats every fixed profile. Proof:
    one more row in 60's matrix. Cost: a step after 60. State:
    shelved 25 October (LR 77): the styles are ordered, turtle first,
    no cycle on any map, so a mix can do no better than its best
    member; open again if a style beats turtle somewhere.
62. The guarded-base family after the front read. (25 October; cause:
    LR 76, `make families` at the team_rotate change.) Goal 4, 12e.
    a-raid-on-a-guarded-base reads 70.2% under its 75% floor since
    5899e8e (the front read off, LR 75; 81.8% before). Hypothesis: the
    family's guard leaned out by the front read, as the front scenario
    did, which LR 75 kept on (`w_front` 0.5) for that scenario alone.
    Proof: the family with the old front weights in its toml back over
    its floor, or the floor read again with the front read off. Cost: a
    step. State: done 25 October (LR 80): the family sets
    `w_front_push` to its old 0.75, the push point it was written to
    test, and reads 81.5% +/- 1.9% (326 of 400); every family holds.
    The defaults are unchanged.
63. Each default off again on the new defaults. (25 October; cause:
    LR 77 changed the defaults that LR 76 read each part against.)
    Goal 4. Proof: LR 76's census at the new defaults, team_rotate
    added. Cost: 2 h on the machine. State: done 25 October (LR 81):
    no row past two errors toward a change; the dodge, the posture and
    priced_crossing pay, the rest inside the noise; no default changes.
64. Why atlantic. (25 October; cause: LR 81, atlantic where the board,
    the posture and team_rotate each count most.) Goal 4. Proof: the
    trial team's time a rung and score parts on atlantic against the
    other maps, from LR 81's logs (`scripts/rungs.py`). Cost: an hour,
    no run. State: done 25 October (LR 82): two mechanisms. Rotation
    takes 48% of atlantic's ladder time (elsewhere 3% to 22%), and the
    posture stops atlantic's teams spending on bridges and turrets; the
    board's worth there is the posture's. No default changes.
65. The squad's time by task. (25 October; cause: LR 82, what a bridge
    costs on atlantic.) Goal 4, 12a. A meter line: seconds alive with
    the squad out, by task (each build kind, a road over water a
    bridge, harvest, capture, repair, lift, the walk home). Proof: the
    same census before and after, the same to the digit. Cost: a step.
    State: done 25 October (LR 83); its reading on atlantic is next.
    Done in part 25 October (LR 83): the meter's line. The reading on
    atlantic was never run, and LR 82's rows are of an older game.
66. Rewards in the census score. (25 October; cause: Paul, "improve
    Census with a reward system".) Goal 4. Direct hits, damage to
    hostile pillboxes, neutral and hostile pillboxes taken, kills
    defending a pillbox, and every neutral pillbox taken, each a weight
    in `ScoreWeights`; `CENSUS_REWARDS=0` the score before. Proof: each
    term counted in a test; the census the same to the digit with them
    off. Cost: a step. State: done 25 October (LR 84), at about a
    third of the score (Paul's choice).
67. Personalities. (25 October; cause: Paul: pillbox collectors,
    tight castles, the ambitious, cowboys who spend shells and drones
    on long shots, timid and aggressive plain to see, a defensive front
    line.) Goal 4. Profiles in `profiles/`, and new weights where no
    weight carries the lean (shell and drone spending, neutral
    pillboxes). Proof: each profile's own behaviour visible in the
    meter and its round robin row. Cost: several steps. State: step 1
    done 25 October (LR 85): castle plain to see (built +4.01);
    aggressive dies more but kills no more; timid inside the noise,
    the defaults being turtle already. Next: timid and aggressive made
    stronger with code, the cowboy, the pillbox collector, the front
    line. Step 2 done 25 October (LR 86): the cowboy's spending weights,
    read at +11.64 +/- 0.43 against the old defaults over 400 seeds,
    are the defaults; `steady.weights` keeps the old. The retreat
    weights barely act (`w_smooth` 0.05): timid and aggressive need
    that first.
    Done in part 2 November (LR 127): the pillbox collector, the front
    forward and the cowboy's spend are Expander, Shoshone and Assyria
    among the personas. Timid and aggressive wait on the retreat
    thresholds, which barely act at `w_smooth` 0.05; the defensive front
    line is not built.
68. Pillboxes as Paul describes them. (25 October; cause: the same
    prompt.) Fire slower when damaged; still functional when highly
    damaged; repaired when dragged through forest; fight each other.
    Each a sim change, a rule and a census. State: idea, Paul to choose.
69. The census as a learner. (25 October; cause: Paul, "running
    census and using this like machine learning"; LR 87.) Goal 4.
    In order: the retreat thresholds made to act and a slope screen of
    every weight (dead weights out of every search); a league
    evaluation (classic, steady, each adopted default; Elo from the
    ledger); MAP-Elites over the personalities with `traits.py`'s
    signature as the descriptor; batched search on the 24 threads with
    a two-stage read; weights by map features. Guards: fresh seeds a
    step, a held-out reading with its rule, `make families`, the old
    score beside the rewarded one, every map. Cost: steps of a night
    each. State: planned (LR 87); the first night queued 25 October
    (LR 88): the league row, a slope screen of 16 weights, SPSA on
    the five it ranks first, a held-out read. Read 26 October (LR 88,
    CI-054): no candidate in the screen, the defaults a peak on each
    axis; w_exposure and w_mine never act; SPSA's point passed its
    held-out read at z 2.002 and families, then read +0.09 +/- 0.27
    on fresh seeds: not promoted. Next: why w_exposure and w_mine
    never act; the retreat thresholds; a second held-out read and
    SPSA bounded to the screen's range (proposed, Paul to choose).
    26 October (LR 89, CI-055): Paul chose both. w_exposure is tied
    above w_flank and w_mine rarely beats a mend: neither a bug. The
    second day queued on the census machine (09:21): arms where the
    two can act, a two-stage screen of the 68 weights left, bounded
    SPSA (`BOUND=2`) on the eight largest gaps, two held-out reads.
    The weight ledger, a dashboard of the weights over time. Ideas
    from practice listed (LR 89). The day folded into the run, `make
    converge`, 10:57 (LR 92): a ledger of every census, each weight's
    curve fit to it, trials suggested generation after generation, any
    read past two errors read twice more on fresh seeds. A candidate
    (LR 96): dodge_horizon 2, held out +1.82 +/- 0.27 and +1.66 +/-
    0.29 on 400 seeds each, no map below, families held; for Paul.
    Adopted 26 October (LR 97): the run read it held out ten more
    times (+1.09 to +2.66); Paul accepted; the default is 2 and the run
    restarted on it (18:10).
    A second candidate (LR 104), generation 36 of that run:
    dodge_horizon 1.08 and w_in_range 1.4, held out +1.20 +/- 0.30
    and +1.34 +/- 0.27; families, then Paul. The fleet designed (LR
    104, E): Copal workers pull whole censuses from a queue of files
    on saskatchewan, joined by an identity check; built when the first
    machine is on the network.
    A second machine (LR 105): columbia, i3-N300, 8 threads; the
    identity check passed (the run's binary replays a run's job
    identically apart from timing).
    Carried on in orrery since 28 October (LR 113, LR 118): the fleet
    runs the learner and promotes by itself, and LR 104's candidate
    became the defaults (LR 119); MAP-Elites gave way to the personas
    (LR 127). Open: the retreat thresholds made to act, an Elo table,
    weights by map features.

70. A learned brain. (26 October; cause: Paul, "start training a
    normal AI neural network given our current reward system"; LR
    90.) Goal 4. A Rust-to-Python bridge (`treadcore-gym`, PyO3), an
    egocentric observation and a small action set (drive, gun and its
    lead), shaped rewards annealed to the census's score, behaviour
    cloning from the scripted brain, then PPO against a league of
    scripted and earlier networks; the network run in Rust (ONNX,
    `tract`) as a `Brain` and judged by the census. The sim on CPUs is
    the cost, not the network: more CPUs is the lever, a GPU (Metal or
    CUDA) for the update step. State: a study (LR 90); the design
    redone in Rust with a sensor interface (LR 95: a compass of eight
    sectors by ten channels of signal strength, the body, the brain's
    conclusions as hints, about 100 senses; every action as six heads;
    rewards from driving toward a target up; nine phases each gated
    by a scenario family; evolution strategies on the CPUs first, Burn
    on the 4060 Ti under Ubuntu 26.04 LTS second). Phase 0 done (LR 96):
    the senses (101), a net of 14,068 weights in plain Rust, NetBrain,
    CENSUS_NET; a random team -19.30 +/- 0.36 over 110 seeds; 7.8 us a
    decision. Phases 1 and 3 done (LR 97): senses to 133 (instruments,
    a periscope of four contacts, a Call channel); calls to friends, a
    team's shared queue (`calls.rs`); evolution strategies on threads
    (`learn.rs`, `make train`); nets/phase1.bin goes to an enemy, a
    depot or a pillbox, 999 of 999 held out; nets/phase3.bin also
    kills a still enemy with the gun, 999 of 999. The census: -23.52
    +/- 0.38, below a random net's -20.35 +/- 0.25: it charges what a
    match defends. Next: phase 4, live (hostile pillboxes and an enemy
    that fires back on the grounds), AI-BRAINZ-PLAN.md section 8.
    Guided training planned (LR 98): one scenario file a behaviour in
    scenarios/training/, read by make families (the scripted brain)
    and make train GROUND= (the net) on the same seeds; ten training
    maps in order, maps 4 to 6 next.
    Built 26 October (LR 99): training maps from scenario files, make
    train GROUND=; map 4 learned (93.7%), maps 5 and 6 not yet (92.9%,
    0%); a census of the map 4 net -24.29: every net team dies 18 to
    19 times of 20. Next: survival maps one at a time; or one net head
    inside the scripted brain (proposed, Paul to choose). Paul chose
    the survival maps (LR 100): 7a learned (99.7%); the shell and air
    contacts; the drone head on (the killer was a strike drone); map 7
    44.3%; in a match 0.82 deaths in 3 minutes (was 1.73); the census
    -20.33, level with a random net, +3.96 over the map 4 net. Next:
    maps 8 and 6 with drones, map 5's last 3%. The gauntlet and clips
    (LR 102): nine single decisions read for every net; shortcuts found
    (G5, G6) to become maps; the match reading with damage dealt.
    The school (LR 103, 104): maps 9 and 10 learned in a round each;
    passed maps hold, open maps slip between turns (map 8 78% to 55%),
    the gauntlet unguarded (G8 93% to 32.5%); a high-water mark for
    open maps and the gauntlet as a guard proposed, Paul to decide.
    A fleet: islands, then specialists, then one evolution over the
    fleet (LR 104, E).
    Behaviour cloning (LR 106, 27 and 28 October; cause: Paul, "start
    the behaviour cloning on calber."): the recorder, the Burn trainer
    on calber's 1080 Ti, nets/bc1.bin. Held out it imitates (drive 65.5%
    against 36.5%), and Rust plays it exactly as trained; in the census
    on columbia it reads -2.85 +/- 0.44 below map7, paired: cloning
    alone does not carry into a match. The GPU is not faster for this
    net (6.4 ms a step against the CPU's 5.6); larger batches, the data
    on the card and fewer launches first. Next (LR 107, Paul to
    choose): PPO from the clone, the clone's inputs, or DAgger.
    The trainer made efficient (LR 107, 28 October; cause: Paul pasted
    LR 106 E's list): the recording on the card, one loss for every
    head, the loss read once an epoch. A settled epoch 0.815 s at batch
    4,096 (was 4.3 s), 0.643 s at 32,768, the CPU 4.5 and 5.0 s; the
    rule passed and the learning unchanged. The GPU now wins any run
    of more than about two epochs.
    The fleet records, the card trains (LR 108, 28 October; cause:
    Paul, "deploy everywhere, even on spare cpus. run on cuda."): 1,200
    matches on calber, the Mac and columbia in 14 minutes
    (`scripts/fleet-record.sh`; nasser joined); bc2 on 47 million
    samples in 226 s; the card fastest at batch 32,768. bc2: drive 66.6%
    held out, +3.42 +/- 0.41 over bc1 in the census, level with map7.
    The clones survive and go nowhere. Next, Paul to choose: the
    scripted brain's plan as senses (its next waypoint and goal), or
    PPO from bc2.
    One queue (LR 110, 28 October; cause: Paul, "the orrery should have
    a treadcore trainer ... train all the variables and rotate between
    them"): orrery's fleet-queue and treadcore's planner. The weights'
    trials and the net's rounds in turn, on every spare machine; stop
    adding, collect and stop now, as commands and as orrery buttons. A
    sample run: 70 trials and a net round in five minutes. Next: the
    queue at the real settings; the reward-term weights.
    The queue at full settings (LR 111, 28 October; cause: Paul,
    "continue running census on the fleet"): build/queue/full-1 on
    calber, columbia, nasser and the Mac. In its first 4 h 10 min,
    37,905 games (9,476 hours of play), 1.46 billion thinks, 10.4
    billion seat-ticks, 416 million training sample-steps
    (`scripts/fleet-count.py`). No trial passed both held-out reads;
    castle_inside 8 has 2 of 5 and waits for its last two before it
    joins saskatchewan's candidates. Both net rounds left bc2 the best.
    Orrery takes over training (LR 112 on; cause: Paul, "We no longer
    start training from a make command"). Six steps: families on the
    fleet; one ledger; every other job kind; starting a run from orrery;
    promotion (prepared, Paul approves); the Makefile and documents.
    Step 1 (LR 112): families as a queue job, 8 candidates a job side
    by side; all 42 candidates hold every floor (gen64/best: held
    +2.40 and +2.32, the duel 76% to 84%); castle_inside 8 passed both
    reads twice; a dead host no longer fails the queue (orrery).
    Step 2 (LR 113): orrery holds the orchestration (the plan, view,
    jobs and count scripts moved to orrery's tools/plans/); the fleet
    follows origin/main (each machine fetches, fast-forwards its own
    checkout and builds each commit); history read where weights.rs is
    the same (1,153 rows); a sync every 30 min gathers every machine's
    ledger (3,622 censuses) and converge records; Shutdown Now (finish,
    report, power off, a report of who finished what); saskatchewan
    joined after generation 64; the standing queue grove.
    Steps 3 to 6 (LR 114 to 116): every make target a run of the fleet
    (census, parts, switches, roundrobin, spsa, tune, train, gauntlet,
    clips, school, record, families, promote), each a button; the
    Training view in pages (Fleet, Runs, Found, Net) with the newest
    change and Found Improvement leaderboards; Sessions, a tmux session
    a machine in 6x10; promotion prepared on a branch, approved by Paul;
    the 13 targets gone from the Makefile. The first promotion (gen62/
    best) stopped at a test: every strong candidate trades focus fire
    for shooting the near tank in range. Paul to decide.
    Focus fire a scalar (LR 117; Paul: "Make it a scalar"): focus_blend,
    0 the near tank in range, 1 the wounded one a teammate is on, 0.5
    as before bit for bit (checked); the census reads it. On the way: a
    shared cargo target folder could hand a census another commit's
    binary; CENSUS_BIN, a commit's own binary, closes it.
    Done in part by 4 November: the gauntlet guards every promotion (LR
    143) and crucible's islands evolve on the cards (LR 121, LR 124).
    The school is dormant since 30 October, so maps 5, 6 and 8, the
    high-water mark and PPO wait.

71. A faster census. (26 October; cause: Paul, "adjust the brain to
    simulate much faster"; LR 91.) Goal 4. Speed-ups that keep every
    match the same, checked by a census matching to the character and
    `make families`; then route search, about 40% of the time, which
    changes routes and is read by a census (LR 92). State: 2.6 times
    faster, deployed to the census machine 26 October (LR 91). The
    dodge's forecast along the tank's own route (LR 93): 1.2 times
    faster again, but -6.48 +/- 1.56 on big-lizard, so off; found (a
    boat's own route parts from a search three times as often), fixed
    (ashore only), read again (every map -0.18 +/- 0.37, big-lizard
    +0.58 +/- 0.81, the generated maps +0.51 +/- 0.43) and on by
    default (LR 94); the run restarted on the new defaults.
72. Auto mode. (28 October; cause: Paul, "Should self promote, unless
    we are not in AUTO mode. We should be in auto mode"; LR 118,
    CI-077.) Goal 4 by the fleet: a run's result adopted with its two
    held-out reads; the strongest current candidate whose families hold
    promotes itself; its tests and families on a branch, then main;
    every machine's build checked for its values. State: on; r0019
    promoted grove/w0034, main dc3df01 (LR 119); r0014 and r0015
    adopted.
73. The rotation. (28 October; cause: Paul, "Is there a do one of each
    on rotation method that is the default choice?"; LR 119, CI-078.)
    One of each kind of run in turn, a run active in each of two
    lanes (brain; net), fresh seeds each turn, measurements once per
    set of defaults. State: on; r0020 spsa, r0021 train.
    Bypassed 30 October (orrery's whole-line report, III-G and III-H):
    the rotation holds only the transform, and the A/B versions do the
    sweeps continuously.
74. Machines: a fresh install to a node, from orrery. (28 October;
    cause: Paul, "these steps should be made into the process of
    orrery ... Make then difficult to press"; LR 120, CI-079.) Probe,
    recipes behind a typed confirmation with root typed in a Sessions
    tile, join. State: built; whitewolf (GTX 1080) joined. Next:
    commands by OS; then Media's Ubuntu stick and checklist.
    Done in part 29 October (orrery 4daa764): recipes by OS and errands
    on any machine; Media's Ubuntu stick and checklist wait.
75. A second project for the GPUs: crucible. (28 October; cause: Paul,
    "we want to create a second project to run in cuda ... keep its
    generations within itself"; LR 121, CI-080.) A self-learning loop
    entirely on the card; 419 to 581 M tank-steps a second per card;
    sparring confirmed on whitewolf, short on calber. State: built and
    measured; local repository, no remote yet. Next: orrery's interface
    redesign (projects in the orchestration); crucible islands in the
    queue.
    Its Next done 28 October (LR 123, LR 124): the Projects view, and
    crucible's islands on the GPU lanes; crucible has no remote yet.
76. orrery's interface in treadcore's brushed metal. (28 October;
    cause: Paul, "the interface from treadcore . the styling. thr rows
    and columns of brushed metal"; LR 122, CI-081.) The look: steel,
    metal keys with lamps, black readouts; one header for every view.
    State: done (orrery f82f471). Next: the story (views in the order the
    work goes, a Projects view) and crucible as grove's second job.
    Its Next done 28 October (LR 123, LR 124).
77. orrery's story. (28 October; cause: Paul, "rethink about the
    interface progression. tell a story"; he chose Build, Run, Result;
    LR 123, CI-082.) Five chapters (Machines, Projects, Queue, Results,
    Watch) with their pages in a steel column; a Projects view with
    treadcore and crucible and which machine runs which. State: done
    (orrery f0823ec). Next: crucible as grove's second job.
    Its Next done 28 October (LR 124): crucible is grove's second job.
78. Census to commit. (28 October; cause: Paul, "describe how the
    coefficients get commited back to treadcore ... micro versions ... a
    do it now button ... add crucible"; LR 124, CI-083.) The loop drawn
    (reports/census-to-commit); brain-RID tags; Do it now; older
    candidates re-read; crucible's islands on three GPU lanes; Results
    filtered and scrolled; a bar for every sense and score. State: done.
    Next: the re-reads' verdicts; a GPU arena of treadcore's rules.
    The GPU arena of treadcore's rules done 3 November (LR 138):
    crucible's world islands play by the game's rules. The re-reads'
    verdicts were never written, and the defaults have moved past them.
79. The post-mortem and the plan. (2 November; cause: Paul, "we are on
    max fix mode ... read all the lab reports ... rewrite the entire
    goals and aspirations ... lock physical constraints into a range of
    values ... named personas ... a wingman trained"; LR 127, CI-084.)
    Built: physical ranges in RANGES; the wingman's five numbers as
    weights; eight personas (styles 8 to 15); the escort gauntlets G10 to
    G12 with `station`; `rules::physical()`; the site's Lab Reports page
    and the book `reports/2026-11-02-the-plan/` (sixteen chapters, 106
    references); in orrery, the trade guard on what the score does not
    weigh. State: built; the personas' censuses asked for. Next, in the
    book's order: the economy's stage 1 (a hit pillbox loses its stock,
    game version 5); the game-side slot for a net; fleet messages and a
    wingman stance as elements; the shape watch for the transform; the
    pinned-test lint; a playtest afternoon.
    Done in part by 4 November: game 5, the game-side slot
    (`--brain-file`), fleet messages and `wing_stance`, the shape watch,
    and the lint (redone as LR 147); the playtest afternoon is still to
    hold.
80. The Duelist with world senses. (4 November; cause: Paul, "yes do
    step 2, the duelist with world senses", of orrery's three GPU steps;
    LR 138, CI-087.) Built: style 17, Gladiator, a world champion of
    crucible's islands with its twenty world senses built from what a
    tank sees; `GLADIATOR=file` for the fleet's read of one not yet
    shipped; in orrery, the bridge that reads each new world milestone
    against the shipped one and a Ship press that commits it. State:
    built; read +4.99 ± 2.08 a seat over the hybrid Duelist on every map.
    Next: the bridge's first reads on the fleet once this is on main;
    the Gladiator's own gap to the defaults; a GPU behaviour-cloning
    stage (Paul's step 3), its net and its judge to be chosen.
81. The score counts building and the base. (4 November; cause: Paul,
    "Count Building the score ... well defended pillboxes ... repair rate
    and usefull rate ... workers mining forrests around bases should
    receive reward", every candidate held by the trade guard; LR 139,
    CI-088.) Built: a thing built 0.5; repairs; wood near a base; the
    guns' life, the longest turret, turret kills and their rate; base
    guns ready; SCORE_VERSION, so the fleet reads anew. State: built;
    w8466 reads -0.42 +/- 0.15 a seat under it against the old score.
    Next: the fleet's reads under the new score; whether the guard's
    floors move; the new counts as scenario reward terms.
82. The gate a dial, the clone beside the rules. (4 November; cause:
    Paul, "The gate as a dial", "Islands meet the game's styles", "One
    seat beside the rules"; LR 140, CI-089.) Built: `duel_gate`;
    `SCHOLAR=file`; in crucible, sparring partners in the game's styles;
    in orrery, the clone judged on one seat. State: built; the gate stays
    0 (0.6 reads +1.61 +/- 1.50 over it). Next: the gate at 0.6 read on
    the fleet's 400 seeds; the bridge's reads of champions trained
    against the styles.
83. The boundary as a test. (4 November; cause: Paul, "attack some
    pillboxes while avoiding others ... kite and dance, unless we have
    backup ... a coded set of tests"; LR 141, CI-090.) Built: gauntlets
    G18 to G22; three expectations. State: built; no brain meets them
    (the rules 24, 0, 48, 34, 56%). Next: the styles in the gauntlet;
    the rules taught the five decisions; crucible's arena with a hostile
    and a neutral pillbox.
84. The one that shot at me answered first. (4 November; cause: Paul,
    "Teach the rules the five"; LR 142, CI-091.) Built: `w_shooter` (2),
    the shooter heeded in the target score and in defence. State: built;
    G20 44 to 72%, the census inside the noise. Next: G18, G19, G21, G22.
85. The gauntlet guards every promotion. (4 November; cause: Paul,
    "adjust the floors to be what we have now as sucess, so we can create
    generations from here forwards", "Yes, a guard on promotions"; LR 143,
    CI-092.) Built: GAUNTLET_BRAINS, GAUNTLET_WEIGHTS; in orrery the guard
    and the promotion job's gauntlet; G3 and G8 floors to today's. State:
    built. Next: each floor raised as the rules earn it.
86. Two boundary tests corrected; every floor today's success. (4
    November; LR 144, CI-093.) The rules meet G18 and G19; the nets do
    not, the ring their lesson. Next: G21, G22 taught to the rules; the
    ring as a sense.
87. Alone, the step in stays shallow: `kite_in_alone` 6. (4 November;
    LR 145, CI-094.) G21 24.5% to 35.5%, G22 the same; two designs
    dropped. Next: the ring as a sense for the nets; G22 taught.
88. The ring as a sense, not shown to help. (4 November; LR 146,
    CI-095.) Parked off main. Next: G19's training variance (several
    starts, the best kept); G22 taught to the rules.
89. The tests play a pinned brain. (4 November; LR 147, CI-096.) A
    promotion moves the game and not the unit tests; the families and
    the gauntlet judge the defaults. Next: Paul's word on reading the
    top-level scenario files at the candidate's defaults; G22 taught.
90. A test's text reads over the pinned brain. (5 November; LR 148,
    CI-097.) `Settings::pinned_with`; the fleet's role tests pinned; a
    scenario's switches read over its own brain; `set-defaults.py`
    writes the tactics' true/false fields and switches. The stresses
    now move the choices and the switches as well as the numbers.
    Next: w10040 tried again when main moves; Paul's word on the
    top-level scenario files; G22 taught.

91. Every default a number. (5 November; LR 149, CI-098.) The wingman's
    five defaults written as numbers in the weights table, so a
    promotion can move them; a test holds every default to it. Next:
    w10839 tried again by orrery.
92. The maze and the takeover as tests. (6 November; LR 150, CI-099.)
    Walls in a scenario's terrain; G23 to G28, the S, the 5 and the @
    mazes and three takeovers, read by the rules with floors at today's
    success; the same files' words played on the card by crucible's
    CUDA gauntlet. Next: the GPU's nets toward the rules' shares.
93. The proving ground. (6 November; LR 151, CI-100.) A map of the maze
    and takeover places with a river, bridges and a ring road; A Flame War
    Modified among the prior-art maps; G30 to G33 on the map's places.
94. The Gladiator reads a maze net. (6 November; LR 152, CI-101.) The
    64-in, 6-out champion of crucible's NAV, nav_senses by the map's own
    route, the arcs and the kept numbers, the rules round a wall. Next:
    the bridge reads the maze home's generations; the intrusion dial.
95. The intrusion dial. (6 November; LR 153, CI-102.) w_breach, off by
    default: a storm through the wall when the way in is shut or long,
    the press temper moving its bar. Next: the census finds its value.
96. A wall takes the gun. (6 November; LR 154, CI-103; game 9.) Two
    direct hits open a wall two tiles wide in treadcore, three in
    crucible; the mortar still fells walls; the breach uses the gun.
97. The census's probe seeds. (6 November; LR 155, CI-104.) Eight seeds
    the same for every candidate, on the maps that tell soonest, played
    first. Next: each probe seed's telling read as an exam item's.
98. Two client tests mended. (6 November; LR 156, CI-105.) They read
    the key row and the weight's default from the game as it is.
99. Deployables, settlements and loadouts. (2 December; LR 159, CI-106;
    LAB-REPORT-DEPLOYABLES.md.) Planned in ten phases, D0 to D9: pillbox
    mods and mounts for supply and metal, kill bounties, base calls,
    placement scored against an oracle (G34 to G43), carriers, classes and
    the trailer, settlements and refugees, the net's DEPLOY senses and Build
    head. D0 done; D1 waits for Paul's go.
100. The placement planner and its oracle, D4a. (2 December; LR 160,
    CI-107.) One pillbox placed within about 5% of the best site the oracle
    finds (P1 0.044, P3 0.045). A pair is not (P2 0.25 and 0.27); not
    confirmed, stopped by plan. The oracle runs on the fleet as orrery's
    `placement` kind. Next: Paul's choice, LAB-REPORT-DEPLOYABLES section 13.
101. The castle's road pillboxes by the planner, D4b. (2 December; LR 161,
    CI-108.) `place_scored`, on. Census −0.01 ± 0.02 and the nine
    families hold: confirmed, but the census seldom reaches the road
    pillboxes (53 of 55 seeds identical). The castle census (r0363,
    1800 s): +0.00 ± 0.00, exercised in 1 of 55 seeds; stays on.
102. Metal, the forge and the pillbox's mods, D1, game 10. (2 December;
    LR 162, CI-109.) Forge, `Player::metal`, `Upgrade::Pillbox(Mod)`:
    calibre, plating, autoloader, flak, magazine, with upkeep in shells;
    F7 buys. No bot buys yet. Families f0496: all nine hold, identical
    counts; confirmed. Next: D2 (kill credit, the bounty).
103. A pillbox's kills, D2, game 11. (3 December; LR 163, CI-110.)
    `Event::PillboxKill`, veterancy (+5% damage a kill, up to 3), the
    bounty (8) for a modded pillbox's kill; `turret_kills` exact.
    Families f0498: all nine hold, identical counts; confirmed.
104. The base calls, D3a, game 12. (3 December; LR 164, CI-111.)
    `Event::BaseAlarm`; `answer_base` (0.6). G37 91.5% answered against
    2.5% not. Next: the census `answer_base = 0` and the families,
    then D3b (the rules brain buys mods).
105. Crates, game 13; crucible's endless files. (3 December; LR 165, CI-112.)
    `Crate`, `Event::CrateDropped`/`CrateTaken`, `crate_reach` (10).
    crucible: `endless`, `[[site]]`, `take_pay`, `drops`; trace v4 (40
    floats). Merged 3 December (42ba12d). Paul: "first to the wreck gets
    it" (the reviver too; the revived tank keeps nothing). Census r0365
    (`crate_reach = 0`): +2.71 +/- 1.73 over 55 seeds, inside the noise;
    no gain shown from the detour, the weight Paul's to set. Next: the
    families.
106. Ready before the fight. (3 December; LR 166, CI-113.)
    crucible `READY` (on): home to mend and rearm before a standing
    pillbox, out of a fight, never from one; `ready_goal` in the
    one-net brain. Orrery's P3 house 0 to 80 runs of 96; P4 15, the
    same runs; P5 pillboxes 32 to 68. Found: `CLEARANCE` triples a GPU
    generation's cost (30.9 s to 90.8 s), NEAR a third more. Next: the
    route worked out again only on a new cell (Paul's word); P1 to P5
    into training.
107. The route's cost. (3 December; LR 167, CI-114.) crucible
    `ROUTE_NEAR_ONLY` (on): the hull's test asks each obstacle only along
    its own stretch of the line; the bend kept until it can change. Same
    answers to the bit; a GPU generation 44% faster (boburner 194 s to
    108 s). A kept route was tried and dropped (slower through turns).

108. The lock: SENSES-71, the anchor and the challenger. (4 December;
    LR 168, CI-115.) `SPEC-BRAIN-2.md` locks the 71 senses and the flags
    that feed them; M0083 the anchor, calber 4348 the challenger, kept as
    `TCNET2` by orrery. Next: brain-3 pins crucible's source (L3); the
    sense census and the compass's test (E1, E4).

109. The census's switches, and the anchor's first census. (4 December;
    LR 169, CI-116.) A census build (`R_CENSUS=1`) plays a net with its
    senses altered and pairs it against itself; acceptance proved on
    boburner. M0083: body 0.34, memory 0.18, rays 0.15; T3 rests on the
    compass. Next: the challenger's census, E3, E2 (Paul's ranges).

110. ATTEND on the card. (4 December; LR 170, CI-117.) `R_ATTEND=1`:
    latent attention over the senses, ATTEND-plus 8,298 genes, every MLP
    expanded as read. On boburner: M0083 expanded plays as itself (24 of
    24), parity 1.92e-6, 1.37 times a generation. Next: Paul's range for
    the temperatures (D4), then the two-week trial on boburner (T1).
111. G17's deposit within reach. (20 December; LR 171, CI-119.) 16 tiles
    from the port, not 28: the guard held 21 candidates with `ore_reach`
    20 on it. Next: whether a scenario should pin a tuned reach at all.
112. The Pilot keeps its bubble up. (20 December; LR 172, CI-120.) Its
    interceptors launched as a reflex: +5.31 a seat. Next: what the net
    is paid in orrery's evolution, by its own seats (fit=seat).

## Sequencing

```
goal 1 (0 to 9) ── goal 2 (10) ── goal 3 (11a 11b 11h; 11c 11d 11e 11i left)
                                      │
                                      └── goal 4: 12a ── 12b ── 12c ─┬─ 12d ─┬─ 12f ── 12g ── 12h
                                                                     └─ 12e ─┘
goal 5 (11f 11g 11j) after 12c, so the numbers are tuned with the weights
goal 6 when the Actions pause lifts
```
