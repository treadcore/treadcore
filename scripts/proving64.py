#!/usr/bin/env python3
"""proving64.py [--level N] [OUT.map] -- the small proving ground: 64 x 64, every feature of the game, a curriculum.

Paul, 17 December 2026: "Maybe we can try to create a very specific small 64 x 64 map with all the features. The
issue, though, is it forces near combat, which is good and bad. ... Place a crate behind an explodable wall, such that
access to the crate is rewarded, and place crates along the path to promote fighting, and rewards seen by both. The
world should spawn with crates and walls, a small count of depots and pillboxes, little water (mostly a river with an
S turn), trees everywhere; refinery and all things near. In fact all starting positions should have a collection of
resources and a base." And: "Those hand-holds are like bumper lanes in bowling: we want to start really easy by making
trails of rewards such that quick expansion is rewarded, in addition to fighting with the direct cannon (attrition
scenarios)."

THE GROUND, turned half round on its centre (a seat's place is the same as the seat's across from it; the two
northern bases are each other's mirror, so only the river's S tells the halves apart):
  four bases, one in each corner: a depot (the seat's own), a power plant, a smelter beside two ore deposits, a
      refinery beside an oil well, all on pads within a dozen tiles of the depot; five starts round it;
  the river, two tiles wide, north to south in an S, crossed by three bridges (the north and south ring roads, and
      the centre road);
  a ring road round the middle, a centre road west to east, and two spokes north to south;
  two neutral depots on the centre road, four neutral pillboxes (beside the ring's two bridges, and on its west and
      east sides);
  four caches, one in each quarter: a crate rich in shells and stores inside a ring of wall with no gate -- a wall
      falls to the gun, so the crate is paid to the tank that breaks in;
  the prize crates on the roads between the bases and by the centre bridge, where both sides see them;
  the meeting ground: the centre road's open field each side of the centre bridge, no trees, for the direct cannon;
  forest everywhere else, in clumps a tank can drive through slowly and a flat shot cannot cross.

THE BUMPERS (--level): trails of small crates (a shell and an ore each) from each base out to its nearest neutral
depot, pillbox, cache and the meeting ground, along the way a tank drives. Level 3 lays one every 3 tiles, 2 every 5,
1 every 8, 0 none. The caches, the prize crates and the rest of the ground are the same at every level. The checked-in
maps/proving64.map is level 2; a trainer lowers the level as the net needs the trail less (docs/reward-ledger.md,
"Bumpers").

Starts are in seat order and grouped as the census's teams are (treadcore-brain fleet.rs TEAMS): team 0's five seats
(0, 4, 7, 8, 9) in the north-west, team 1's (1, 5, 10, 11, 12) in the north-east, team 2's (2, 6, 13, 14) in the
south-east, and seat 3 (team 2's last) with seat 15 (the aggro bot) in the south-west. Seats 0 to 3 are one a corner,
so a four-seat match is one a base.
"""
import math
import random
import sys
from collections import deque

N = 64
SPACING = {0: 0, 1: 8, 2: 5, 3: 3}


def main():
    args = sys.argv[1:]
    level = 2
    if "--level" in args:
        i = args.index("--level")
        level = int(args[i + 1])
        del args[i:i + 2]
    if level not in SPACING:
        sys.exit("--level is 0, 1, 2 or 3")
    out = args[0] if args else None
    text = build(level)
    if out:
        open(out, "w").write(text)
    else:
        sys.stdout.write(text)


def rot(x, y):
    """A tile turned half round on the map's centre."""
    return N - 1 - x, N - 1 - y


def rotp(x, y):
    """A place (a point, not a tile) turned half round."""
    return N - x, N - y


