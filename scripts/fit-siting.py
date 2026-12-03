#!/usr/bin/env python3
"""Fit the planner's weights (siting.rs SiteWeights) to the placement oracle.

LAB-REPORT-DEPLOYABLES 5.2b, level 3, phase D4a. Reads OUT/placement-sites.tsv, which `PLACEMENT=1`
writes: every site the oracle measured, with what it was worth (kill-equivalents, mean and error)
and the planner's five terms for it. For each choice of the weights on a grid, the planner's pick
in each case (a file and one of its pillboxes) is the measured site its weighted terms rank first;
its regret is (best measured - the pick's) / best measured. The fit is the least mean regret, ties
to the weights nearest today's.

cover is the unit (1). overlap and dwell are inside cover and cannot be moved from the table.

The weights are fitted on few cases, so the fit is also read leaving each file out: fitted on the
others, the regret on the one left out. A fit that holds only on what it saw is not taken.

    python3 scripts/fit-siting.py [build/train/placement-sites.tsv]
"""
import csv
import itertools
import sys
from collections import defaultdict

TODAY = {"support": 0.15, "sight": 0.1, "feed": 0.1, "exposure": 1.0, "guard": 0.5}
GRID = {
    "support": [0.0, 0.15, 0.3, 0.6],
    "sight": [0.0, 0.1, 0.2, 0.4],
    "feed": [0.0, 0.1, 0.2, 0.4],
    "exposure": [0.0, 0.5, 1.0, 1.5, 2.0, 3.0],
    "guard": [0.0, 0.25, 0.5, 1.0, 2.0],
}
NAMES = list(GRID)


def read(path):
    cases = defaultdict(list)
    with open(path) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            t = [float(r.get(k) or 0.0) for k in ("cover", "support", "sight", "feed", "exposure", "guard")]
            cases[(r["file"], int(r["pillbox"]))].append((t, float(r["worth"]), r["planned"] == "1", (r["x"], r["y"])))
    return cases


def value(t, w):
    return t[0] + w["support"] * t[1] + w["sight"] * t[2] + w["feed"] * t[3] - w["exposure"] * t[4] + w["guard"] * t[5]


def regret(sites, w):
    best = max(s[1] for s in sites)
    # The first measured of the highest value: the oracle wrote them in the planner's order.
    pick = max(range(len(sites)), key=lambda i: (value(sites[i][0], w), -i))
    return (best - sites[pick][1]) / best if best > 0 else 0.0


def distance(w):
    return sum(abs(w[k] - TODAY[k]) for k in NAMES)


def fit(cases, keys):
    best = None
    for combo in itertools.product(*(GRID[k] for k in NAMES)):
        w = dict(zip(NAMES, combo))
        r = sum(regret(cases[c], w) for c in keys) / len(keys)
        score = (round(r, 6), distance(w))
        if best is None or score < best[0]:
            best = (score, w)
    return best[1], best[0][0]


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "build/train/placement-sites.tsv"
    cases = read(path)
    keys = sorted(cases)
    print("case                          today   fitted")
    w, r = fit(cases, keys)
    for c in keys:
        print("%-28s  %.3f   %.3f" % ("%s/%d" % c, regret(cases[c], TODAY), regret(cases[c], w)))
    print("mean regret: today %.3f, fitted %.3f" % (sum(regret(cases[c], TODAY) for c in keys) / len(keys), r))
    print("fitted: " + ", ".join("%s %.2f" % (k, w[k]) for k in NAMES))
    files = sorted({c[0] for c in keys})
    if len(files) > 1:
        print("leaving each file out (fitted on the others, read on it):")
        for f in files:
            train = [c for c in keys if c[0] != f]
            test = [c for c in keys if c[0] == f]
            wf, _ = fit(cases, train)
            print("  %-26s regret %.3f  (%s)" % (f, sum(regret(cases[c], wf) for c in test) / len(test), ", ".join("%s %.2f" % (k, wf[k]) for k in NAMES)))


if __name__ == "__main__":
    main()
