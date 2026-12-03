# A Pillbox's Kills (D2)

**Check-in report CI-110.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, and a Claude Code session on the Mac
driving orrery. 3 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 163;
`LAB-REPORT-DEPLOYABLES.md` section 13; journal 0138.

---

## Abstract

Game 11 gives a pillbox credit for its kills. It names the kill
(`Event::PillboxKill`), grows the pillbox a veteran (+5% damage a kill,
up to three), and pays a bounty of 8 supply for a modded pillbox's
kill. The ledger's turret kills are now exact.

## I. Intent

Paul's prompt, word for word:

> more. continue. next

(In the plan Paul agreed to, from his first request: "rewards for
kills made by upgraded deployables".)

## II. Decision log

| Decision | Cause |
| --- | --- |
| A new event, not a field on `TankDestroyed` | 25 matches across five crates name its fields |
| The kill detected in `step_pillboxes`: alive before the shot, dead after | no change to `damage()`'s signature or its other callers |
| The bounty only for a modded pillbox | the kill already paid `SUPPLY_KILL` to the owner; Paul's words name upgraded deployables |
| Veterancy as damage, on every pillbox | a pillbox's shot always hits; the crew's skill is the pillbox's, modded or not |
| Kept on capture and tow, lost on lift | as D1's mods |
| `turret_kills` from the event | the guess could miss a kill or count the owner's tank's |
| `GAME_VERSION` 11 | a rule change |
| The families as the guard | veterancy changes bot games; a census cannot compare two games |

## III. Method

`cargo test --release --workspace`. The new sim test plays a bare and a
modded pillbox against a tank with 1 armor at 5 tiles. The families on
the D2 commit run on the fleet: the queue's defaults@COMMIT job.

## IV. Results

The workspace passes: the sim's 73 (one new), the brain's 185, the
client's and server's 52. Families: f0498 (defaults@9a94ee2, 90c0a2c with the line's replayed r0362 weights, saskatchewan-2) against f0496: all nine hold, every count, percent and error identical. The rule is met. Identical counts cannot tell "no effect" from "never exercised": a family seldom lasts to a pillbox's first kill and its next shot.

## V. Discussion

D2 is the first deployables phase that changes a game bots play,
though mildly: only pillboxes that have killed hit harder. The bounty
waits on D3, when the rules brain buys mods.

## VI. What is not built

`w_fit_spent` (D3); the base's alarm and bots buying (D3); carriers (D5).
