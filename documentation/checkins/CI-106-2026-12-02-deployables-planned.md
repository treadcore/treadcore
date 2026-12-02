# Deployables, Settlements and Loadouts, Planned

**Check-in report CI-106.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair. 2 December 2026.
Companion records: `LAB-REPORT-BRAIN.md` section 159;
`LAB-REPORT-DEPLOYABLES.md`; journal 0134.

---

## Abstract

A plan in ten phases, D0 to D9, for upgrades to pillboxes and other
deployables, kill rewards, base calls, placement taught by gauntlets and
scored against an oracle, carriers, settlements and refugees, tank classes,
a towed trailer, and the net widened to choose them. A transcript on
layered naval point defence is mapped onto pillbox mounts. No code changed.

## I. Intent

Paul's prompt, word for word:

> hi. we want to create upgrades. and ways to get rewards on upgrades. and a way to train the neural net with rewards and game score because these upgrades will get kills. we need to create a harness tests and configurations of specific map gaulets which is like training the net to place good positions like in a tower defense game. the tower defense game placement of these additional pillbox upgrades using  resources and currency. design a system, and expand the net sensor input and output which that the tank bot ai brainz can set a goal of upgrading to these various systems. And the logisitic systems to keep them alive. we might need to get some workers, and fun animated cralwer workers or jump pack quadcopter delivery . We need perhaps metal from refieneryies or forges . we need the expansion of the settlements. a well defended settlement is atttractive. refugees flee to the settlements when they are stranded and they work in the industry making refill . the following is a transcript of workng deployments of pillbox and battleship defense dysstems. Do not do a bunch of research, just adapt treadcore to have deployable systems. like perhaps a draggable tralior, if your tank has tow capabilitty,. we want ways that teams spawn with different classes of tanks, kinda like meachwarrior where you choose your loadout. write a lab report about these additions. in fact, each lab report like like this is a big task to be planned. Please write the lab report in phases, sdtarting with your inteded goals and architecture apprach to get this. look at the transcript for ideas of waht systems to allow them t o be upgraded so now our pillboxes acan have the tanks ui request for upgrades which then the tank respons to base demands, when its under attack. like a help warning system, and to consider the changes it will have to orrery. first pull orrery and treadcore, alsowas work syncronously, never make a background agent. compress and write memory to disk incase of a system crash, in fact after each step, update or write a newly created on subject lab report about what was changed and why, goals architecture. git ommandts. game balance, user interatctions, how the user is expected to play it, what the gaulet trains the brainz and has a function that detects optiaml placement and most kills. Perhaps we have good deployment, and review improvement how to incorporate this into a working brainz and a working neural net. how to emerge this into an expanded sensor and output net.

Then, in a second message: "Here is the transcript." It is Pacific Deterrent,
"The U.S. Navy's Phalanx Replacement Is Finally Here!", YouTube, 30
November 2026, with automatic captions. It is summarised in the subject
report, section 4.9, and not copied here.

Then, Paul's answers: "weapons can stack, but you need logistics to support them. yes. tank crew refugees when tank dies, or at least when it does not get revivied. explain more about 3. i don't understand the question. i just want to verify that we thought about creating a system where the placement of the pilbox and its upgrades can be optimized. we can take a best case soltution now,"

## II. Decision log

| Decision | Cause |
| --- | --- |
| A subject report of its own, with LR 159 pointing to it | "a newly created on subject lab report"; the brain's report is one section per step |
| A plan, with no code | "write the lab report in phases, starting with your intended goals and architecture" |
| Build on supply, `Buy`, `Tow`, Defend pings, `Request`, smelters and carriers | they exist (games 6 to 8, PROPOSAL-UPGRADES); "do not do a bunch of research, just adapt treadcore" |
| "Line" class equals today's tank | the census must stay comparable to every run before it |
| New senses and head appended, the head masked | the LR 97 rule (`Net::widen`); the Squad head's precedent (LR 131) |
| ~~One weapon a mount~~, then **weapons stack on hardpoints, limited by feed** | first the transcript (SeaRAM on the Phalanx's mount); then Paul: "weapons can stack, but you need logistics to support them" |
| Refugees are a crew not revived within `DOWNED_TICKS` | Paul: "tank crew refugees when tank dies, or at least when it does not get revived"; the revive window exists (rules.rs) |
| A build planner, greedy by value per cost, checked by the oracle's beam search | Paul: "verify that we thought about ... placement of the pillbox and its upgrades can be optimized. we can take a best case solution now" |
| Fratricide not adopted | pillboxes never fire on their own side today; it would be a rule change nobody asked for |
| Placement oracle as an exhaustive replay of candidate tiles | "a function that detects optimal placement and most kills" |
| Choices as weights (`w_answer_base`, `w_layer_cheap`, `w_place_scored`, ...) | either/or is a scalar |
| No commit | commit only when Paul asks |
| Memory note written before the report | "write memory to disk in case of a system crash" |

## III. Method

`git pull --rebase` in treadcore (to 87efec4) and orrery. Read
PROPOSAL-UPGRADES.md, LAB-REPORT-PILLBOYS.md, `treadcore-sim/src/lib.rs`
(the types and commands), `treadcore-brain/src/net.rs` and `senses.rs`
(the heads and the sense blocks), `scenarios/gauntlet/*.toml`, and orrery's
`tools/plans/treadcore.py` (the nightly gauntlet). Wrote the plan, then
added its section 4.9 from the transcript.

## IV. Results

`LAB-REPORT-DEPLOYABLES.md`: 9 goals, 10 phases, 10 new gauntlets
(G34 to G43), a DEPLOY block of 32 senses and a Build head of 6 choices.
No tests were run, because no code changed.

## V. Discussion

Most of the request already has a foothold in the game: the economy of
games 6 to 8, towing, pings and the improvement slot. What is new is metal,
mounts, the placement scorer, settlements and classes. The transcript's
best lesson for the game is cost exchange and magazine depth. A defence
should be cheap where the threat is cheap, and it must be fed, which ties
the upgrades to the logistics instead of only enlarging numbers.

## VI. What is not built

Everything: phases D1 to D9. Four questions are open for Paul (the
report's section 12).
