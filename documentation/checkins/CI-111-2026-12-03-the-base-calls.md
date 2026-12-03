# The Base Calls (D3a)

**Check-in report CI-111.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, and a Claude Code session on the Mac
driving orrery. 3 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 164;
`LAB-REPORT-DEPLOYABLES.md` section 13; journal 0139.

---

## Abstract

Game 12: a pillbox hit by a hostile raises its side's alarm, and the
side's tanks answer it as a call to defend, within a reach that a new
weight sets (`answer_base`, 0.6). Gauntlet G37 isolates the decision:
the rules answer 91.5% ± 2.0% of the time, and 2.5% ± 1.1% when they
do not listen.

## I. Intent

Paul's prompt, word for word:

> more. continue. next

(In the plan Paul agreed to, from his first request: "base help
requests that tanks answer".)

## II. Decision log

| Decision | Cause |
| --- | --- |
| D3 split into D3a (the alarm) and D3b (buying mods) | two decisions, each with its own measure, as D4 was split |
| A rule bump (the plan said none) | the world raises the alarm, so it is a rule |
| `Event::BaseAlarm`, not a world-made `Pinged` | a ping names a player, and a bot skips its own; the owner must hear its own base |
| Pillboxes only | depots take no damage; settlements are D7's |
| One a side every 5 s; level by the hostile tanks near | the plan's numbers; the level is for D3b and the HUD |
| `answer_base` is a share of `ping_defend_reach` | either/or as a scalar; 0 is never, 1 is any defend call's reach |
| Through the rally, with its assignment and crew rules | one path for every call; roles that do not answer calls do not answer this |
| G37 restated after its control passed 78.5% | the tanks lobbed at 26 tiles, and the attacker's capture gave the defender a target |
| G37 floor 0.88 | today's 91.5% less about two standard errors |

## III. Method

G37, the rules: `SCENARIO=<g37 with kind = "commander"> RUNS=200
SEED0=1 [SCENARIO_SET="answer_base=0"] cargo test -p treadcore-brain
--release -- --ignored scenario_many`. The workspace's tests. On the
fleet: a census of `answer_base = 0` against the defaults (55 seeds × 3,
900 s, every map, `adopt=no`); the families on the D3a commit.

## IV. Results

G37: 183 of 200 (91.5% ± 2.0%) answered; 5 of 200 (2.5% ± 1.1%) with
`answer_base = 0`. The first form: 93.0% ± 1.8% against 78.5% ± 2.9%.
The workspace passes: the sim's 74, the brain's 185 (17 ignored), the client's and server's 52. Census: {CENSUS} Families: {FAMILIES}

## V. Discussion

{DISCUSSION}

## VI. What is not built

The red ring and the G key (the HUD pass); `Job::Upgrade` requests and
the rules brain buying mods (D3b); radar.