def build(level):
    rng = random.Random(0x64_1217)
    G = [["." for _ in range(N)] for _ in range(N)]

    def put(x, y, c):
        if 0 <= x < N and 0 <= y < N:
            G[y][x] = c

    def at(x, y):
        return G[y][x] if 0 <= x < N and 0 <= y < N else "~"

    # ---- the forest, in clumps (value noise), mirrored west to east in the north half
    L = 9
    lat = [[rng.random() for _ in range(L + 2)] for _ in range(L + 2)]

    def noise(x, y):
        fx, fy = x / 7.0, y / 7.0
        x0, y0 = int(fx), int(fy)
        tx, ty = fx - x0, fy - y0
        s = lambda t: t * t * (3 - 2 * t)
        a = lat[y0][x0] + (lat[y0][x0 + 1] - lat[y0][x0]) * s(tx)
        b = lat[y0 + 1][x0] + (lat[y0 + 1][x0 + 1] - lat[y0 + 1][x0]) * s(tx)
        return a + (b - a) * s(ty)

    for y in range(N // 2):
        for x in range(N):
            xm = min(x, N - 1 - x)
            if noise(xm, y) + 0.15 * rng.random() > 0.62:
                G[y][x] = "T"

    def clear(x0, y0, x1, y1):
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                if at(x, y) == "T":
                    put(x, y, ".")

    def mirror_clear(x0, y0, x1, y1):
        clear(x0, y0, x1, y1)
        clear(N - 1 - x1, y0, N - 1 - x0, y1)

    # ---- the bases' clearings, the meeting ground's field, the caches' yards
    mirror_clear(1, 1, 15, 15)
    clear(22, 27, 41, 31)
    mirror_clear(12, 16, 20, 24)

    # ---- the river: two tiles wide, an S (east in the north half, west in the south half, by the turn)
    for y in range(N // 2):
        c = 31.5 + 7.0 * math.sin(2 * math.pi * (y + 0.5) / N)
        r = int(round(c))
        put(r - 1, y, "~")
        put(r, y, "~")

    # ---- roads: over the river, a bridge
    def road(x0, y0, x1, y1):
        n = max(abs(x1 - x0), abs(y1 - y0))
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i // max(n, 1), y0 + (y1 - y0) * i // max(n, 1)
            put(x, y, "+" if at(x, y) in "~+" else "=")

    road(3, 10, 60, 10)       # the north ring road (the south one by the turn)
    road(10, 3, 10, 31)       # the west ring road's north half (the east's south half by the turn)
    road(53, 3, 53, 31)       # the east ring road's north half
    road(10, 31, 53, 31)      # the centre road (two wide once turned)
    road(21, 11, 21, 30)      # the spokes
    road(42, 11, 42, 30)

    # ---- the bases: the north-west's laid out, the north-east its mirror
    def base(mirror):
        def X(x):
            return N - 1 - x if mirror else x
        for y in range(5, 8):
            for x in range(5, 8):
                put(X(x), y, "D")
        for (x, y) in ((3, 3), (13, 3), (3, 13)):
            put(X(x), y, "_")
        road(X(8), 6, X(10), 6)

    base(False)
    base(True)

    # ---- the caches: a ring of wall, no gate, a crate inside
    def cache(cx, cy):
        for y in range(cy - 2, cy + 3):
            for x in range(cx - 2, cx + 3):
                edge = abs(x - cx) == 2 or abs(y - cy) == 2
                put(x, y, "W" if edge else ".")

    cache(16, 20)
    cache(N - 1 - 16, 20)

    # ---- the south half: the north half turned
    for y in range(N // 2, N):
        for x in range(N):
            sx, sy = rot(x, y)
            G[y][x] = G[sy][sx]

    # ---- the places, north half first; each turned for the south
    def pt(x, y, mirror):
        return (N - x if mirror else x, y)

    homes = []  # (corner name, depot place, starts, structures, deposits, wells)
    starts_nw = [(8.5, 8.5), (3.5, 9.5), (9.5, 3.5), (12.5, 8.5), (8.5, 12.5)]
    for corner, mirror in (("nw", False), ("ne", True)):
        homes.append({
            "corner": corner,
            "depot": pt(6.5, 6.5, mirror),
            "starts": [pt(x, y, mirror) for x, y in starts_nw],
            "structures": [(pt(3.5, 3.5, mirror), "power"), (pt(13.5, 3.5, mirror), "smelter"), (pt(3.5, 13.5, mirror), "refinery")],
            "deposits": [pt(13.5, 5.5, mirror), pt(15.5, 3.5, mirror)],
            "wells": [pt(5.5, 13.5, mirror)],
        })
    for h, corner in ((homes[0], "se"), (homes[1], "sw")):
        homes.append({
            "corner": corner,
            "depot": rotp(*h["depot"]),
            "starts": [rotp(*p) for p in h["starts"]],
            "structures": [(rotp(*p), k) for p, k in h["structures"]],
            "deposits": [rotp(*p) for p in h["deposits"]],
            "wells": [rotp(*p) for p in h["wells"]],
        })
    nw, ne, se, sw = homes
    # Seats: 0 nw, 1 ne, 2 se, 3 sw, 4 nw, 5 ne, 6 se, 7 8 9 nw, 10 11 12 ne, 13 14 se, 15 sw.
    order = [(nw, 0), (ne, 0), (se, 0), (sw, 0), (nw, 1), (ne, 1), (se, 1), (nw, 2), (nw, 3), (nw, 4), (ne, 2), (ne, 3), (ne, 4), (se, 2), (se, 3), (sw, 1)]
    starts = [h["starts"][k] for h, k in order]

    # The north ring road's bridge, for the pillbox beside it.
    bx = min(x for x in range(N) if G[10][x] == "+")
    neutral_depots = [(16.5, 28.5)]
    pillboxes = [(bx - 2.5, 12.5), (12.5, 24.5)]
    prizes = [(28.5, 10.5), (46.5, 10.5), (10.5, 18.5), (53.5, 18.5), (26.5, 31.5)]
    caches = [(16.5, 20.5), (N - 16 + 0.5 - 1, 20.5)]
    for p in list(neutral_depots):
        neutral_depots.append(rotp(*p))
    for p in list(pillboxes):
        pillboxes.append(rotp(*p))
    for p in list(prizes):
        prizes.append(rotp(*p))
    for p in list(caches):
        caches.append(rotp(*p))
    for (x, y) in neutral_depots:
        for yy in range(int(y) - 1, int(y) + 2):
            for xx in range(int(x) - 1, int(x) + 2):
                if at(xx, yy) in ".T":
                    put(xx, yy, "D")
    for (x, y) in pillboxes:
        clear(int(x) - 1, int(y) - 1, int(x) + 1, int(y) + 1)

    # ---- the trails (the bumpers): from each base to its nearest neutral depot, pillbox and cache, and to the
    # meeting ground, a small crate every SPACING tiles along the way a tank drives. The northern bases' trails are
    # laid; the southern ones are theirs turned.
    trail = []
    step = SPACING[level]
    if step:
        meet = [(24.5, 30.5), (39.5, 30.5)]
        for h in (nw, ne):
            home = h["starts"][0]
            near = lambda pts: min(pts, key=lambda p: math.hypot(p[0] - home[0], p[1] - home[1]))
            goals = [near(neutral_depots), near(pillboxes), near(caches), near(meet)]
            for g in goals:
                path = drive(G, home, g)
                # Not on the cache's wall or inside it, not on a bridge, not in the base's own yard.
                for k, (x, y) in enumerate(path):
                    if k < 4 or k % step or G[y][x] in "~+WHD_":
                        continue
                    p = (x + 0.5, y + 0.5)
                    if p not in trail and all(math.hypot(p[0] - c[0], p[1] - c[1]) > 2.5 for c in caches + prizes):
                        trail.append(p)
        trail += [rotp(*p) for p in list(trail)]

    # ---- the file
    out = []
    out.append("treadcore map 1")
    out.append("size %d %d" % (N, N))
    out.append("seed 0x641217")
    out.append("# the small proving ground (scripts/proving64.py --level %d): four bases, each with its depot, power, smelter" % level)
    out.append("# and ore, refinery and oil; an S river and three bridges; four walled caches; prize crates on the roads; trails of")
    out.append("# small crates out from each base (the bumpers, level %d of 0 to 3); forest everywhere else." % level)
    out.append("# . grass  T forest  = road  ~ water  + bridge  % rubble  D depot  W wall  _ pad  H concrete")
    for y in range(N):
        out.append("".join(G[y]))
    out.append("# places: start x y (seat order: the census's teams, a base each); depot x y [seat|neutral]; pillbox x y")
    for (x, y) in starts:
        out.append("start %g %g" % (x, y))
    seat_of = {"nw": 0, "ne": 1, "se": 2, "sw": 3}
    for h in homes:
        out.append("depot %g %g %d" % (h["depot"][0], h["depot"][1], seat_of[h["corner"]]))
    for (x, y) in neutral_depots:
        out.append("depot %g %g neutral" % (x, y))
    for (x, y) in pillboxes:
        out.append("pillbox %g %g neutral" % (x, y))
    for h in homes:
        for (p, k) in h["structures"]:
            out.append("structure %g %g %s %d" % (p[0], p[1], k, seat_of[h["corner"]]))
    for h in homes:
        for p in h["deposits"]:
            out.append("deposit %g %g 40" % p)
        for p in h["wells"]:
            out.append("well %g %g 40" % p)
    out.append("# crates: crate x y shells material ore oil -- the caches, behind their walls")
    for (x, y) in caches:
        out.append("crate %g %g 12 4 4 2" % (x, y))
    out.append("# the prize crates, on the roads between the bases, where both sides see them")
    for (x, y) in prizes:
        out.append("crate %g %g 6 2 2 0" % (x, y))
    if trail:
        out.append("# the trails, a shell and an ore each (level %d: one every %d tiles)" % (level, step))
        for (x, y) in trail:
            out.append("crate %g %g 1 0 1 0" % (x, y))
    return "\n".join(out) + "\n"


def drive(G, a, b):
    """The fewest tiles from place a to within two tiles of place b (a cache's crate is behind its wall) over what a
    tank drives (not water or wall), as tiles."""
    sa, sb = (int(a[0]), int(a[1])), (int(b[0]), int(b[1]))
    ok = lambda x, y: 0 <= x < N and 0 <= y < N and G[y][x] not in "~WH"
    prev = {sa: None}
    q = deque([sa])
    while q:
        c = q.popleft()
        if max(abs(c[0] - sb[0]), abs(c[1] - sb[1])) <= 2 and ok(*c):
            sb = c
            break
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            n = (c[0] + dx, c[1] + dy)
            if n not in prev and ok(*n):
                prev[n] = c
                q.append(n)
    if sb not in prev:
        return []
    path, c = [], sb
    while c is not None:
        path.append(c)
        c = prev[c]
    return path[::-1]


if __name__ == "__main__":
    main()
