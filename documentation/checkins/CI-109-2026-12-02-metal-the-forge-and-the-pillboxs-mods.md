# Metal, the Forge and the Pillbox's Mods (D1)

**Check-in report CI-109.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, and a Claude Code session on the Mac
driving orrery. 2 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` sections 161 (addendum) and 162;
`LAB-REPORT-DEPLOYABLES.md` section 13; journal 0137.

---

## Abstract

The first rule phase of the deployables plan (game 10): a forge makes
metal from ore, and a pillbox takes five mods (calibre, plating,
autoloader, flak, magazine) bought for supply and metal, with upkeep in
shells. On the fleet at the same time, the castle census for D4b read no
measurable effect (+0.00 ± 0.00, exercised in 1 of 55 seeds).

## I. Intent

Paul's prompts, word for word:

> do both, census on the fleet and start D1

> git push pull gcommit . when its good. lab reports.

## II. Decision log

| Decision | Cause |
| --- | --- |
| The castle census through the Mac session, `adopt=no` | a read, never a promotion; the fleet is minutes against hours here |
| Both sides carry 70561c4's values for the four weights auto had just promoted (r0362) | the queue builds the line; pinning a commit would change its config |
| Metal on the seat (`Player::metal`), spent from the side | supply works so already |
| The forge pays straight into the store | carriers are D5's |
| Install at once, by the buying tank, within `MOD_REACH` = depot reach + 6 | as the depot's stores are bought; a quad's delivery is D5's |
| Upkeep only on the gun's mods, and they work only while fed | a pillbox's shot was free; a cost on every shot would have changed every bot game; this way a bare pillbox is today's |
| Plating installs at full health | a bought level should be felt at once |
| Radar deferred to D3 | it is the base alarm's sensor; nothing to feed until then |
| Lifting dismantles, towing and capture keep | `carrying` holds only health; a towed pillbox is the same entity; capturing upgrades is a risk the upgrader takes |
| No scenario switch | nothing comes into a game unless built or bought, and no bot does |
| F7, the first affordable of calibre, plating, autoloader, magazine, flak | one key a person can press beside a pillbox; the works tab is the HUD pass |
| `GAME_VERSION` 10 | a rule change; the fleet counts reads only on today's game |

## III. Method

Census r0363 (boburner): trial `place_scored = 0` against the defaults,
both with `dodge_clear = 2.5; focus_cap = 2; site_poor = 0.5;
w_pos_expand = 0.4`; MAP the five castle maps (constanine,
flame-war-modified, fortressisles2, fortressislesx, proving), 1800 s, 55
seeds × 3 games, 3 respawns.

D1: `cargo test --release --workspace`. Four new sim tests (forge; every
mod's price and effect; refusals; calibre's reach and upkeep). The
families: f0496, defaults@4ab3f8b (aa0dc28 plus auto's replayed r0362 weights, saskatchewan-2) against f0491, defaults@57829c9 (the same weights without D1). The queue cannot run families on an overlay, so the rule was restated before the run to this pair, which differs only by D1's code.

## IV. Results

Castle census: +0.00 ± 0.00; constanine +0.02 ± 0.02 (one seed,
15df386495, a game 89 s longer); the other four 0.00. Castles held by
the trial team in 134 of 165 games.

D1: The whole workspace passes: the sim's 72, the brain's 185 (17 ignored, as before), the client's and server's 52.

Families f0496 against f0491: all nine hold, every field identical (duel 251/400, naval islet 400/400, guarded base 281/400, held ground 400/400, rolling one shell 997/1000, rolling two 993/1000, standing one 1000/1000, standing two 997/1000, ready gun 795/1000). Confirmed by the rule written before the run.

## V. Discussion

The castle census settles D4b: the planner's road sites do no harm and
almost never matter, because a castle's road pillboxes come late and
seldom see a fight. D1 is built so that it changes nothing until someone
buys: its worth will be read in D3, when the rules brain buys mods and a
census can compare a side that does with one that does not.

## VI. What is not built

Radar; quad delivery and carriers (D5); the works tab and click to buy
(HUD); the bot buying mods (D3); kill credit and the bounty (D2).
