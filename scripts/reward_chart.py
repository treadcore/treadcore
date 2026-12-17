#!/usr/bin/env python3
"""reward_chart.py LOG.tsv OUT.png [--seed HEX] -- the score over time, from the census's REWARD_LOG.

Paul, 17 December 2026: "We use this game score with breakdowns like kills and deaths, and keep some sort of time
chart, and the general score goes up due to good activities."

LOG.tsv is what `REWARD_LOG=FILE` makes the census write (treadcore-brain fleet.rs brain_census): a line a seat every
REWARD_LOG_EVERY game seconds, each term of the census's score (ledger.rs score_terms then reward_terms) as it would
stand if the match ended then. This draws one match (the first in the file, or --seed): a panel a team, the team's
score a seat over the match (the heavy line) and its four parts -- fight (win, kills, deaths, direct hits, pillbox
damage, defends), expand (advances, tows, forward builds, stages, entries, raids, mines, sorties, returns,
rotations), hold (ground and castles held, pillboxes taken, all neutral) and build (works, road, repairs, wood, the
guns' life, rate and readiness) -- and under them the team's crates, kills and deaths, counted. Pillow only.
"""
import sys
from collections import defaultdict

from PIL import Image, ImageDraw

GROUPS = {
    "fight": ["win", "kill", "death", "direct hit", "pillbox damage", "defend"],
    "expand": ["advance", "tow", "forward build", "advance stage", "base entry", "raid", "mine hit", "full sortie", "low return", "rotation"],
    "hold": ["held", "castle", "neutral taken", "enemy taken", "all neutral"],
    "build": ["build", "road", "repair", "wood near", "pillbox life", "turret longest", "turret kill", "turret rate", "guns ready"],
}
COLOURS = {"score": (20, 20, 20), "fight": (200, 60, 50), "expand": (50, 110, 200), "hold": (60, 160, 80), "build": (200, 140, 30)}
COUNTS = {"count crates": (230, 130, 20), "count kills": (200, 60, 50), "count deaths": (110, 110, 110)}


def main():
    args = sys.argv[1:]
    seed = None
    if "--seed" in args:
        i = args.index("--seed")
        seed = args[i + 1]
        del args[i:i + 2]
    if len(args) != 2:
        sys.exit(__doc__)
    log, out = args
    lines = open(log).read().splitlines()
    head = lines[0].split("\t")
    rows = [dict(zip(head, l.split("\t"))) for l in lines[1:] if l and not l.startswith("seed\t")]
    if seed is None:
        seed = rows[0]["seed"]
    first = next(r for r in rows if r["seed"] == seed)
    match = [r for r in rows if r["seed"] == seed and r["map"] == first["map"] and r["trial"] == first["trial"]]
    # By team, by second: the mean a seat of the score, each group and each count.
    seats = defaultdict(set)
    sums = defaultdict(lambda: defaultdict(float))
    for r in match:
        t, s = int(r["team"]), int(r["second"])
        seats[t].add(r["seat"])
        sums[(t, s)]["score"] += float(r["score"])
        for g, names in GROUPS.items():
            sums[(t, s)][g] += sum(float(r[n]) for n in names if n in r)
        for c in COUNTS:
            sums[(t, s)][c] += float(r.get(c, 0))
    teams = sorted(seats)
    seconds = sorted({int(r["second"]) for r in match})
    W, PH, CH, M = 900, 260, 110, 60
    H = 50 + len(teams) * (PH + CH + 40)
    img = Image.new("RGB", (W, H), "white")
    d = ImageDraw.Draw(img)
    d.text((M, 12), "the score over time: seed %s on %s, trial team %s (REWARD_LOG; a seat's mean)" % (seed, first["map"], first["trial"]), fill="black")
    x_of = lambda s: M + (W - 2 * M) * s / max(seconds[-1], 1)
    for k, t in enumerate(teams):
        n = len(seats[t])
        top = 40 + k * (PH + CH + 40)
        label = "team %d" % t if t >= 0 else "no team"
        series = {g: [sums[(t, s)][g] / n for s in seconds] for g in ["score"] + list(GROUPS)}
        lo = min(0.0, min(min(v) for v in series.values()))
        hi = max(1.0, max(max(v) for v in series.values()))
        y_of = lambda v: top + PH - (PH - 20) * (v - lo) / (hi - lo)
        d.rectangle([M, top, W - M, top + PH], outline=(200, 200, 200))
        d.line([(M, y_of(0)), (W - M, y_of(0))], fill=(180, 180, 180))
        d.text((M + 4, top + 4), "%s (%d seats): score %.1f at %d s" % (label, n, series["score"][-1], seconds[-1]), fill="black")
        d.text((4, y_of(hi) - 6), "%.0f" % hi, fill="gray")
        d.text((4, y_of(lo) - 6), "%.0f" % lo, fill="gray")
        for j, g in enumerate(["score"] + list(GROUPS)):
            pts = [(x_of(s), y_of(v)) for s, v in zip(seconds, series[g])]
            d.line(pts, fill=COLOURS[g], width=3 if g == "score" else 2)
            d.text((W - M - 70, top + 6 + 15 * j), g, fill=COLOURS[g])
        # The counts beneath.
        ctop = top + PH + 8
        cs = {c: [sums[(t, s)][c] for s in seconds] for c in COUNTS}
        chi = max(1.0, max(max(v) for v in cs.values()))
        d.rectangle([M, ctop, W - M, ctop + CH], outline=(220, 220, 220))
        for j, c in enumerate(COUNTS):
            pts = [(x_of(s), ctop + CH - (CH - 10) * v / chi) for s, v in zip(seconds, cs[c])]
            d.line(pts, fill=COUNTS[c], width=2)
            d.text((W - M - 110, ctop + 4 + 15 * j), "%s %d" % (c.replace("count ", ""), cs[c][-1]), fill=COUNTS[c])
        d.text((M + 4, ctop + 4), "the team's counts, summed", fill="gray")
    for s in range(0, seconds[-1] + 1, 60):
        d.text((x_of(s) - 8, H - 16), "%d s" % s, fill="gray")
    img.save(out)
    print("wrote %s: %d teams, %d samples" % (out, len(teams), len(seconds)))


if __name__ == "__main__":
    main()
