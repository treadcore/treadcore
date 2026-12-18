// crucible: a self-learning loop that never leaves the GPU.
//
// Paul, 28 October: "Is there a neural net that we can train and retrain to
// keep its generations within itself. We need sensor data and a self
// contained loop ... specifically targeted for CUDA program that will stress
// the cards ... How much of this simulation can be ran fully in cuda itself."
//
// All of it. The host sets up memory, launches kernels and reads a few
// numbers back each generation; everything else is on the card:
//
//   the world      a 64 x 64 arena, six pillars, two tanks, one shell each
//   the sensors    twelve rays round each tank (wall or pillar, and the enemy),
//                  bearing to the enemy, its own speed, hit points, reload
//   the brain      a small net (32 in, two hidden layers of H, 3 out: turn,
//                  throttle, fire), one per individual
//   the loop       a generation: every individual plays EPS duels at once
//                  against an opponent drawn from the hall of fame; the
//                  population is sorted by score; the best E are kept, the
//                  rest are mutated copies of the top quarter; every K
//                  generations the champion joins the hall of fame
//   the memory     the hall of fame is a ring of CAP champions on the card:
//                  its generations stay within itself, and the learner keeps
//                  playing its own past, so it does not forget how to beat it
//
// The mapping is one block per individual and one thread per duel. The
// block's net and its opponent's sit in shared memory, so every thread of
// a warp reads the same weight at the same time (a broadcast): the work is
// arithmetic, not memory traffic, which is what stresses a card.
//
// A fixed yardstick, a scripted tank that turns to the enemy, closes and
// fires when aimed, is played by the champion every --yard generations:
// its win rate against the yardstick is the evidence of learning, since
// scores against the hall of fame rise and fall with the hall itself.
//
// The ladder (Paul, 28 October: "islands' own past champions ... battling
// known milestones in the past is a good idea"): once the islands beat the
// yardstick nearly every time it measures nothing, so the champions the
// fleet has kept as milestones are the harder yardstick. --ladder loads
// them, oldest first. In training they are opponents too (--lad, the
// chance of one), so a learner keeps beating the fleet's whole past, not
// only its own hall's last few thousand. Every --yard generations the
// champion's score against the ladder is written beside the yardstick's,
// and --exam writes the final champion's score against each milestone,
// the evidence the coordinator uses to make it the next one.
//
// THE WORLD (make WORLD=1; Paul, 3 November: "the rules of this world, can
// we apply them to the simulation expand the matrix dimensions. to the
// crucible"). The arena above is a toy with its own numbers: speed 6, a gun
// that reaches 35, three hits of 1, no ammunition, eyes that see the whole
// arena. Under WORLD it plays treadcore's numbers instead (treadcore-sim's
// rules.rs, one arena unit a tile of 25 m): speed 4 tiles/s reached at 4
// and shed at 6 a second, the hull turning 3 rad/s and easing off for a
// corner as treadcore's driver does, 100 of armour, 24 shells, a gun of 10
// tiles at 40 tiles/s for 45 a hit and a 4 s reload, own eyes of 10 tiles,
// and four NEUTRAL PILLBOXES in the middle band that shoot the nearest tank
// they can see within 8 for 15 every 2 s and take two shells to kill. The
// pillbox is the rule that matters: treadcore's learned nets die in the
// first minute to a neutral pillbox's ring, and this arena never had one.
// What is left out is said, not hidden: forest, roads, water, the indirect
// gun, drones, ore and the economy are not here; a duel has no map.
//
// The net grows to see the world: 20 senses more (a ray each for pillboxes,
// the nearest one's bearing, nearness, readiness, health and whether it has
// you, and the tank's own shells and reload), 52 inputs, 55 with HYBRID's
// three rules. EXPANDING THE MATRIX KEEPS WHAT WAS LEARNED. A state or a
// champion of a smaller net (fewer inputs, a narrower H, fewer outputs) is
// loaded into this one with every new weight zero: the new inputs reach
// nothing, the new hidden units add tanh(0) = 0, and the old net's answers
// come out unchanged, so 160,000 generations of an island are where the
// world island starts, not a random net. Mutation then wakes the new
// weights. A larger net never shrinks into a smaller one: that would lose
// weights, and it is refused with a sentence.

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cmath>
#include <string>
#include <vector>
#include <chrono>
#include <algorithm>
#include <map>
#include <sstream>
#include <cctype>
#include <dirent.h>
#include <map>
#include <cctype>
#include <dirent.h>
#include <fcntl.h>
#include <unistd.h>
#include <cuda_runtime.h>
#include <thrust/device_ptr.h>
#include <thrust/sequence.h>
#include <thrust/sort.h>
#include <thrust/reduce.h>
#include <thrust/functional.h>

#ifndef HID
#define HID 32
#endif
// ATTEND=1 (make ... R_ATTEND=1): the tank's attention, ATTEND-plus (think_attend). 0, as every build before it.
#ifndef ATTEND
#define ATTEND 0
#endif
#define H HID
// Blocks of 256 that each SM must hold at once: the compiler limits each
// thread's registers to fit (1: no limit; 2: 128; 4: 64, spilling).
#ifndef MINB
#define MINB 1
#endif
// HYBRID (make HYBRID=1): the same design as treadcore's Algorhythm. The scripted tank
// decides first; the net reads the senses and that answer (3 more inputs) and gives a
// correction and a confidence (1 more output). The gate is shut below zero, and then the
// tank plays the rules exactly. A state file of one kind does not load in the other: NW differs.
// THE MAZE (Paul, 6 November: "what it takes to make a two part move around a corner. How would we give a
// sensor to the AI net ... such that it has enough information to pass the maze ... a way to project your
// own future movements, that don't take too much computation ... more of a perceived memory, or capable of
// doing delayed actions"). NAV=1 adds NAV_IN senses and MEM memory cells: the bearing to the next cell
// of the route to the goal (a grid search of the arena, the cheap planner the game's rules use), the
// route's length, whether the goal is walled off; how far the tank can go along three arcs of its own
// motion (left, straight, right: its own future, projected); and MEM numbers the net writes as extra
// outputs and reads back as inputs the next step. A greedy steer toward a goal behind a wall is a local
// minimum that no width of hidden layer escapes; a route sense removes the minimum, the arcs see a
// corner before the hull meets it, and the memory lets a net hold a decision it is in the middle of.
#ifdef NAV
#define MEM 2
#define NAV_IN (7 + MEM)
#else
#define MEM 0
#define NAV_IN 0
#endif
// THE CLOSEST RADIUS (NEAR=1, with NAV; Paul, 3 December 2026: "Add more sensors ... In general I think expanding
// the sensors and the closest radius will help us not collide with the wall"): seven senses after the maze's. Five
// whiskers across the front half of the hull, left, ahead-left, ahead, ahead-right and right of its heading, each
// the share of NEAR_RANGE tiles the tank's centre could go that way before the hull meets a wall, a pillar or the
// edge (1: clear) -- not behind it: treadcore's tank has no reverse -- and the route's next bend, the turn it asks
// at the waypoint (-1..1 is -pi..pi) and how far the waypoint is (of RANGE), so a net can lay its line for a corner
// before it is on it and not brake there. Seven and not ten: two nets of H=48 must fit 48 KB of shared memory,
// and 71 inputs is the most that do (74 was 49,968 bytes). A net of 64 inputs loads widened, these at zero, and
// plays as it did until training gives them weight.
#if defined(NEAR) && defined(NAV)
#define NEAR_IN 7
#define NEAR_RANGE 4.0f
#define NEAR_RANGE_OR_0 NEAR_RANGE
#else
#define NEAR_IN 0
#define NEAR_RANGE_OR_0 0.0f
#endif
#ifdef HYBRID
#define RULES_IN 3
#define NOUT_BASE 4
#else
#define RULES_IN 0
#define NOUT_BASE 3
#endif
#define NOUT (NOUT_BASE + MEM)
// WORLD's senses come after HYBRID's rules, so the first 32 (and a hybrid's
// 35) keep their places and a smaller net's weights land where they were.
#ifdef WORLD
#define WORLD_IN 20
#else
#define WORLD_IN 0
#endif
#if defined(FOREST) && !defined(WORLD)
#error "FOREST is a world arena's: build with WORLD=1 FOREST=1"
#endif
#if defined(NAV) && !defined(FOREST)
#error "NAV is the forest arena's: build with WORLD=1 FOREST=1 NAV=1"
#endif
#define AT_WORLD (32 + RULES_IN)
#define AT_NAV (AT_WORLD + WORLD_IN)
#define AT_NEAR (AT_NAV + NAV_IN)
#define NIN (32 + RULES_IN + WORLD_IN + NAV_IN + NEAR_IN)
#define NW_MLP (NIN * H + H + H * H + H + H * NOUT + NOUT)
#if ATTEND
// ATTEND (see its forward pass, think_attend): every net of an ATTEND build is an ATTEND-plus, today's net kept whole
// with the heads' columns beside it; a net of today's kind is expanded into one as it is read (widen), exactly.
#if !defined(NAV) || NEAR_IN != 7 || !defined(HYBRID)
#error "ATTEND reads NEAR's 71 senses: build with HYBRID=1 WORLD=1 FOREST=1 NAV=1 R_NEAR=1"
#endif
#define DC 8
#define HEADS 4
#define MEMT 8
#define AEVERY 5
#define NSELF 11
// The genes, in attend.py's order (Form(plus=True, decisions=True)).
#define AT_P_RAY 0
#define AT_P_WHISKER (AT_P_RAY + DC * 3)
#define AT_P_ARC (AT_P_WHISKER + DC)
#define AT_P_ENEMY (AT_P_ARC + DC)
#define AT_P_PILLBOX (AT_P_ENEMY + DC * 4)
#define AT_P_WAYPOINT (AT_P_PILLBOX + DC * 6)
#define AT_E (AT_P_WAYPOINT + DC * 6)
#define AT_E_MEM (AT_E + 6 * DC)
#define AT_P_ACT (AT_E_MEM + DC)
#define AT_A (AT_P_ACT + DC * NOUT)
#define AT_A0 (AT_A + HEADS * DC * NSELF)
#define AT_T (AT_A0 + HEADS * DC)
#define AT_IN (NIN + HEADS * DC)
#define AT_W1 (AT_T + HEADS)
#ifndef ATTEND_T_MIN
#define ATTEND_T_MIN 1.0f                // the heads' temperatures held to 1..16 in breeding (Paul, 4 December, D4)
#endif
#ifndef ATTEND_T_MAX
#define ATTEND_T_MAX 16.0f
#endif
#define AT_B1 (AT_W1 + H * AT_IN)
#define AT_W2 (AT_B1 + H)
#define AT_B2 (AT_W2 + H * H)
#define AT_W3 (AT_B2 + H)
#define AT_B3 (AT_W3 + H * NOUT)
#define NW_ATT (AT_B3 + NOUT)
#ifndef ATTEND_COMPASS
#define ATTEND_COMPASS 1                 // the enemy's token at any range (SENSES-71 as locked); 0: only when a ray sees it
#endif
#define NW NW_ATT
// The learner alone sits in shared memory (33,192 bytes); its opponent is read from global memory through the
// read-only cache (two ATTEND-plus nets would be 66,384 bytes, over a Pascal block's 48 KB).
static_assert(NW * sizeof(float) <= 49152, "ATTEND: the learner must fit 48 KB of shared memory");
#else
#define NW NW_MLP
// Two nets sit in a block's shared memory, and a Pascal card gives a block
// 48 KB: H=48 with WORLD and HYBRID (55 in, 4 out) is 41,888 bytes; H=64
// would be 64,032, and the launch would fail at run time, so it fails here.
static_assert(2 * NW * sizeof(float) <= 49152, "two nets must fit 48 KB of shared memory: build with a smaller H");
#endif
#define RAYS 12
#define PILLARS 6
#define ARENA 64.0f
#define RANGE 40.0f
#define DT 0.1f
#ifdef WORLD
// treadcore-sim's rules.rs, by name. EACH MAY BE GIVEN AT BUILD TIME
// (make R_VMAX=4.5f ...): the coordinator reads rules.rs at the
// fleet's commit and passes every one, so the world the islands train in is
// the game's as it is now, not as it was when this file was written (Paul,
// 4 November: "the GPU build always looks like the perfect world in
// treadcore"). The numbers here are the game's of 3 November, for a build
// by hand.
#ifndef VMAX
#define VMAX 4.0f              // TANK_SPEED, tiles/s
#endif
#ifndef ACCEL
#define ACCEL 4.0f             // TANK_ACCEL
#endif
#ifndef BRAKE
#define BRAKE 6.0f             // TANK_BRAKE
#endif
#ifndef TURN
#define TURN 3.0f              // TANK_TURN, rad/s
#endif
#define TURN_BRAKE_ANGLE 0.6f  // a heading error past this eases off
#define TURN_CRAWL 0.35f       // down to this share of speed for a turn right round
#define TURN_PIVOT 2.0f        // past this it pivots where it stands
#ifndef GUN_RANGE
#define GUN_RANGE 10.0f        // DIRECT_RANGE
#endif
#ifndef SSPEED
#define SSPEED 40.0f           // SHELL_SPEED_DIRECT
#endif
#define SLIFE (GUN_RANGE / SSPEED)
#ifndef RELOAD
#define RELOAD 4.0f            // RELOAD_TICKS, in seconds
#endif
#ifndef HP
#define HP 100.0f              // TANK_ARMOR
#endif
#ifndef DAMAGE
#define DAMAGE 45.0f           // DIRECT_DAMAGE: a hit, the unit fitness counts in
#endif
#ifndef HIT_R
#define HIT_R 0.8f             // DIRECT_HIT_RADIUS
#endif
#ifndef SHELLS
#define SHELLS 24.0f           // TANK_SHELLS
#endif
#ifndef VISION
#define VISION 10.0f           // TANK_VISION: own eyes, as far as the gun
#endif
#define PILLBOXES 4
#ifndef PB_RANGE
#define PB_RANGE 8.0f          // PILLBOX_RANGE
#endif
#ifndef PB_DAMAGE
#define PB_DAMAGE 15.0f        // PILLBOX_DAMAGE
#endif
#ifndef PB_RELOAD
#define PB_RELOAD 2.0f         // PILLBOX_RELOAD_TICKS, in seconds
#endif
#ifndef PB_HEALTH
#define PB_HEALTH 60.0f        // PILLBOX_HEALTH: two direct hits
#endif
#define PB_HIT (HIT_R + 0.5f)  // a shell strikes a pillbox this near, as treadcore's does
#define PB_R 0.5f              // its body, to drive round
#define STEPS_DEFAULT 1200     // two minutes: with a 4 s reload, 600 steps is fifteen shots
// THE TREES (Paul, 6 November: "The CUDA needs to have trees and more training aspects"). FOREST=1
// lays GROVES groves of trees in the arena, each a disc, and they do to a duel what treadcore's forest
// does to a game (treadcore-sim, map.rs and lib.rs): a tank in one goes at 1/FOREST_COST of its speed
// (Terrain::Forest's move_cost, 1.8); a flat shot does not pass through one (blocks_fire: the shell
// stops in the trees, as line_clear refuses a shot across them); a tank deep in one -- treadcore's 2 x 2
// block of forest, CONCEAL_DEPTH here -- is hidden from every eye and every pillbox beyond CONCEAL_RANGE.
// GROVE_EDGE is the half tile of a grove's edge a shot may skim: line_clear samples a line every half
// tile from half a tile out, so a tank on a forest's edge can still shoot and be shot.
// THE NET'S SENSES DO NOT CHANGE, and that is deliberate: the game's Gladiator (treadcore-brain,
// styles.rs world_senses) casts its rays to impassable terrain only, so forest is invisible to its rays
// as it is here; a tank in the trees is simply not seen, and a shot into them is simply lost. A champion
// of a forest arena is the same 55 numbers in the game, and the bridge can still read it.
#ifdef FOREST
#define GROVES 6
#ifndef CONCEAL_RANGE
#define CONCEAL_RANGE 3.0f     // CONCEAL_RANGE
#endif
#define FOREST_COST 1.8f       // Terrain::Forest's move_cost (map.rs, not rules.rs: crucible's own here)
#define GROVE_EDGE 0.5f
#define CONCEAL_DEPTH 1.0f
// WALLS AND THE TAKEOVER (Paul, 6 November: "navigate a simple maze ... S shaped and 5 shaped, and @ ...
// where we add takeover tasks like Pillbox capture, Base capture, Building a base capture"). A wall is a
// box the rays see (the Gladiator's rays stop at impassable terrain, walls among it), a tank cannot cross
// and a shot cannot pass; a training arena lays TRAIN_WALLS bars, a gauntlet's maze up to WALLS. A pillbox
// shot to rubble is TAKEN by the tank that drives onto it (within CAPTURE_R): it stands again, its
// taker's, and fires only at the other tank, as a squad's taken pillbox does in treadcore.
#define WALLS 12
#define TRAIN_WALLS 3
#define CAPTURE_R 1.8f
#define WALL_HP 90.0f          // two direct hits
// A WALL TAKES THE GUN, IN BOTH GAMES (treadcore LR 154; Paul, 6 November: "continue unifying the motor and
// the types of direct fire to take down a wall. Treadcore's rules should match crucible"): every wall
// takes the shell that stops on it, and at WALL_HP gone a gap opens where it struck, not the whole bar --
// treadcore's two hits fell the tile struck and its neighbour, two tiles. Crucible's tank was 2 tiles
// wide (TANK_R 1), and the gap 3; it is treadcore's 1.5 now (TANK_R 0.75), so the gap is treadcore's two.
// What is left of the bar on either side stands, whole again.
#define WALL_GAP 2.0f
// THE GAME'S SCORE, IN KILLS (treadcore-sim rules.rs: SCORE_KILL 100, SCORE_CAPTURE 25, SCORE_HOLD 2 for
// each live structure every HOLD_EVERY_TICKS, 10 s): a kill 1, a capture 0.25, a held pillbox 0.02 every
// 10 s. A forest arena's fitness adds it, so a champion is chosen by what the game would score it, beside
// the duel's own terms; each may be given at build time as the rules are.
#ifndef SCORE_KILL_W
#define SCORE_KILL_W 1.0f
#endif
#ifndef SCORE_CAPTURE_W
#define SCORE_CAPTURE_W 0.25f
#endif
#ifndef SCORE_HOLD_W
#define SCORE_HOLD_W 0.02f
#endif
#define HOLD_EVERY_S 10.0f
#endif
#else
#define VMAX 6.0f
#define TURN 2.5f
#define SSPEED 30.0f
#define SLIFE 1.2f
#define RELOAD 1.0f
#define HP 3.0f
#define STEPS_DEFAULT 600
#endif
// THE TANK'S SIZE, THE GAME'S (Paul, 17 December 2026: "we do need them to represent the same world"). Under WORLD the
// hull is treadcore's, 0.75 of a tile across the radius (treadcore-brain styles.rs, onenet_senses.rs: the same number,
// moved with this one): the enemy's hull on the rays, the room the whiskers, arcs and route ask, the arena's edge.
// It was 1.0, a hull 2 tiles wide where the game's is 1.5.
#ifdef WORLD
#define TANK_R 0.75f
#else
#define TANK_R 1.0f
#endif

#define CK(x) do { cudaError_t e_ = (x); if (e_ != cudaSuccess) { fprintf(stderr, "%s:%d %s\n", __FILE__, __LINE__, cudaGetErrorString(e_)); exit(1); } } while (0)

// ---- randomness: counter-based, so any thread can draw any number -----------

__host__ __device__ inline uint32_t hash32(uint32_t x) {
    x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; x ^= x >> 16;
    return x;
}
__host__ __device__ inline uint32_t mix(uint32_t a, uint32_t b) { return hash32(a ^ (hash32(b) + 0x9e3779b9u + (a << 6) + (a >> 2))); }

struct Rng {
    uint32_t s;
    __device__ float u() { s = hash32(s + 0x9e3779b9u); return (s >> 8) * (1.0f / 16777216.0f); }
    __device__ float in(float a, float b) { return a + (b - a) * u(); }
};

__device__ inline float gauss(uint32_t key) {
    uint32_t h1 = hash32(key), h2 = hash32(key ^ 0x68bc21ebu);
    float u1 = ((h1 >> 8) + 1) * (1.0f / 16777217.0f);
    float u2 = (h2 >> 8) * (1.0f / 16777216.0f);
    return sqrtf(-2.0f * __logf(u1)) * __cosf(6.2831853f * u2);
}

// ---- the world ------------------------------------------------------------------

// A tile of the game's ground, as TILES below reads it (FOREST builds).
typedef unsigned short tile_t;

struct Tank {
    float x, y, a, v, hp, reload;
    float sx, sy, sdx, sdy, slife; // its shell
#ifdef WORLD
    float shells;
    float mx, my, mt;              // MORTAR: its lob's landing place, and seconds until it lands (0: none in the air)
#endif
#ifdef FOREST
    int side;                      // 0 the learner, 1 the other: whose a taken pillbox is
#endif
#ifdef NAV
    float mem[MEM];                // what its net wrote last step, read back as inputs
    // The route's waypoint (x, y), its length, walled, and the three arcs' free shares: worked out every
    // NAV_SENSE steps and kept, the bearing to the waypoint taken fresh each step (it moves with the hull).
    float navc[8];
    float spin_t, spin_hold;       // ANTI_SPIN: how long the gate has spun the tank on the spot, and how long it is held shut
    float went;                    // ANTI_SPIN: the tiles the tank has driven since it was set down
#if NEAR_IN
    float nearc[NEAR_IN];          // the whiskers and the bend (NEAR), worked out with the route
#endif
    int tick;
#endif
#if CENSUS
    float cpast[11][NIN];          // CENSUS: the true inputs of the last 11 steps, for a sense held stale
    unsigned int cstep, cseed;     // CENSUS: steps read, and the run's own noise key (from where the tank was set down)
#endif
#if ATTEND
    float aring[8][8];             // ATTEND: the cache of moments, a latent of 8 each, newest at ahead
    int an, ahead;                 // ATTEND: how many moments are kept, and where the newest is
    unsigned int astep;            // ATTEND: steps thought, a moment kept each 5
#endif
};

#define FALLS 64                // walls a duel can bring down (a lob's splash reaches about 9 tiles)
#define T_TILES 4096            // a window's tiles, 64 x 64
#define FALL_ROUTE 20           // steps between route resets after a wall falls (2 s)
#define CRATES 4                // crates a duel can have lying
#define CRATE_R 1.2f            // CRATE_RADIUS: a tank this near takes what fits
struct Arena {
    float px[PILLARS], py[PILLARS], pr[PILLARS];
#ifdef WORLD
    // The neutral pillboxes: where, health, and seconds until the next shot.
    float bx[PILLBOXES], by[PILLBOXES], bhp[PILLBOXES], brl[PILLBOXES];
#endif
#ifdef FOREST
    // The groves: centre and radius, tiles.
    float gx[GROVES], gy[GROVES], gr[GROVES];
    // The walls, boxes from (x0, y0) to (x1, y1), the first nwall of them; and each pillbox's owner: -1
    // neutral, 0 the learner's, 1 the other tank's (taken from rubble).
    float wx0[WALLS], wy0[WALLS], wx1[WALLS], wy1[WALLS];
    // A wall's health when a shot can break it (the breach), -1 when it cannot: the game's walls fall to
    // the mortar's splash, which crucible's tanks do not have, so a gauntlet marks the walls of a walled
    // base `breakable` and a direct shot stands in for the mortar there. A fallen wall is gone; `changed`
    // tells the route's grid to look again.
    float whp[WALLS];
    int nwall, changed;
    int bown[PILLBOXES];
    // THE GAME'S GROUND (TILES, below): a window of a treadcore map under the duel, 64 x 64 tiles of a byte each in
    // global memory, read through `tsym` (bit 0 mirrors x, 1 mirrors y, 2 swaps the axes: eight ways to lay one
    // window). nullptr: no ground, the arena of circles and boxes alone (the gauntlet's files, the parity's old classes).
    const tile_t* tm;
    unsigned int tsym;
    // CRATES AND WALLS THAT FALL (Paul, 17 December 2026: "Add crates and explodable walls to crucible's arena"; of the
    // training ground: "place a crate behind an explodable wall, such that access to the crate is rewarded, and place
    // crates along the path to promote fighting, and rewards seen by both"). The window is every duel's at once, so a
    // wall the mortar brings down is kept here, the duel's own: a bit a tile (y * 64 + x, as the duel sees them), up to FALLS,
    // read as rubble. And the crates lying: where, and the shells in each (0: taken).
    unsigned int fbits[T_TILES / 32];   // one bit a tile, cleared when the duel's first wall falls (T_FELL)
    int nfall;
    float cx[CRATES], cy[CRATES], cs[CRATES];
#endif
};

__device__ inline float ray_circle(float ox, float oy, float dx, float dy, float cx, float cy, float r) {
    float fx = ox - cx, fy = oy - cy;
    float b = fx * dx + fy * dy;
    float c = fx * fx + fy * fy - r * r;
    float disc = b * b - c;
    if (disc < 0.0f) return 1e9f;
    float t = -b - sqrtf(disc);
    return t > 0.0f ? t : 1e9f;
}

__device__ inline float ray_wall(float ox, float oy, float dx, float dy) {
    float t = 1e9f;
    if (dx > 1e-6f) t = fminf(t, (ARENA - ox) / dx); else if (dx < -1e-6f) t = fminf(t, -ox / dx);
    if (dy > 1e-6f) t = fminf(t, (ARENA - oy) / dy); else if (dy < -1e-6f) t = fminf(t, -oy / dy);
    return t;
}

// Where a ray first meets a box (0 when it starts inside; 1e9 when it never does): the slab test.
__device__ inline float ray_box(float ox, float oy, float dx, float dy, float x0, float y0, float x1, float y1) {
    // A fallen wall is an empty box (x0 > x1): nothing to strike. Without this the slabs below, taking the
    // lesser and greater of each pair, turned it into the whole plane -- after B1's first wall fell every
    // shell stopped at its muzzle and no pillbox could see a tank (found by the maze film, 6 November).
    if (x0 > x1 || y0 > y1) return 1e9f;
    float lo = -1e9f, hi = 1e9f;
    if (fabsf(dx) < 1e-6f) { if (ox < x0 || ox > x1) return 1e9f; }
    else { float a = (x0 - ox) / dx, b = (x1 - ox) / dx; lo = fmaxf(lo, fminf(a, b)); hi = fminf(hi, fmaxf(a, b)); }
    if (fabsf(dy) < 1e-6f) { if (oy < y0 || oy > y1) return 1e9f; }
    else { float a = (y0 - oy) / dy, b = (y1 - oy) / dy; lo = fmaxf(lo, fminf(a, b)); hi = fminf(hi, fmaxf(a, b)); }
    if (hi < fmaxf(lo, 0.0f)) return 1e9f;
    return lo > 0.0f ? lo : 0.0f;
}

#ifdef FOREST
// ---- THE GAME'S GROUND: TILES (Paul, 17 December 2026: "uniformity, unity, perhaps even something like scrolling
// terrain for the windows. I don't want to slow down the computation, but we do need them to represent the same world")
// A training duel is fought on a window of one of treadcore's own maps (windows.bin, cut by treadcore-brain's
// onenet_windows.rs from every map the census plays), each tile 16 bits: what it does to a tank and a shell, how
// far it is from the nearest tile a tank cannot cross, from the nearest that stops a shot and from the nearest deep
// forest, and whether it is deep forest. Every test below is treadcore's own (onenet_senses.rs, onenet_route.rs), on the same tiles:
// water, walls and concrete stop a tank and the rays (`passable`); forest, walls and concrete stop a flat shot
// (`blocks_fire`); a road or a pad is fast (move_cost 0.6), forest slow (1.8), rubble 1.5. The distances let the long
// tests leap the open ground instead of walking it tile by tile: a ray of 40 tiles over open grass is a leap or two.
#define T_SOLID 1u                     // a tank cannot cross it: Water, Wall, Concrete; and off the window
#define T_FIRE 2u                      // a flat shot stops in it: Forest, Wall, Concrete
#define T_KIND(c) (((c) >> 2) & 3u)    // 0 open ground, 1 road (or pad), 2 forest, 3 rubble
#define T_DIST(c) (((c) >> 4) & 15u)   // whole tiles from this tile's square to the nearest solid tile's (15: 15 or more)
#define T_DEEP 0x100u                  // deep forest: the tile and its four neighbours forest (treadcore's deep_forest)
#define T_FD(c) (((c) >> 9) & 15u)     // whole tiles from this tile's square to the nearest tile that stops a shot (15: or more)
#define T_DD(c) ((c) >> 13)            // whole tiles from this tile's square to the nearest deep forest tile's (7: or more)
#define T_SIDE 64
#define T_RUBBLE (3u << 2)             // open, rubble's going, no distances: what a fallen wall reads as
#define T_FELL 8u                      // in Arena.tsym: a wall of this duel's window has fallen (fbits, nfall)
// A wall tile at (TX, TY): rubble if the duel's mortar brought it down, with no distance to leap by (a fall only opens
// ground, so every other tile's distance to the nearest solid one stays a safe underestimate and the leaps stay exact).
__device__ inline unsigned int fallen_or(const Arena& w, int tx, int ty, unsigned int c) {
    unsigned int k = (unsigned int)(ty * T_SIDE + tx);
    return (w.fbits[k >> 5] >> (k & 31u)) & 1u ? T_RUBBLE : c;
}
__device__ inline unsigned int tile_at(const Arena& w, int tx, int ty) {
    if ((unsigned)tx >= (unsigned)T_SIDE || (unsigned)ty >= (unsigned)T_SIDE) return T_SOLID;   // off the map: map.at's Water
    int u = (w.tsym & 1u) ? T_SIDE - 1 - tx : tx, v = (w.tsym & 2u) ? T_SIDE - 1 - ty : ty;
    if (w.tsym & 4u) { int t_ = u; u = v; v = t_; }
    unsigned int c = __ldg(w.tm + v * T_SIDE + u);
    // A wall the duel's mortar brought down reads as rubble (fallen_or, out of line). This reader is in every ray and
    // hull test and the kernel has no register to spare: a check of the fall count, read from the arena at every tile,
    // made training 11% slower with nothing fallen. The flag rides in tsym, which the reader has in hand already.
    if ((w.tsym & T_FELL) && (c & (T_SOLID | T_FIRE)) == (T_SOLID | T_FIRE)) return fallen_or(w, tx, ty, c);
    return c;
}
__device__ inline unsigned int tile_of(const Arena& w, float x, float y) { return tile_at(w, (int)floorf(x), (int)floorf(y)); }

// treadcore's ray_tiles: the distance along a ray (dx, dy of length 1) to the edge of the first tile with a bit of
// MASK, walking the grid (Amanatides and Woo), MAXT when none is nearer. For T_SOLID the walk leaps T_DIST tiles at a
// time over open ground (no solid tile lies within that of any point of the tile it leaps from), then walks again.
__device__ float ray_tiles(const Arena& w, float x, float y, float dx, float dy, float maxt, unsigned int mask = T_SOLID) {
    int tx = (int)floorf(x), ty = (int)floorf(y);
    unsigned int c = tile_at(w, tx, ty);
    if (c & mask) return 0.0f;
    const int sx = dx > 0.0f ? 1 : -1, sy = dy > 0.0f ? 1 : -1;
    const float ix = fabsf(dx) < 1e-9f ? INFINITY : 1.0f / fabsf(dx), iy = fabsf(dy) < 1e-9f ? INFINITY : 1.0f / fabsf(dy);
    float nx = isinf(ix) ? INFINITY : (dx > 0.0f ? ((float)tx + 1.0f - x) * ix : (x - (float)tx) * ix);
    float ny = isinf(iy) ? INFINITY : (dy > 0.0f ? ((float)ty + 1.0f - y) * iy : (y - (float)ty) * iy);
    float at = 0.0f;                                   // where the ray entered the tile it is in
    for (int guard = 0; guard < 4 * T_SIDE; guard++) {
        int dd = mask == T_SOLID ? (int)T_DIST(c) : 0;
        if (dd >= 2) {
            // The leap: from where it entered this tile, dd - 0.25 tiles on, then the walk from the tile it lands in.
            float s_ = at + (float)dd - 0.25f;
            if (s_ >= maxt) return maxt;
            float px = x + dx * s_, py = y + dy * s_;
            tx = (int)floorf(px); ty = (int)floorf(py);
            nx = isinf(ix) ? INFINITY : (dx > 0.0f ? ((float)tx + 1.0f - x) * ix : (x - (float)tx) * ix);
            ny = isinf(iy) ? INFINITY : (dy > 0.0f ? ((float)ty + 1.0f - y) * iy : (y - (float)ty) * iy);
            at = s_;
            c = tile_at(w, tx, ty);
            if (c & mask) return s_;
            continue;
        }
        float t;
        if (fabsf(nx - ny) < 1e-4f) { t = nx; tx += sx; ty += sy; nx += ix; ny += iy; }   // through a corner
        else if (nx < ny) { t = nx; tx += sx; nx += ix; }
        else { t = ny; ty += sy; ny += iy; }
        if (t >= maxt) return maxt;
        c = tile_at(w, tx, ty);
        if (c & mask) return t;
        at = t;
    }
    return maxt;
}
// treadcore's line_clear (a pillbox's eye, the rules' shot_clear): a point every quarter tile, the ends left out, none
// on a tile that stops a flat shot.
__device__ inline bool fire_clear_t(const Arena& w, float ax, float ay, float bx, float by) {
    float dx = bx - ax, dy = by - ay, d = sqrtf(dx * dx + dy * dy);
    if (d < 1e-4f) return true;
    int n = (int)(d * 4.0f);
    const float step = d / (float)n;
    for (int k = 1; k < n;) {
        float f = (float)k / (float)n;
        unsigned int c = tile_of(w, ax + dx * f, ay + dy * f);
        if (c & T_FIRE) return false;
        // The leap: no tile that stops a shot within T_FD of this sample's tile, so none at the samples nearer than that.
        k += max(1, (int)((float)T_FD(c) / step));
    }
    return true;
}
// Deep forest (treadcore's deep_forest and hidden): the tile and its four neighbours all forest.
// One read: the host has asked the five tiles of every tile once (encode_ground's T_DEEP).
__device__ inline bool deep_forest_t(const Arena& w, float x, float y) {
    return (tile_of(w, x, y) & T_DEEP) != 0u;
}
// Is a solid tile ON the window nearer than R to (x, y) (treadcore's tile_room < r)?
__device__ inline bool tile_near_t(const Arena& w, float x, float y, float r) {
    unsigned int c = tile_of(w, x, y);
    if (!(c & T_SOLID) && (float)T_DIST(c) >= r) return false;
    int x0 = max((int)floorf(x - r), 0), x1 = min((int)floorf(x + r), T_SIDE - 1);
    int y0 = max((int)floorf(y - r), 0), y1 = min((int)floorf(y + r), T_SIDE - 1);
    for (int ty = y0; ty <= y1; ty++)
        for (int tx = x0; tx <= x1; tx++) {
            if (!(tile_at(w, tx, ty) & T_SOLID)) continue;
            float ex = fmaxf(fmaxf((float)tx - x, x - ((float)tx + 1.0f)), 0.0f), ey = fmaxf(fmaxf((float)ty - y, y - ((float)ty + 1.0f)), 0.0f);
            if (ex * ex + ey * ey < r * r) return true;
        }
    return false;
}
// The room round a point to the nearest solid tile, REACH at most (treadcore's clearance; the edge is the caller's).
__device__ inline float clearance_t(const Arena& w, float x, float y, float reach) {
    unsigned int c = tile_of(w, x, y);
    if (c & T_SOLID) return 0.0f;
    if ((float)T_DIST(c) >= reach) return reach;
    float best = reach;
    int x0 = (int)floorf(x - reach), x1 = (int)floorf(x + reach), y0 = (int)floorf(y - reach), y1 = (int)floorf(y + reach);
    for (int ty = y0; ty <= y1; ty++)
        for (int tx = x0; tx <= x1; tx++) {
            if (!(tile_at(w, tx, ty) & T_SOLID)) continue;
            float ex = fmaxf(fmaxf((float)tx - x, x - ((float)tx + 1.0f)), 0.0f), ey = fmaxf(fmaxf((float)ty - y, y - ((float)ty + 1.0f)), 0.0f);
            best = fminf(best, sqrtf(ex * ex + ey * ey));
        }
    return best;
}
// No place for a tank among the tiles (treadcore's no_room): within TANK_R of a solid tile ON the window along both axes,
// the tile's square grown by TANK_R, square at its corners. (The arena's edge is the caller's.)
__device__ inline bool no_room_t(const Arena& w, float x, float y) {
    int cx = (int)floorf(x), cy = (int)floorf(y);
    unsigned int c = tile_at(w, cx, cy);
    if (!(c & T_SOLID) && T_DIST(c) >= 2u) return false;          // nothing within 2 tiles: TANK_R's square reaches 1.06
    for (int ty = max(cy - 1, 0); ty <= min(cy + 1, T_SIDE - 1); ty++)
        for (int tx = max(cx - 1, 0); tx <= min(cx + 1, T_SIDE - 1); tx++)
            if ((tile_at(w, tx, ty) & T_SOLID) && x > (float)tx - TANK_R && x < (float)tx + 1.0f + TANK_R && y > (float)ty - TANK_R && y < (float)ty + 1.0f + TANK_R)
                return true;
    return false;
}
#endif

#ifdef WORLD
// A circle along a ray, entered from outside or already around the start
// (0): a shell fired point-blank strikes, it does not pass through.
__device__ inline float ray_circle_in(float ox, float oy, float dx, float dy, float cx, float cy, float r) {
    float fx = ox - cx, fy = oy - cy;
    float c = fx * fx + fy * fy - r * r;
    if (c <= 0.0f) return 0.0f;
    float b = fx * dx + fy * dy;
    float disc = b * b - c;
    if (disc < 0.0f) return 1e9f;
    float t = -b - sqrtf(disc);
    return t > 0.0f ? t : 1e9f;
}

// treadcore's line_clear, for a duel without a map: no pillar between (line_clear adds the ground's tiles).
__device__ inline bool line_geo(float ax, float ay, float bx, float by, const Arena& w) {
    float dx = bx - ax, dy = by - ay;
    float d = sqrtf(dx * dx + dy * dy);
    if (d < 1e-4f) return true;
    dx /= d; dy /= d;
#pragma unroll
    for (int p = 0; p < PILLARS; p++)
        if (ray_circle(ax, ay, dx, dy, w.px[p], w.py[p], w.pr[p]) < d) return false;
#ifdef FOREST
    for (int b = 0; b < w.nwall; b++)
        if (ray_box(ax, ay, dx, dy, w.wx0[b], w.wy0[b], w.wx1[b], w.wy1[b]) < d) return false;
    // Forest between, past the half tile at either end: the chord of the line through a grove's core.
#pragma unroll
    for (int g = 0; g < GROVES; g++) {
        float r = w.gr[g] - GROVE_EDGE;
        if (r <= 0.0f) continue;
        float fx = ax - w.gx[g], fy = ay - w.gy[g];
        float b = fx * dx + fy * dy, c = fx * fx + fy * fy - r * r, disc = b * b - c;
        if (disc <= 0.0f) continue;
        float q = sqrtf(disc), t0 = -b - q, t1 = -b + q;
        if (t1 > GROVE_EDGE && t0 < d - GROVE_EDGE) return false;
    }
#endif
    return true;
}
// A clear line for a flat shot: the circles and boxes, and on the game's ground no tile that stops a shot.
__device__ inline bool line_clear(float ax, float ay, float bx, float by, const Arena& w) {
    if (!line_geo(ax, ay, bx, by, w)) return false;
#ifdef FOREST
    if (w.tm && !fire_clear_t(w, ax, ay, bx, by)) return false;
#endif
    return true;
}

// In the trees: a point inside a grove by at least `depth` tiles.
__device__ inline bool in_forest(float x, float y, const Arena& w, float depth) {
#ifdef FOREST
#pragma unroll
    for (int g = 0; g < GROVES; g++) {
        float r = w.gr[g] - depth, dx = x - w.gx[g], dy = y - w.gy[g];
        if (r > 0.0f && dx * dx + dy * dy < r * r) return true;
    }
#endif
    return false;
}

// A pillbox this tank has taken: its own, not a threat (the Gladiator's senses leave out allied ones).
__device__ inline bool mine(const Arena& w, int k, const Tank& me) {
#ifdef FOREST
    return w.bown[k] == me.side;
#else
    return false;
#endif
}

#ifdef NAV
// ---- the route: a grid search, the cheap planner (6 November) -------------------------------------
//
// The arena as GRID x GRID cells of CELL tiles; a cell is shut when a wall or a pillar covers it. A
// breadth-first search from the goal's cell gives every open cell its number of steps to the goal: the
// route a tank should take is down that number, and the number itself is the route's length. It costs a
// few thousand operations, once a second for each tank (every NAV_EVERY steps, or when a wall falls) --
// far less than the net's own 5,700 multiply-adds a step. No local minimum survives it: going round a
// corner is going down the numbers, even where it is going away from the goal.
#define GRID 32
#define CELL (ARENA / GRID)
// The costs measured on boburner (6 November): the search every second and the arcs every step made a
// generation 3.9 times as long as the forest's; the search every three seconds and the waypoint and arcs
// every third step keep what a tank needs (a goal in a maze stands still; a wall is seen 1.5 s ahead).
#ifndef NAV_EVERY
#define NAV_EVERY 30
#endif
#define NAV_SENSE 3
struct Grid { unsigned int shut[GRID * GRID / 32]; };
// The route's field toward a goal, kept LAZILY: the caller sets the goal and the step each step; the field is
// made only when a tank's straight line to the goal is shut (a duel in the open never needs one), and made
// again when the goal has left the cell it was made for and NAV_EVERY steps have passed, or a wall fell.
// `ver` counts the fields made and the grids rebuilt. NEAR's bend is kept here (each navigating tank has its own Nav):
// the waypoint, goal and field it was worked out for, and the next waypoint it found.
struct Nav {
    unsigned char d[GRID * GRID]; float gx, gy; int gc, at, now, stage, ver; const struct Grid* g;
    float bk_wx, bk_wy, bk_gx, bk_gy, bk_w2x, bk_w2y; int bk_ver;
};

__device__ inline int cell_of(float x, float y) {
    int cx = min(max((int)(x / CELL), 0), GRID - 1), cy = min(max((int)(y / CELL), 0), GRID - 1);
    return cy * GRID + cx;
}
__device__ inline bool is_shut(const Grid& g, int c) { return (g.shut[c >> 5] >> (c & 31)) & 1u; }

// Which cells are shut, once an arena and again when a wall falls.
__device__ void grid_build(const Arena& w, Grid& g) {
    for (int i = 0; i < GRID * GRID / 32; i++) g.shut[i] = 0u;
    for (int c = 0; c < GRID * GRID; c++) {
        float x = (c % GRID + 0.5f) * CELL, y = (c / GRID + 0.5f) * CELL, h = 0.45f * CELL;
        bool s = false;
        for (int b = 0; b < w.nwall && !s; b++)
            s = x + h > w.wx0[b] && x - h < w.wx1[b] && y + h > w.wy0[b] && y - h < w.wy1[b];
        for (int p = 0; p < PILLARS && !s; p++) {
            float dx = x - w.px[p], dy = y - w.py[p];
            s = dx * dx + dy * dy < (w.pr[p] + 0.3f) * (w.pr[p] + 0.3f);
        }
#ifdef FOREST
        // On the game's ground, treadcore's: a cell is shut when any of its four tiles stops a tank.
        if (!s && w.tm) {
            int tx = (c % GRID) * 2, ty = (c / GRID) * 2;
            s = ((tile_at(w, tx, ty) | tile_at(w, tx + 1, ty) | tile_at(w, tx, ty + 1) | tile_at(w, tx + 1, ty + 1)) & T_SOLID) != 0u;
        }
#endif
        if (s) g.shut[c >> 5] |= 1u << (c & 31);
    }
}

// Steps from every open cell to the goal's (255: no way there).
__device__ void nav_field(const Grid& g, float gx, float gy, Nav& nv) {
    unsigned short q[GRID * GRID];
    for (int c = 0; c < GRID * GRID; c++) nv.d[c] = 255;
    nv.gx = gx; nv.gy = gy;
    int s0 = cell_of(gx, gy), head = 0, tail = 0;
    nv.gc = s0; nv.at = nv.now; nv.ver++;
    nv.d[s0] = 0;
    q[tail++] = (unsigned short)s0;
    while (head < tail) {
        int c = q[head++], cx = c % GRID, cy = c / GRID, dc = nv.d[c];
        if (dc >= 254) continue;
        const int nx[4] = {cx + 1, cx - 1, cx, cx}, ny[4] = {cy, cy, cy + 1, cy - 1};
        for (int k = 0; k < 4; k++) {
            if (nx[k] < 0 || ny[k] < 0 || nx[k] >= GRID || ny[k] >= GRID) continue;
            int n = ny[k] * GRID + nx[k];
            if (nv.d[n] != 255 || is_shut(g, n)) continue;
            nv.d[n] = (unsigned char)(dc + 1);
            q[tail++] = (unsigned short)n;
        }
    }
}

// The field, made if it is missing or stale (see Nav).
__device__ inline void nav_need(Nav& nv) {
    if (nv.gc < 0 || (cell_of(nv.gx, nv.gy) != nv.gc && nv.now - nv.at >= NAV_EVERY)) nav_field(*nv.g, nv.gx, nv.gy, nv);
}
// A new arena, or a wall fell: the grid again, and every field made on the old one forgotten.
__device__ inline void nav_reset(const Arena& w, Grid& g, Nav& a, Nav* b) {
    grid_build(w, g);
    a.gc = -1; a.g = &g; a.at = 0; a.stage = 0; a.ver++; a.bk_ver = -1;
    if (b) { b->gc = -1; b->g = &g; b->at = 0; b->stage = 0; b->ver++; b->bk_ver = -1; }
}

// THE WHOLE HULL'S WAY (Paul, 3 December 2026, watching the generations in the pac-maze: "we are still getting
// stuck on walls. is there a way to improve the nearest radius turning accuracy ... find bots that navigate
// without slowing down at corners"). The route's waypoint was the goal whenever a line of no width reached it,
// and else the next cell (two tiles) downhill: both graze a wall's corner that a hull of TANK_R cannot pass, and
// in the pac-maze the best generations spent 44 to 66 s of 120 pressed on walls, their rules steering, the net's
// gate shut. With CLEARANCE the waypoint is the goal or the cell in sight nearest the goal that the whole hull can
// drive to in a straight line, kept TANK_R from every wall and pillar and, past its first tiles, CLEAR_MARGIN more:
// the corner is rounded with room, and the tank aims beyond it instead of braking into it. 0: as before.
#ifndef CLEARANCE
#define CLEARANCE 1
#endif
#define CLEAR_MARGIN 0.4f
#define CLEAR_AHEAD 12
#define SIGHT_CELLS 4                // how far round the tank, in cells, the route looks for the hull's best cell
// THE ROUTE'S COST (Paul, 3 December 2026: "fix the speed"). The hull's way is dear: on calber one generation of the
// islands' own run played 30.9 s before CLEARANCE and 90.8 s with it, 118.9 s with NEAR's bend (a second route from
// the waypoint). One generation asked 694 million hull tests, 20.9 billion samples. Two changes give the same answers
// at less cost: the hull's test asks each wall, pillar and grove only at the samples along its own stretch of the line
// (ROUTE_NEAR_ONLY, below; the arcs and NEAR's whiskers likewise ask only those within their reach), and NEAR's bend is
// worked out again only when its waypoint, goal or field has changed. Kept routes were tried and dropped: a waypoint
// kept even 1.5 s made the tanks slower through the pac-maze's turns (3.00 tiles a second to 1.50, its fitness 1.51 to
// 0.90) and F3 0.41 to 0.28.
#ifndef ROUTE_NEAR_ONLY
#define ROUTE_NEAR_ONLY 1
#endif
// The room round a point: its distance to the nearest standing wall's face, pillar's rim or the arena's edge.
__device__ inline float clearance(const Arena& w, float x, float y) {
    float best = fminf(fminf(x, y), fminf(ARENA - x, ARENA - y));
#ifdef FOREST
    for (int b = 0; b < w.nwall; b++) {
        if (w.wx0[b] > w.wx1[b]) continue;
        float ex = fmaxf(fmaxf(w.wx0[b] - x, x - w.wx1[b]), 0.0f), ey = fmaxf(fmaxf(w.wy0[b] - y, y - w.wy1[b]), 0.0f);
        best = fminf(best, sqrtf(ex * ex + ey * ey));
    }
#endif
    for (int p = 0; p < PILLARS; p++) {
        float px = x - w.px[p], py = y - w.py[p];
        best = fminf(best, sqrtf(px * px + py * py) - w.pr[p]);
    }
#ifdef FOREST
    // The ground's tiles, looked for as far as treadcore's hull test looks (its d0): only less than TANK_R and the
    // margin is ever asked of it.
    if (w.tm) best = fminf(best, clearance_t(w, x, y, TANK_R + CLEAR_MARGIN + 1.0f));
#endif
    return best;
}
// Can the hull drive straight from a to b? Points every half tile past the start, each at least TANK_R (and a
// margin growing to CLEAR_MARGIN over its first two tiles) from every standing wall and pillar, and inside the
// arena. A tank already closer than that (pressed on a wall, as the pac-maze's east bar held the generations)
// is asked from where it stands: its own room, growing 0.3 a tile, so a way that leaves the wall passes and one
// that grazes along it or into it does not. (Asked the full room at once, nothing passed from a corner, and the
// route fell back to the cell that grazed it: M0080 sat 170 steps there.)
// TIGHT (> 0): the hull alone, that much room and no margin, for a passage only as wide as the tank: the gauntlet's
// S and 5 mazes and the trees, where nothing keeps a margin (asked one everywhere, the route turned the tanks away
// from every gap: M1 2 of 32 and M2 0 against main's 64 of 64, 3 December).
// D0: the start's room when the caller has it (route_from asks every test from one place), else worked out here.
__device__ inline bool hull_clear(const Arena& w, float ax, float ay, float bx, float by, float tight = -1.0f, float d0 = -1e30f) {
    float dx = bx - ax, dy = by - ay, d = sqrtf(dx * dx + dy * dy);
    if (d < 1e-3f) return true;
    if (d0 < -1e29f) d0 = clearance(w, ax, ay);
    int n = (int)(d * 2.0f) + 1;
#if ROUTE_NEAR_ONLY
    // ONLY WHAT IS NEAR THE LINE (Paul, 3 December 2026: "fix the speed"). One generation of the islands' run asked
    // 694 million of these tests, 20.9 billion samples, nearly all far from every wall, pillar and grove. The answer is
    // whether any sample is too near any of them (or off the arena), so it may be asked obstacle by obstacle, each only
    // at the samples along its own stretch of the line: the line within its box grown by the most room any sample asks
    // (RMAX), a circle's chord. The same samples, the same points, the same test: the same answer, at less cost. The
    // arena's edge: the inside of a box along a line is one stretch, so the first sample and the last are enough.
    // ROUTE_NEAR_ONLY=0: every sample against every one, as before.
    const float rmax = tight > 0.0f ? tight : TANK_R + CLEAR_MARGIN;
    auto room = [&](float s_) {
        float r = TANK_R + fminf(CLEAR_MARGIN, 0.2f * s_);
        if (tight > 0.0f) r = tight;
        else if (d0 < r) r = fminf(r, fmaxf(d0 - 0.05f, 0.0f) + 0.3f * s_);
        return r;
    };
    auto off = [&](int i) {
        float s_ = fminf(i * 0.5f, d), x = ax + dx * s_ / d, y = ay + dy * s_ / d;
        return x < TANK_R || y < TANK_R || x > ARENA - TANK_R || y > ARENA - TANK_R;
    };
    if (off(1) || off(n)) return false;
    const float ux = dx / d, uy = dy / d;
    // The samples (1..n, each at min(i/2, d)) whose distance along the line lies in [lo, hi], a sample to spare each end.
    auto span = [&](float lo, float hi, int& i0, int& i1) {
        i0 = max(1, (int)floorf(lo * 2.0f) - 1);
        i1 = min(n, (int)ceilf(hi * 2.0f) + 1);
    };
    // Along the line, the stretch inside a box [bx0, bx1] x [by0, by1] (slabs), or none.
    auto in_box = [&](float bx0, float bx1, float by0, float by1, float& lo, float& hi) {
        lo = 0.0f; hi = d;
        if (fabsf(ux) < 1e-7f) { if (ax < bx0 || ax > bx1) return false; }
        else { float t1 = (bx0 - ax) / ux, t2 = (bx1 - ax) / ux; lo = fmaxf(lo, fminf(t1, t2)); hi = fminf(hi, fmaxf(t1, t2)); }
        if (fabsf(uy) < 1e-7f) { if (ay < by0 || ay > by1) return false; }
        else { float t1 = (by0 - ay) / uy, t2 = (by1 - ay) / uy; lo = fmaxf(lo, fminf(t1, t2)); hi = fminf(hi, fmaxf(t1, t2)); }
        return lo <= hi + 1e-3f;
    };
    // Along the line, a circle's chord (centre, radius), or none.
    auto in_disc = [&](float cx, float cy, float rr, float& lo, float& hi) {
        float px = cx - ax, py = cy - ay, t0 = px * ux + py * uy, q = px * px + py * py - t0 * t0, h2 = rr * rr - q;
        if (h2 < -1e-3f) return false;
        float h = sqrtf(fmaxf(h2, 0.0f));
        lo = t0 - h; hi = t0 + h;
        return hi >= -1e-3f && lo <= d + 1e-3f;
    };
    float lo, hi;
    int i0, i1;
#ifdef FOREST
    for (int b = 0; b < w.nwall; b++) {
        if (w.wx0[b] > w.wx1[b]) continue;                  // fallen
        if (!in_box(w.wx0[b] - rmax - 1e-3f, w.wx1[b] + rmax + 1e-3f, w.wy0[b] - rmax - 1e-3f, w.wy1[b] + rmax + 1e-3f, lo, hi)) continue;
        span(lo, hi, i0, i1);
        for (int i = i0; i <= i1; i++) {
            float s_ = fminf(i * 0.5f, d), x = ax + dx * s_ / d, y = ay + dy * s_ / d, r = room(s_);
            float ex = fmaxf(fmaxf(w.wx0[b] - x, x - w.wx1[b]), 0.0f), ey = fmaxf(fmaxf(w.wy0[b] - y, y - w.wy1[b]), 0.0f);
            if (ex * ex + ey * ey < r * r) return false;
        }
    }
#endif
    for (int p = 0; p < PILLARS; p++) {
        if (!in_disc(w.px[p], w.py[p], w.pr[p] + rmax + 1e-3f, lo, hi)) continue;
        span(lo, hi, i0, i1);
        for (int i = i0; i <= i1; i++) {
            float s_ = fminf(i * 0.5f, d), x = ax + dx * s_ / d, y = ay + dy * s_ / d, r = room(s_);
            float px = x - w.px[p], py = y - w.py[p], m = w.pr[p] + r;
            if (px * px + py * py < m * m) return false;
        }
    }
#ifdef FOREST
    for (int g = 0; g < GROVES; g++) {
        float gr = w.gr[g] - GROVE_EDGE;
        if (gr <= 0.0f || !in_disc(w.gx[g], w.gy[g], gr + 1e-3f, lo, hi)) continue;
        span(lo, hi, i0, i1);
        for (int i = i0; i <= i1; i++) {
            float s_ = fminf(i * 0.5f, d), x = ax + dx * s_ / d, y = ay + dy * s_ / d;
            float gx = x - w.gx[g], gy = y - w.gy[g];
            if (gx * gx + gy * gy < gr * gr) return false;
        }
    }
    // The game's ground: treadcore's hull test at every sample, a solid tile nearer than the room asked, or deep forest.
    // The samples nearer this one than its tile's room to spare (T_DIST less the most room asked) and than the nearest
    // deep forest (T_DD) pass both, so they are leapt: the same answer, a read or two over open ground.
    if (w.tm)
        for (int i = 1; i <= n;) {
            float s_ = fminf(i * 0.5f, d), x = ax + dx * s_ / d, y = ay + dy * s_ / d;
            unsigned int c = tile_of(w, x, y);
            if (c & T_DEEP) return false;
            if (tile_near_t(w, x, y, room(s_))) return false;
            float lp = fminf((float)T_DIST(c) - rmax, (float)T_DD(c));
            i += max(1, (int)ceilf(2.0f * lp));
        }
#endif
    return true;
#else
    for (int i = 1; i <= n; i++) {
        float s_ = fminf(i * 0.5f, d), x = ax + dx * s_ / d, y = ay + dy * s_ / d;
        float r = TANK_R + fminf(CLEAR_MARGIN, 0.2f * s_);
        if (tight > 0.0f) r = tight;
        else if (d0 < r) r = fminf(r, fmaxf(d0 - 0.05f, 0.0f) + 0.3f * s_);
        if (x < TANK_R || y < TANK_R || x > ARENA - TANK_R || y > ARENA - TANK_R) return false;
#ifdef FOREST
        for (int b = 0; b < w.nwall; b++) {
            if (w.wx0[b] > w.wx1[b]) continue;              // fallen
            float ex = fmaxf(fmaxf(w.wx0[b] - x, x - w.wx1[b]), 0.0f), ey = fmaxf(fmaxf(w.wy0[b] - y, y - w.wy1[b]), 0.0f);
            if (ex * ex + ey * ey < r * r) return false;
        }
#endif
        for (int p = 0; p < PILLARS; p++) {
            float px = x - w.px[p], py = y - w.py[p], m = w.pr[p] + r;
            if (px * px + py * py < m * m) return false;
        }
#ifdef FOREST
        // A grove's core is no straight way, as line_clear has it (F2, round the trees: 64 of 64 on main, 0 when the
        // hull's test drove through them).
        for (int g = 0; g < GROVES; g++) {
            float gr = w.gr[g] - GROVE_EDGE;
            if (gr <= 0.0f) continue;
            float gx = x - w.gx[g], gy = y - w.gy[g];
            if (gx * gx + gy * gy < gr * gr) return false;
        }
        if (w.tm && (tile_near_t(w, x, y, r) || deep_forest_t(w, x, y))) return false;
#endif
    }
    return true;
#endif
}

// The route's line of no width to its goal: nothing of the arena's between (line_geo) and, on the game's ground, as
// treadcore's route has it -- no tile a tank cannot cross, and (DEEP, within the gun's reach) no deep forest at the
// half tiles along it. Not a shot's line: water does not stop a shell, but it stops a route.
__device__ inline bool thin_clear(const Arena& w, float x, float y, float gx, float gy, bool deep) {
    if (!line_geo(x, y, gx, gy, w)) return false;
#ifdef FOREST
    if (w.tm) {
        float dx = gx - x, dy = gy - y, gd = sqrtf(dx * dx + dy * dy);
        if (gd < 1e-6f) return true;
        float ux = dx / gd, uy = dy / gd;
        if (ray_tiles(w, x, y, ux, uy, 1e9f) < gd) return false;
        if (deep)
            for (int k = 1; k < (int)(gd * 2.0f);) {
                unsigned int c = tile_of(w, x + ux * k * 0.5f, y + uy * k * 0.5f);
                if (c & T_DEEP) return false;
                k += max(1, (int)ceilf(2.0f * (float)T_DD(c)));       // no deep forest nearer than T_DD: leapt
            }
    }
#endif
    return true;
}

__device__ inline int best_d_or(const Nav& nv, int c) { return nv.d[c] < 255 ? nv.d[c] : 0; }

// The route from a place: the bearing to the next waypoint (the neighbouring cell nearest the goal, or the
// goal itself when the line to it is clear; with CLEARANCE, the hull's way above), the route's length in tiles,
// and whether there is no way.
__device__ void route_from(const Nav& nv, const Arena& w, float x, float y, float* wx, float* wy, float* len, bool* walled, float d0 = -1e30f) {
    int c = cell_of(x, y), cx = c % GRID, cy = c / GRID, best = nv.d[c], bc = -1;
    for (int dy = -1; dy <= 1; dy++)
        for (int dx = -1; dx <= 1; dx++) {
            int ax = cx + dx, ay = cy + dy;
            if ((!dx && !dy) || ax < 0 || ay < 0 || ax >= GRID || ay >= GRID) continue;
            int n = ay * GRID + ax;
            if (nv.d[n] < best) { best = nv.d[n]; bc = n; }
        }
    *walled = best >= 255;
#if CLEARANCE
    // Within the gun's reach, a line of no width to the goal is the way, as before: a shell is that thin, and the
    // errand's "face it and shell it" waits on it (M0, round a bar to the pillbox: 1.00 on main, 0.75 without).
    if (!*walled && (nv.gx - x) * (nv.gx - x) + (nv.gy - y) * (nv.gy - y) < GUN_RANGE * GUN_RANGE && thin_clear(w, x, y, nv.gx, nv.gy, true)) {
        float dx = nv.gx - x, dy = nv.gy - y;
        *wx = nv.gx; *wy = nv.gy; *len = sqrtf(dx * dx + dy * dy);
        return;
    }
    if (!*walled) {
      if (d0 < -1e29f) d0 = clearance(w, x, y);
      // Two tiers: the hull with its margin, then (a passage only as wide as the tank) the hull alone.
      for (int tier = 0; tier < 2; tier++) {
        float tight = tier ? TANK_R - 0.1f : -1.0f;
        if (hull_clear(w, x, y, nv.gx, nv.gy, tight, d0)) {
            float dx = nv.gx - x, dy = nv.gy - y;
            *wx = nv.gx; *wy = nv.gy; *len = sqrtf(dx * dx + dy * dy);
            return;
        }
        // First the smooth line: down the field from this cell, CLEAR_AHEAD cells at most, the farthest the hull
        // reaches straight (A/B on the pac-maze, 3 December: this order kept the generations' speed through turns,
        // 1.59 tiles a second against 0.91 for the best cell alone, with walls at 3.3 s a run against 2.2).
        {
            int path[CLEAR_AHEAD], np = 0, cur = c;
            for (int k = 0; k < CLEAR_AHEAD; k++) {
                int ux = cur % GRID, uy = cur / GRID, nb = -1, nd = nv.d[cur];
                for (int dy = -1; dy <= 1; dy++)
                    for (int dx = -1; dx <= 1; dx++) {
                        int ax = ux + dx, ay = uy + dy;
                        if ((!dx && !dy) || ax < 0 || ay < 0 || ax >= GRID || ay >= GRID) continue;
                        if (nv.d[ay * GRID + ax] < nd) { nd = nv.d[ay * GRID + ax]; nb = ay * GRID + ax; }
                    }
                if (nb < 0) break;
                path[np++] = nb;
                cur = nb;
                if (nd == 0) break;
            }
            for (int i = np - 1; i >= 0; i--) {
                float px = (path[i] % GRID + 0.5f) * CELL, py = (path[i] / GRID + 0.5f) * CELL;
                if (hull_clear(w, x, y, px, py, tight, d0)) {
                    *wx = px; *wy = py;
                    *len = (nv.d[path[i]] + 1) * CELL + sqrtf((px - x) * (px - x) + (py - y) * (py - y));
                    return;
                }
            }
        }
        // Then THE BEST CELL IN SIGHT, when none down the field is the hull's. The field's own path hugs the walls (a cell is shut only when a wall is within
        // 0.9 of its middle), so every cell down it can be too near a wall for the hull, and the next cell grazed
        // the corner (the pac-maze's east bar held the generations there even with the hull's test). Of the cells
        // within SIGHT_CELLS of the tank and nearer the goal than its own, the nearest to the goal that the whole
        // hull reaches straight, the farther first among equals: up and round the corner with room. (Found in the
        // CPU's copy, treadcore-brain onenet_route.rs, whose test of a plain wall went to the corner.)
        int bd = 255, bn = -1;
        float bdist = -1.0f;
        for (int dy = -SIGHT_CELLS; dy <= SIGHT_CELLS; dy++)
            for (int dx = -SIGHT_CELLS; dx <= SIGHT_CELLS; dx++) {
                int ax = cx + dx, ay = cy + dy;
                if (ax < 0 || ay < 0 || ax >= GRID || ay >= GRID) continue;
                int n = ay * GRID + ax, dn = nv.d[n];
                if (dn >= nv.d[c] || dn > bd) continue;
                float px = (ax + 0.5f) * CELL, py = (ay + 0.5f) * CELL;
                float dd = (px - x) * (px - x) + (py - y) * (py - y);
                if (dn == bd && dd <= bdist) continue;
                if (!hull_clear(w, x, y, px, py, tight, d0)) continue;
                bd = dn; bn = n; bdist = dd;
            }
        if (bn >= 0) {
            float px = (bn % GRID + 0.5f) * CELL, py = (bn / GRID + 0.5f) * CELL;
            *wx = px; *wy = py;
            *len = (nv.d[bn] + 1) * CELL + sqrtf((px - x) * (px - x) + (py - y) * (py - y));
            return;
        }
      }
        // None the hull reaches straight: pressed in a corner. Two tiles straight away from the nearest face, out
        // of it (the old next cell grazed the very corner that held it).
        float best = 1e9f, ox = 0.0f, oy = 0.0f;
#ifdef FOREST
        for (int b = 0; b < w.nwall; b++) {
            if (w.wx0[b] > w.wx1[b]) continue;
            float cx_ = fminf(fmaxf(x, w.wx0[b]), w.wx1[b]), cy_ = fminf(fmaxf(y, w.wy0[b]), w.wy1[b]);
            float ex = x - cx_, ey = y - cy_, e = sqrtf(ex * ex + ey * ey);
            if (e < best && e > 1e-4f) { best = e; ox = ex / e; oy = ey / e; }
        }
        // And the ground's tiles two round, as treadcore's route asks them (off the map counts).
        if (w.tm) {
            int tx = (int)floorf(x), ty = (int)floorf(y);
            for (int oy_ = -2; oy_ <= 2; oy_++)
                for (int ox_ = -2; ox_ <= 2; ox_++) {
                    if (!(tile_at(w, tx + ox_, ty + oy_) & T_SOLID)) continue;
                    float bx_ = fmaxf((float)(tx + ox_), fminf(x, (float)(tx + ox_) + 1.0f)), by_ = fmaxf((float)(ty + oy_), fminf(y, (float)(ty + oy_) + 1.0f));
                    float ex = x - bx_, ey = y - by_, e = sqrtf(ex * ex + ey * ey);
                    if (e < best && e > 1e-4f) { best = e; ox = ex / e; oy = ey / e; }
                }
        }
#endif
        // Only for a hull that overlaps a wall (pushed in by its own speed): one merely beside a wall in a narrow way
        // keeps the old next cell below, as the mazes need.
        if (best < TANK_R - 0.05f) {
            *wx = fminf(fmaxf(x + 2.0f * ox, TANK_R), ARENA - TANK_R); *wy = fminf(fmaxf(y + 2.0f * oy, TANK_R), ARENA - TANK_R);
            *len = (best_d_or(nv, c) + 1) * CELL;
            return;
        }
    }
#endif
    // As before CLEARANCE, and after both its tiers find nothing: the goal by a line of no width, or the next cell.
    if (*walled || thin_clear(w, x, y, nv.gx, nv.gy, false)) {
        *wx = nv.gx; *wy = nv.gy;
        float dx = nv.gx - x, dy = nv.gy - y;
        *len = *walled ? RANGE : sqrtf(dx * dx + dy * dy);
        return;
    }
    *wx = (bc % GRID + 0.5f) * CELL; *wy = (bc / GRID + 0.5f) * CELL;
    *len = (best + 1) * CELL;
}

// Where a point is no place for a tank: off the arena, in a wall, on a pillar.
__device__ inline bool no_room(const Arena& w, float x, float y) {
    if (x < TANK_R || y < TANK_R || x > ARENA - TANK_R || y > ARENA - TANK_R) return true;
    for (int b = 0; b < w.nwall; b++)
        if (x > w.wx0[b] - TANK_R && x < w.wx1[b] + TANK_R && y > w.wy0[b] - TANK_R && y < w.wy1[b] + TANK_R) return true;
    for (int p = 0; p < PILLARS; p++) {
        float dx = x - w.px[p], dy = y - w.py[p];
        if (dx * dx + dy * dy < (w.pr[p] + TANK_R) * (w.pr[p] + TANK_R)) return true;
    }
#ifdef FOREST
    if (w.tm && no_room_t(w, x, y)) return true;
#endif
    return false;
}
// The same, asking only the walls and pillars in masks WM and PM (ROUTE_NEAR_ONLY: those near enough to matter).
__device__ inline bool no_room_of(const Arena& w, float x, float y, unsigned int wm, unsigned int pm) {
    if (x < TANK_R || y < TANK_R || x > ARENA - TANK_R || y > ARENA - TANK_R) return true;
    for (unsigned int m_ = wm; m_; m_ &= m_ - 1u) {
        int b = __ffs(m_) - 1;
        if (x > w.wx0[b] - TANK_R && x < w.wx1[b] + TANK_R && y > w.wy0[b] - TANK_R && y < w.wy1[b] + TANK_R) return true;
    }
    for (unsigned int m_ = pm; m_; m_ &= m_ - 1u) {
        int p = __ffs(m_) - 1;
        float dx = x - w.px[p], dy = y - w.py[p];
        if (dx * dx + dy * dy < (w.pr[p] + TANK_R) * (w.pr[p] + TANK_R)) return true;
    }
#ifdef FOREST
    if (w.tm && no_room_t(w, x, y)) return true;
#endif
    return false;
}
// The walls and pillars a point within REACH of (x, y) could meet (ROUTE_NEAR_ONLY): the rest are farther than a
// tank's radius from every such point, so no_room_of with these masks answers as no_room does.
__device__ inline void near_masks(const Arena& w, float x, float y, float reach, unsigned int& wm, unsigned int& pm) {
    wm = pm = 0u;
    for (int b = 0; b < w.nwall; b++)
        if (w.wx0[b] - TANK_R <= x + reach && w.wx1[b] + TANK_R >= x - reach && w.wy0[b] - TANK_R <= y + reach && w.wy1[b] + TANK_R >= y - reach) wm |= 1u << b;
    for (int p = 0; p < PILLARS; p++) {
        float m = w.pr[p] + TANK_R;
        if (w.px[p] - m <= x + reach && w.px[p] + m >= x - reach && w.py[p] - m <= y + reach && w.py[p] + m >= y - reach) pm |= 1u << p;
    }
}

// ITS OWN FUTURE, PROJECTED (the dynamic window's arcs, cheaply): the share of 1.5 s the tank could drive
// along an arc turning at k of half its turn rate before it meets a wall, a pillar or the arena's edge.
__device__ float arc_free(const Tank& me, const Arena& w, float k, unsigned int wm = ~0u, unsigned int pm = ~0u) {
    float v = fmaxf(me.v, 0.5f * VMAX), om = k * 0.5f * TURN, x = me.x, y = me.y, a = me.a;
    for (int i = 1; i <= 6; i++) {
        a += om * 0.25f;
        x += __cosf(a) * v * 0.25f;
        y += __sinf(a) * v * 0.25f;
#if ROUTE_NEAR_ONLY
        if (no_room_of(w, x, y, wm & ((1u << w.nwall) - 1u), pm & ((1u << PILLARS) - 1u))) return (i - 1) / 6.0f;
#else
        if (no_room(w, x, y)) return (i - 1) / 6.0f;
#endif
    }
    return 1.0f;
}
#endif

// treadcore's concealment (tank_seen_by, the pillboxes' choice of target): a tank deep in the trees is
// seen only from inside CONCEAL_RANGE. Without FOREST nothing hides.
__device__ inline bool hidden_from(float x, float y, float dist, const Arena& w) {
#ifdef FOREST
    return dist > CONCEAL_RANGE && (in_forest(x, y, w, CONCEAL_DEPTH) || (w.tm && deep_forest_t(w, x, y)));
#else
    return false;
#endif
}
#endif

__device__ inline float wrap(float a) {
    while (a > 3.14159265f) a -= 6.2831853f;
    while (a < -3.14159265f) a += 6.2831853f;
    return a;
}

#ifdef FOREST
// THE REWARD SENSE (Paul, 17 December 2026: "Perhaps add a new sense for crates or any reward"; and, of which inputs
// to give it, "I like 3: repurpose. Is there something useless?"). The net's inputs are full (two nets of 71 fill the
// card's 48 KB), so four of the least used carry it, measured on the four islands' champions over 125,000 steps of
// arena and game: input 31, a constant 1 that repeated the net's own bias, and the three pillbox rays behind the tank
// (AT_WORLD + 5, 6, 7), which a pillbox seldom lies in and which the nearest pillbox's own block already tells.
//   in[31]          reward far: 1 with no reward in sight, falling to 0 as the nearest comes to the tank
//   AT_WORLD + 5, 6 its bearing, sine and cosine (0 and 0 with none)
//   AT_WORLD + 7    its size: what it holds, of a crate's CRATE_SHELLS (at most 1; 0 with none)
// So a net trained before it reads what it always read wherever no reward is in sight: 1 where the constant was, and
// next to nothing where the rays were. A reward is in sight within VISION, the tank's own eyes, as treadcore's
// onenet_senses reads it; today a reward is a crate.
#ifndef CRATE_SHELLS_DEF
#define CRATE_SHELLS_DEF 6.0f
#endif
__device__ inline void reward_senses(const Tank& me, const Arena& w, float* in) {
    float bd = VISION, bx = 0.0f, by = 0.0f, bv = 0.0f;
    for (int k = 0; k < CRATES; k++) {
        if (w.cs[k] <= 0.0f) continue;
        float dx = w.cx[k] - me.x, dy = w.cy[k] - me.y, d = sqrtf(dx * dx + dy * dy);
        if (d < bd) { bd = d; bx = dx; by = dy; bv = w.cs[k]; }
    }
    float* x = in + AT_WORLD;
    if (bv > 0.0f) {
        float b = wrap(atan2f(by, bx) - me.a);
        in[31] = bd / VISION;
        x[5] = __sinf(b); x[6] = __cosf(b); x[7] = fminf(bv / CRATE_SHELLS_DEF, 1.0f);
    } else {
        in[31] = 1.0f;
        x[5] = x[6] = x[7] = 0.0f;
    }
}
#endif
// The sensors: what tank `me` can know, as 32 numbers in 0..1 or -1..1
// (and under WORLD twenty more, from AT_WORLD).
#ifndef NAV
struct Nav;
#endif
__device__ void sense(const Tank& me, const Tank& en, const Arena& w, float* in, const Nav* nv) {
#pragma unroll
    for (int r = 0; r < RAYS; r++) {
        float ang = me.a + r * (6.2831853f / RAYS);
        float dx = __cosf(ang), dy = __sinf(ang);
        float tw = ray_wall(me.x, me.y, dx, dy);
#pragma unroll
        for (int p = 0; p < PILLARS; p++) tw = fminf(tw, ray_circle(me.x, me.y, dx, dy, w.px[p], w.py[p], w.pr[p]));
#ifdef FOREST
        for (int b = 0; b < w.nwall; b++) tw = fminf(tw, ray_box(me.x, me.y, dx, dy, w.wx0[b], w.wy0[b], w.wx1[b], w.wy1[b]));
        // The game's ground: the first tile a tank cannot cross, as treadcore's rays (RANGE is as far as any of the
        // three channels reads, so the walk stops there).
        if (w.tm) tw = fminf(tw, ray_tiles(w, me.x, me.y, dx, dy, fminf(tw, RANGE)));
#endif
        float te = en.hp > 0.0f ? ray_circle(me.x, me.y, dx, dy, en.x, en.y, TANK_R) : 1e9f;
#ifdef WORLD
        // Own eyes reach VISION: the walls and pillars are the map, known;
        // a tank further off is not seen, in either channel.
        if (te > VISION) te = 1e9f;
        if (te < 1e8f && hidden_from(en.x, en.y, te, w)) te = 1e9f;
        float tp = 1e9f;
#pragma unroll
        for (int k = 0; k < PILLBOXES; k++)
            if (w.bhp[k] > 0.0f && !mine(w, k, me)) tp = fminf(tp, ray_circle(me.x, me.y, dx, dy, w.bx[k], w.by[k], PB_HIT));
        in[AT_WORLD + r] = (tp < tw && tp < RANGE) ? 1.0f - tp / RANGE : 0.0f;
#endif
        float near = fminf(fminf(tw, te), RANGE);
        in[2 * r] = 1.0f - near / RANGE;
        in[2 * r + 1] = (te < tw && te < RANGE) ? 1.0f - te / RANGE : 0.0f;
    }
    float b = wrap(atan2f(en.y - me.y, en.x - me.x) - me.a);
    float ex = en.sx - me.x, ey = en.sy - me.y;
    float sd = sqrtf(ex * ex + ey * ey);
    in[24] = me.v / VMAX;
    in[25] = me.hp / HP;
    in[26] = me.reload <= 0.0f ? 1.0f : 0.0f;
    in[27] = en.hp / HP;
    in[28] = __sinf(b);
    in[29] = __cosf(b);
    in[30] = (en.slife > 0.0f && sd < 10.0f) ? 1.0f - sd / 10.0f : 0.0f;
    in[31] = 1.0f;
#ifdef WORLD
    // The nearest live pillbox, and the tank's own gun. Twenty in all with
    // the twelve rays above: AT_WORLD + 0..11 rays, 12..17 the pillbox,
    // 18..19 the gun.
    float* x = in + AT_WORLD;
    int nk = -1;
    float nd = 1e9f;
#pragma unroll
    for (int k = 0; k < PILLBOXES; k++) {
        if (w.bhp[k] <= 0.0f || mine(w, k, me)) continue;
        float dx = w.bx[k] - me.x, dy = w.by[k] - me.y;
        float d = sqrtf(dx * dx + dy * dy);
        if (d < nd) { nd = d; nk = k; }
    }
    if (nk >= 0) {
        float pb = wrap(atan2f(w.by[nk] - me.y, w.bx[nk] - me.x) - me.a);
        x[12] = __sinf(pb);
        x[13] = __cosf(pb);
        x[14] = fmaxf(0.0f, 1.0f - nd / RANGE);
        x[15] = fmaxf(w.brl[nk], 0.0f) / PB_RELOAD; // 0: it can fire now
        x[16] = w.bhp[nk] / PB_HEALTH;
        x[17] = (nd <= PB_RANGE && line_clear(w.bx[nk], w.by[nk], me.x, me.y, w)) ? 1.0f : 0.0f; // it has you
    } else {
        x[12] = x[13] = x[14] = x[15] = x[16] = x[17] = 0.0f;
    }
    x[18] = me.shells / SHELLS;
    x[19] = fmaxf(me.reload, 0.0f) / RELOAD;
#endif
#ifdef FOREST
    reward_senses(me, w, in);
#endif
#ifdef NAV
    // The route, the arcs, the memory: from AT_NAV.
    float* r = in + AT_NAV;
    if (nv) {
        float rb = wrap(atan2f(me.navc[1] - me.y, me.navc[0] - me.x) - me.a);
        r[0] = __sinf(rb); r[1] = __cosf(rb);
        r[2] = fminf(me.navc[2] / RANGE, 1.0f);
        r[3] = me.navc[3];
    } else {
        r[0] = r[1] = r[2] = r[3] = 0.0f;
    }
    r[4] = me.navc[4]; r[5] = me.navc[5]; r[6] = me.navc[6];
    for (int m = 0; m < MEM; m++) r[7 + m] = me.mem[m];
#endif
#if NEAR_IN
    for (int k = 0; k < NEAR_IN; k++) in[AT_NEAR + k] = me.nearc[k];
#endif
}

// The brain: NIN -> H -> H -> NOUT, tanh throughout. `w` is in shared memory and
// every thread of the warp reads the same element at once.
__device__ void think(const float* __restrict__ w, const float* in, float* out) {
    const float* W1 = w;
    const float* b1 = W1 + NIN * H;
    const float* W2 = b1 + H;
    const float* b2 = W2 + H * H;
    const float* W3 = b2 + H;
    const float* b3 = W3 + H * NOUT;
    float h1[H], h2[H];
#pragma unroll
    for (int j = 0; j < H; j++) {
        float s = b1[j];
#pragma unroll
        for (int i = 0; i < NIN; i++) s = fmaf(W1[j * NIN + i], in[i], s);
        h1[j] = tanhf(s);
    }
#pragma unroll
    for (int j = 0; j < H; j++) {
        float s = b2[j];
#pragma unroll
        for (int i = 0; i < H; i++) s = fmaf(W2[j * H + i], h1[i], s);
        h2[j] = tanhf(s);
    }
#pragma unroll
    for (int k = 0; k < NOUT; k++) {
        float s = b3[k];
#pragma unroll
        for (int i = 0; i < H; i++) s = fmaf(W3[k * H + i], h2[i], s);
        out[k] = tanhf(s);
    }
}

#if ATTEND
// ---- ATTEND: THE TANK'S ATTENTION (A2 of orrery's *Where the Tank Looks*; Paul, 4 December: "lets impliment") -------
// orrery's tools/report/attend.py is the answer key; this is its port, and the two are held equal by a fixture
// (attend.py fixture; --parity-attend). The same 71 senses, read as tokens: 12 rays, 5 whiskers, 3 arcs, the enemy, the
// nearest pillbox, the waypoint, each projected by one matrix a kind to a latent of 8 and turned by its bearing (pair k
// by k+1 times it, by the angle-sum rule); and the tank's recent past, 8 moments kept one each 5 steps, each the heads'
// mean read plus a projection of the decision taken then, turned by its age. Four heads, each a query from the tank's
// own 11 values made unit length, score every token's unit latent at a temperature of their own, and read the latents
// by an online softmax: each token is made, scored and folded in, and none is stored. The tail is today's net reading
// all 71 inputs and the heads' 32 numbers (ATTEND-plus): with the heads' columns at zero it is M0083 to the bit,
// because each sum runs over the same inputs in the same order and then adds exact zeros.
__constant__ float at_ray_c[RAYS] = {1.000000000f, 0.866025404f, 0.500000000f, 0.000000000f, -0.500000000f, -0.866025404f, -1.000000000f, -0.866025404f, -0.500000000f, -0.000000000f, 0.500000000f, 0.866025404f};
__constant__ float at_ray_s[RAYS] = {0.000000000f, 0.500000000f, 0.866025404f, 1.000000000f, 0.866025404f, 0.500000000f, 0.000000000f, -0.500000000f, -0.866025404f, -1.000000000f, -0.866025404f, -0.500000000f};
__constant__ float at_wh_c[5] = {0.000000000f, 0.707106781f, 1.000000000f, 0.707106781f, 0.000000000f};
__constant__ float at_wh_s[5] = {-1.000000000f, -0.707106781f, 0.000000000f, 0.707106781f, 1.000000000f};
__constant__ float at_arc_c[3] = {0.707106781f, 1.000000000f, 0.707106781f};
__constant__ float at_arc_s[3] = {-0.707106781f, 0.000000000f, 0.707106781f};
__constant__ float at_age_c[MEMT] = {1.000000000f, 0.707106781f, 0.000000000f, -0.707106781f, -1.000000000f, -0.707106781f, -0.000000000f, 0.707106781f};
__constant__ float at_age_s[MEMT] = {0.000000000f, 0.707106781f, 1.000000000f, 0.707106781f, 0.000000000f, -0.707106781f, -1.000000000f, -0.707106781f};

__device__ inline void at_latent(const float* __restrict__ w, int po, int nf, int eo, const float* f, float* c) {
    for (int d = 0; d < DC; d++) {
        float s = w[eo + d];
        for (int i = 0; i < nf; i++) s = fmaf(w[po + d * nf + i], f[i], s);
        c[d] = s;
    }
}

__device__ inline void at_turn(float* c, float co, float si) {
    float cn = co, sn = si;
#pragma unroll
    for (int p = 0; p < DC / 2; p++) {
        float a = c[2 * p], b = c[2 * p + 1];
        c[2 * p] = a * cn - b * sn;
        c[2 * p + 1] = a * sn + b * cn;
        float t = cn * co - sn * si;
        sn = sn * co + cn * si;
        cn = t;
    }
}

__device__ inline void at_fold(float q[HEADS][DC], const float* __restrict__ T, const float* c, float* mx, float* den, float z[HEADS][DC]) {
    float nn = 0.0f;
#pragma unroll
    for (int d = 0; d < DC; d++) nn = fmaf(c[d], c[d], nn);
    float inv = nn > 1e-24f ? rsqrtf(nn) : 0.0f;
#pragma unroll
    for (int h = 0; h < HEADS; h++) {
        float sc = 0.0f;
#pragma unroll
        for (int d = 0; d < DC; d++) sc = fmaf(q[h][d], c[d], sc);
        sc *= T[h] * inv;
        float nm = fmaxf(mx[h], sc);
        float ra = mx[h] == -INFINITY ? 0.0f : expf(mx[h] - nm), rb = expf(sc - nm);
        den[h] = den[h] * ra + rb;
#pragma unroll
        for (int d = 0; d < DC; d++) z[h][d] = z[h][d] * ra + rb * c[d];
        mx[h] = nm;
    }
}

__device__ void think_attend(const float* __restrict__ w, const float* in, float* out, Tank& me) {
    const int SELFI[NSELF] = {24, 25, 26, 31, 32, 33, 34, AT_WORLD + 18, AT_WORLD + 19, AT_NAV + 7, AT_NAV + 8};
    float q[HEADS][DC];
#pragma unroll
    for (int h = 0; h < HEADS; h++) {
        float nn = 0.0f;
        for (int d = 0; d < DC; d++) {
            float v = w[AT_A0 + h * DC + d];
            for (int i = 0; i < NSELF; i++) v = fmaf(w[AT_A + (h * DC + d) * NSELF + i], in[SELFI[i]], v);
            q[h][d] = v;
            nn = fmaf(v, v, nn);
        }
        float inv = nn > 1e-24f ? rsqrtf(nn) : 0.0f;
        for (int d = 0; d < DC; d++) q[h][d] *= inv;
    }
    const float* T = w + AT_T;
    float mx[HEADS], den[HEADS], z[HEADS][DC];
    for (int h = 0; h < HEADS; h++) {
        mx[h] = -INFINITY; den[h] = 0.0f;
        for (int d = 0; d < DC; d++) z[h][d] = 0.0f;
    }
    float f[6], c[DC];
    for (int r = 0; r < RAYS; r++) {
        f[0] = in[2 * r]; f[1] = in[2 * r + 1]; f[2] = in[AT_WORLD + r];
        at_latent(w, AT_P_RAY, 3, AT_E + 0 * DC, f, c); at_turn(c, at_ray_c[r], at_ray_s[r]); at_fold(q, T, c, mx, den, z);
    }
    for (int k = 0; k < 5; k++) {
        f[0] = in[AT_NEAR + k];
        at_latent(w, AT_P_WHISKER, 1, AT_E + 1 * DC, f, c); at_turn(c, at_wh_c[k], at_wh_s[k]); at_fold(q, T, c, mx, den, z);
    }
    for (int k = 0; k < 3; k++) {
        f[0] = in[AT_NAV + 4 + k];
        at_latent(w, AT_P_ARC, 1, AT_E + 2 * DC, f, c); at_turn(c, at_arc_c[k], at_arc_s[k]); at_fold(q, T, c, mx, den, z);
    }
    bool seen = ATTEND_COMPASS;
    for (int r = 0; r < RAYS; r++) seen |= in[2 * r + 1] > 0.0f;
    if (in[27] > 0.0f && seen) {
        for (int i = 0; i < 4; i++) f[i] = in[27 + i];
        at_latent(w, AT_P_ENEMY, 4, AT_E + 3 * DC, f, c); at_turn(c, in[29], in[28]); at_fold(q, T, c, mx, den, z);
    }
    if (fabsf(in[AT_WORLD + 12]) + fabsf(in[AT_WORLD + 13]) > 1e-6f) {
        for (int i = 0; i < 6; i++) f[i] = in[AT_WORLD + 12 + i];
        at_latent(w, AT_P_PILLBOX, 6, AT_E + 4 * DC, f, c); at_turn(c, in[AT_WORLD + 13], in[AT_WORLD + 12]); at_fold(q, T, c, mx, den, z);
    }
    if (fabsf(in[AT_NAV]) + fabsf(in[AT_NAV + 1]) > 1e-6f) {
        f[0] = in[AT_NAV]; f[1] = in[AT_NAV + 1]; f[2] = in[AT_NAV + 2]; f[3] = in[AT_NAV + 3]; f[4] = in[AT_NEAR + 5]; f[5] = in[AT_NEAR + 6];
        at_latent(w, AT_P_WAYPOINT, 6, AT_E + 5 * DC, f, c); at_turn(c, in[AT_NAV + 1], in[AT_NAV]); at_fold(q, T, c, mx, den, z);
    }
    for (int a = 0; a < me.an; a++) {
        const float* m = me.aring[(me.ahead - a + MEMT) % MEMT];
        for (int d = 0; d < DC; d++) c[d] = m[d] + w[AT_E_MEM + d];
        at_turn(c, at_age_c[a], at_age_s[a]); at_fold(q, T, c, mx, den, z);
    }
    for (int h = 0; h < HEADS; h++)
        for (int d = 0; d < DC; d++) z[h][d] = den[h] > 0.0f ? z[h][d] / den[h] : 0.0f;
    // The tail, today's think() on [in; z]: the same sums in the same order, then the heads' columns.
    float h1[H], h2[H];
    for (int j = 0; j < H; j++) {
        float s = w[AT_B1 + j];
        for (int i = 0; i < NIN; i++) s = fmaf(w[AT_W1 + j * AT_IN + i], in[i], s);
        for (int h = 0; h < HEADS; h++)
            for (int d = 0; d < DC; d++) s = fmaf(w[AT_W1 + j * AT_IN + NIN + h * DC + d], z[h][d], s);
        h1[j] = tanhf(s);
    }
    for (int j = 0; j < H; j++) {
        float s = w[AT_B2 + j];
        for (int i = 0; i < H; i++) s = fmaf(w[AT_W2 + j * H + i], h1[i], s);
        h2[j] = tanhf(s);
    }
    for (int k = 0; k < NOUT; k++) {
        float s = w[AT_B3 + k];
        for (int i = 0; i < H; i++) s = fmaf(w[AT_W3 + k * H + i], h2[i], s);
        out[k] = tanhf(s);
    }
    // The moment, into the cache: the heads' mean read, and the decision just made (the net's own outputs).
    if (me.astep % AEVERY == 0) {
        me.ahead = (me.ahead + 1) % MEMT;
        float* m = me.aring[me.ahead];
        for (int d = 0; d < DC; d++) {
            float v = (z[0][d] + z[1][d] + z[2][d] + z[3][d]) / HEADS;
            for (int i = 0; i < NOUT; i++) v = fmaf(w[AT_P_ACT + d * NOUT + i], out[i], v);
            m[d] = v;
        }
        if (me.an < MEMT) me.an++;
    }
    me.astep++;
}
#endif

// A scripted tank: turn to the enemy, close to its range, fire when aimed
// within `tol` radians. The yardstick is (0.12, 11); a sparring partner
// draws both per block, so the learner meets bots good and bad.
// A scripted tank's skill: how true it must aim before it fires, the range it stands off at, and
// under WORLD its style (STYLES: 0 the script as it always was, the yardstick's and the hybrid's own).
struct Skill { float tol, range; int style; };
#ifdef WORLD
// Inside the gun's 10, as a treadcore bot stands off; sparring partners
// stand anywhere from 4 to 9.
#define YARDSTICK Skill{0.12f, 8.0f, 0}
#ifdef FOREST
#define STYLES 6               // and 5, the Lurker: waits in the trees' edge and shoots from cover
#else
#define STYLES 5               // the sparring partners' styles: the script, Raider, Castle, Expander, Timid
#endif
#define SPAR_NEAR 4.0f
#define SPAR_FAR 9.0f
#define FIRE_REACH GUN_RANGE
#else
#define YARDSTICK Skill{0.12f, 11.0f, 0}
#define SPAR_NEAR 6.0f
#define SPAR_FAR 20.0f
#define FIRE_REACH 35.0f
#endif

__device__ void scripted(const Tank& me, const Tank& en, Skill k, const Arena& w, float* out) {
    float dx = en.x - me.x, dy = en.y - me.y;
    float d = sqrtf(dx * dx + dy * dy);
    float b = wrap(atan2f(dy, dx) - me.a);
#ifdef WORLD
    // Under WORLD the turn is a heading error (see drive): the bearing itself.
    out[0] = fmaxf(-1.0f, fminf(1.0f, b / 3.14159265f));
#else
    out[0] = fmaxf(-1.0f, fminf(1.0f, 2.0f * b));
#endif
    out[1] = d > k.range + 3.0f ? 1.0f : (d < k.range - 3.0f ? -0.5f : 0.0f);
    out[2] = (fabsf(b) < k.tol && d < FIRE_REACH) ? 1.0f : -1.0f;
#ifdef WORLD
    // THE GAME'S STYLES (Paul, 4 November, of the Gladiator's gap: "Islands meet the game's styles").
    // A sparring partner plays one of treadcore's rules styles as a duel can show it, so a champion
    // learns the fights the game will give it: 1 Raider, goes and fights, closes to four and presses
    // while it is not the weaker or the enemy is hurt; 2 Castle, holds its ground and fires on what
    // comes into reach, never chasing; 3 Expander, takes the map, the nearest live pillbox shelled
    // first; 4 Timid, keeps away unless the odds are well on its side. 0 is the script above.
    if (k.style == 1) {
        if (me.hp >= en.hp || en.hp < 0.5f * HP) out[1] = d > 4.0f ? 1.0f : 0.0f;
    } else if (k.style == 2) {
        out[1] = 0.0f;
    } else if (k.style == 3) {
        int nk = -1;
        float nd = 1e9f;
        for (int q = 0; q < PILLBOXES; q++) {
            if (w.bhp[q] <= 0.0f) continue;
            float px = w.bx[q] - me.x, py = w.by[q] - me.y, pd = sqrtf(px * px + py * py);
            if (pd < nd) { nd = pd; nk = q; }
        }
        if (nk >= 0) {
            float pb = wrap(atan2f(w.by[nk] - me.y, w.bx[nk] - me.x) - me.a);
            out[0] = fmaxf(-1.0f, fminf(1.0f, pb / 3.14159265f));
            out[1] = nd > GUN_RANGE - 2.0f ? 1.0f : 0.0f;
            out[2] = (fabsf(pb) < k.tol && nd < GUN_RANGE) ? 1.0f : -1.0f;
        }
    } else if (k.style == 4) {
        if (!(me.hp > en.hp + 0.3f * HP) && d < 14.0f) {
            float away = wrap(b + 3.14159265f);
            out[0] = fmaxf(-1.0f, fminf(1.0f, away / 3.14159265f));
            out[1] = 1.0f;
        }
    }
#endif
#ifdef FOREST
    // 5, THE LURKER: into the nearest grove on the side that faces the enemy, deep enough to be hidden
    // (CONCEAL_DEPTH and a little), and when the enemy comes within the gun's reach out to the edge, where
    // its shot leaves the trees, to fire. A champion that meets one learns that an empty clearing may not
    // be empty. With no grove it is a Castle.
    if (k.style == 5) {
        int ng = -1;
        float gd = 1e9f;
        for (int g = 0; g < GROVES; g++) {
            if (w.gr[g] <= 0.0f) continue;     // no grove (the game's ground has its forest as tiles)
            float gx = w.gx[g] - me.x, gy = w.gy[g] - me.y, dd = sqrtf(gx * gx + gy * gy) - w.gr[g];
            if (dd < gd) { gd = dd; ng = g; }
        }
        out[1] = 0.0f;
        if (ng >= 0) {
            float ex = en.x - w.gx[ng], ey = en.y - w.gy[ng], el = fmaxf(sqrtf(ex * ex + ey * ey), 1e-3f);
            // Hidden while the enemy is out of reach; when it comes within the gun's reach, out to the
            // edge it faces, where a flat shot leaves the trees (treadcore refuses one from inside them).
            float depth = d < GUN_RANGE + 1.0f ? 0.2f : fminf(CONCEAL_DEPTH + 0.3f, w.gr[ng] * 0.5f);
            float tx = w.gx[ng] + ex / el * (w.gr[ng] - depth), ty = w.gy[ng] + ey / el * (w.gr[ng] - depth);
            float sx = tx - me.x, sy = ty - me.y, sd = sqrtf(sx * sx + sy * sy);
            if (sd > 0.6f) {
                float sb = wrap(atan2f(sy, sx) - me.a);
                out[0] = fmaxf(-1.0f, fminf(1.0f, sb / 3.14159265f));
                out[1] = sd > 2.0f ? 1.0f : 0.4f;
            }
        }
    }
    // WHAT THE TREES DO TO EVERY STYLE: an enemy hidden in them is not seen, so not steered at or shot
    // at (the tank keeps its heading); and treadcore refuses a flat shot with forest in the way, so a
    // scripted tank does not fire through trees. The Expander's shot at a pillbox needs the same line.
    if (k.style != 3) {
        if (hidden_from(en.x, en.y, d, w)) { out[0] = 0.0f; out[2] = -1.0f; }
        else if (out[2] > 0.0f && !line_clear(me.x, me.y, en.x, en.y, w)) out[2] = -1.0f;
    } else if (out[2] > 0.0f) {
        int nk = -1;
        float nd = 1e9f;
        for (int q = 0; q < PILLBOXES; q++) {
            if (w.bhp[q] <= 0.0f) continue;
            float px = w.bx[q] - me.x, py = w.by[q] - me.y, pd = sqrtf(px * px + py * py);
            if (pd < nd) { nd = pd; nk = q; }
        }
        if (nk >= 0 && !line_clear(me.x, me.y, w.bx[nk], w.by[nk], w)) out[2] = -1.0f;
    }
#endif
}

#if defined(NAV) && defined(HYBRID)
// THE RULES' ERRAND, AS THE GAME'S COMMANDER RUNS IT (ERRAND=0 to leave the script as it was). In the game
// the Gladiator's net has its say only in a duel, an enemy within reach; the rest of the time the Commander's
// rules play, and they go where they are going by map.route -- the proving ground's mazes are theirs, 100%.
// The arena's script steered straight at the enemy tank, so a maze task asked the net to do the Commander's
// work as well as its own. Under NAV the hybrid's rules follow the route sense to its goal: round a wall to
// an enemy tank (the gun stays the script's); to an enemy pillbox until it is in the gun's reach and outside
// its ring, then face it and shell it (through a wall that shuts it in, which falls); onto rubble, or a
// point, to stand on it. The net corrects them, as it corrects the Commander in the game.
#ifndef ERRAND
#define ERRAND 1
#endif
#ifndef GUARD_FIRST
#define GUARD_FIRST 1
#endif
#ifndef ANTI_SPIN
#define ANTI_SPIN 1
#endif
#define SPIN_TURN 0.6f                 // a turn past 0.6 (1.88 rad of heading error): the driver near its pivot (TURN_PIVOT 2 rad), crawling or still
#define SPIN_V 1.0f                    // tiles a second: no way made
#define SPIN_S 1.5f                    // seconds of it before the gate is held shut
#define SPIN_HOLD_S 2.0f               // seconds it is held shut
#define SPIN_GO 0.3f                   // the rules' speed above which they want way made
#define SPIN_WENT 2.0f                 // tiles driven since it was set down before the watchdog wakes: a journey, not a nudge
__device__ void errand(const Tank& me, const Tank& en, const Arena& w, const Nav& nv, float* r) {
    float wb = wrap(atan2f(me.navc[1] - me.y, me.navc[0] - me.x) - me.a);
    float gx = nv.gx - me.x, gy = nv.gy - me.y, gd = sqrtf(gx * gx + gy * gy);
    // The waypoint was the goal itself when the line to it was clear, or there was no way round (navc[7]).
    bool straight = me.navc[7] > 0.5f;
    if (nv.gx == en.x && nv.gy == en.y) {
        if (!straight) { r[0] = fmaxf(-1.0f, fminf(1.0f, wb / 3.14159265f)); r[1] = 1.0f; }
        return;
    }
    int q = -1;
    for (int k = 0; k < PILLBOXES; k++)
        if (fabsf(w.bx[k] - nv.gx) < 0.01f && fabsf(w.by[k] - nv.gy) < 0.01f) q = k;
#if GUARD_FIRST
    // THE GUARD FIRST (Paul, 3 December 2026: "such that they could possibly take out the inner pillbox, and base"):
    // on the pac-maze every generation came to the house's gate and shelled the pillbox while the castle tank beside
    // it shot back, and the castle took the shells; none took the house. A live enemy seen within the gun's reach, in
    // a clear line, is fought before the goal's pillbox: the script's answer (turn to it, stand off, fire when aimed)
    // stands. GUARD_FIRST=0: as before.
    if (q >= 0 && w.bhp[q] > 0.0f && w.bown[q] != me.side && en.hp > 0.0f) {
        float ex = en.x - me.x, ey = en.y - me.y, ed = sqrtf(ex * ex + ey * ey);
        if (ed < GUN_RANGE && !hidden_from(en.x, en.y, ed, w) && line_clear(me.x, me.y, en.x, en.y, w)) return;
    }
#endif
    if (q >= 0 && w.bhp[q] > 0.0f && w.bown[q] != me.side) {
        if (straight && gd < GUN_RANGE) {
            float pb = wrap(atan2f(gy, gx) - me.a);
            r[0] = fmaxf(-1.0f, fminf(1.0f, pb / 3.14159265f));
            r[1] = gd > GUN_RANGE - 0.5f ? 1.0f : 0.0f;
            r[2] = fabsf(pb) < 0.08f ? 1.0f : -1.0f;
        } else {
            r[0] = fmaxf(-1.0f, fminf(1.0f, wb / 3.14159265f)); r[1] = 1.0f; r[2] = -1.0f;
        }
        return;
    }
    if (q >= 0 && w.bhp[q] > 0.0f) { r[1] = 0.0f; r[2] = -1.0f; return; }   // ours already: hold it
    r[0] = fmaxf(-1.0f, fminf(1.0f, wb / 3.14159265f));
    r[1] = gd > 0.8f ? 1.0f : 0.0f;
    r[2] = -1.0f;
}
#endif

#if CENSUS
// ---- THE CENSUS'S SWITCHES (M1 of orrery's *Where the Tank Looks*; Paul, 4 December: "lets impliment") ----------
// A census build (make ... R_CENSUS=1, never a training build) can play a net with its senses altered, to measure what
// each is worth by taking it away (E1), how wrong it may be (E2), and whether the ray slots mean directions or places
// (E3). `--champions A.bin,A.bin@rays:zero+compass:sight,...`: each champion after `@` carries switches joined by `+`,
// GROUP:OP[=V]. The gauntlet plays every champion on the same seed and writes each against the first, paired, file by
// file (run_gauntlet's PAIRED rows), so a variant's loss is read run for run with its standard error.
//   groups  rays 0-23, prays 35-46, body 24-31, compass 27-29, rules 32-34, slot 47-54, route 55-58, arcs 59-61,
//           memory 62-63, near 64-70, whiskers 64-68, world 35-54, nav 55-63, an index or a range "40-44"
//   ops     zero; hold=V; scale=A; offset=B; noise=S (Gaussian, the run's own key); stale=K (K steps old, at most 10);
//           compass:sight (27-29 zero unless a ray sees the enemy: the game's player's view);
//           rays:turn=K (slot r reads ray r - K), rays:shuffle=SEED, rays:mirror (left for right in every sense that
//           has a side; the net's turn is mirrored back, so a net that learned symmetry plays as it did)
// The switches act on the 71 numbers after the rules' three are in, before the net reads them. With none, a census
// build plays a net exactly as a training build does (the acceptance test: the anchor's gauntlet to the seed).
#define CMAX 16
#define CSTALE 11
enum { C_ZERO = 1, C_HOLD, C_SCALE, C_OFFSET, C_NOISE, C_STALE, C_SIGHT, C_PERM, C_MIRROR };
struct CSwitch { int op, lo, hi; float v; };
__constant__ CSwitch c_sw[CMAX];
__constant__ int c_n;
__constant__ int c_perm[RAYS];

__device__ void census_in(float* in, Tank& me) {
    if (c_n == 0) return;
    unsigned int step = me.cstep++;
    if (step == 0) me.cseed = mix(__float_as_uint(me.x), __float_as_uint(me.y));
    int now = step % CSTALE;
    for (int i = 0; i < NIN; i++) me.cpast[now][i] = in[i];
    for (int s = 0; s < c_n; s++) {
        CSwitch q = c_sw[s];
        if (q.op == C_PERM) {
            float t[3 * RAYS];
            for (int r = 0; r < RAYS; r++) { t[3 * r] = in[2 * r]; t[3 * r + 1] = in[2 * r + 1]; t[3 * r + 2] = in[AT_WORLD + r]; }
            for (int r = 0; r < RAYS; r++) { int k = c_perm[r]; in[2 * r] = t[3 * k]; in[2 * r + 1] = t[3 * k + 1]; in[AT_WORLD + r] = t[3 * k + 2]; }
        } else if (q.op == C_MIRROR) {
            float t[3 * RAYS];
            for (int r = 0; r < RAYS; r++) { t[3 * r] = in[2 * r]; t[3 * r + 1] = in[2 * r + 1]; t[3 * r + 2] = in[AT_WORLD + r]; }
            for (int r = 0; r < RAYS; r++) { int k = (RAYS - r) % RAYS; in[2 * r] = t[3 * k]; in[2 * r + 1] = t[3 * k + 1]; in[AT_WORLD + r] = t[3 * k + 2]; }
            in[28] = -in[28];                                   // the enemy's bearing, its sine
            in[32] = -in[32];                                   // the rules' turn
            in[AT_WORLD + 12] = -in[AT_WORLD + 12];             // the pillbox's bearing, its sine
#ifdef NAV
            in[AT_NAV] = -in[AT_NAV];                           // the waypoint's bearing, its sine
            float a = in[AT_NAV + 4]; in[AT_NAV + 4] = in[AT_NAV + 6]; in[AT_NAV + 6] = a;   // the arcs
#endif
#if NEAR_IN
            for (int k = 0; k < 2; k++) { float b = in[AT_NEAR + k]; in[AT_NEAR + k] = in[AT_NEAR + 4 - k]; in[AT_NEAR + 4 - k] = b; }
            in[AT_NEAR + 5] = -in[AT_NEAR + 5];                 // the bend
#endif
        } else if (q.op == C_SIGHT) {
            bool seen = false;
            for (int r = 0; r < RAYS; r++) seen |= in[2 * r + 1] > 0.0f;
            if (!seen) in[27] = in[28] = in[29] = 0.0f;
        } else {
            for (int i = q.lo; i <= q.hi && i < NIN; i++) {
                float x = in[i];
                if (q.op == C_ZERO) x = 0.0f;
                else if (q.op == C_HOLD) x = q.v;
                else if (q.op == C_SCALE) x *= q.v;
                else if (q.op == C_OFFSET) x += q.v;
                else if (q.op == C_NOISE) x += q.v * gauss(mix(mix(me.cseed, step), (unsigned int)i));
                else if (q.op == C_STALE) { int k = min((int)q.v, min((int)step, CSTALE - 1)); x = me.cpast[(step - k) % CSTALE][i]; }
                in[i] = x;
            }
        }
    }
}

__device__ inline void census_out(float* out) {
    for (int s = 0; s < c_n; s++)
        if (c_sw[s].op == C_MIRROR) out[0] = -out[0];           // the net's turn, back into the world as it is
}
#endif

#ifdef NAV
// The route, the arcs and NEAR's seven, worked out afresh for tank `me` (decide does it every NAV_SENSE steps and keeps
// them; --parity-senses calls it once a situation, so the CPU's copy is held to this one and not to a copy of it).
__device__ void nav_refresh(Tank& me, const Arena& w, Nav* nv) {
    float d0 = -1e30f;
#if CLEARANCE
    // The tank's own room, asked once: the straight test and the route ask every test from here.
    if (nv) d0 = clearance(w, me.x, me.y);
    if (nv && hull_clear(w, me.x, me.y, nv->gx, nv->gy, -1.0f, d0)) {
#else
    if (nv && line_clear(me.x, me.y, nv->gx, nv->gy, w)) {
#endif
        // The way is the straight line: no field needed (route_from's own answer when the line is clear).
        float dx = nv->gx - me.x, dy = nv->gy - me.y;
        me.navc[0] = nv->gx; me.navc[1] = nv->gy; me.navc[2] = sqrtf(dx * dx + dy * dy); me.navc[3] = 0.0f; me.navc[7] = 1.0f;
    } else if (nv) {
        float wx, wy, len;
        bool walled;
        nav_need(*nv);
        route_from(*nv, w, me.x, me.y, &wx, &wy, &len, &walled, d0);
        me.navc[0] = wx; me.navc[1] = wy; me.navc[2] = len; me.navc[3] = walled ? 1.0f : 0.0f;
        me.navc[7] = (wx == nv->gx && wy == nv->gy) ? 1.0f : 0.0f;
    }
#if ROUTE_NEAR_ONLY
    // The arcs (1.5 s at their speed) and the whiskers (NEAR_RANGE) reach no farther than this from the tank.
    unsigned int nwm, npm;
    near_masks(w, me.x, me.y, fmaxf(1.5f * fmaxf(me.v, 0.5f * VMAX), NEAR_RANGE_OR_0) + 0.01f, nwm, npm);
    me.navc[4] = arc_free(me, w, -1.0f, nwm, npm); me.navc[5] = arc_free(me, w, 0.0f, nwm, npm); me.navc[6] = arc_free(me, w, 1.0f, nwm, npm);
#else
    me.navc[4] = arc_free(me, w, -1.0f); me.navc[5] = arc_free(me, w, 0.0f); me.navc[6] = arc_free(me, w, 1.0f);
#endif
#if NEAR_IN
    for (int k = 0; k < 5; k++) {
        float a = me.a + (k - 2) * 0.78539816f, f = 1.0f;
        for (int i = 1; i <= (int)(NEAR_RANGE * 2.0f); i++) {
            float s_ = i * 0.5f;
#if ROUTE_NEAR_ONLY
            if (no_room_of(w, me.x + __cosf(a) * s_, me.y + __sinf(a) * s_, nwm, npm)) { f = (s_ - 0.5f) / NEAR_RANGE; break; }
#else
            if (no_room(w, me.x + __cosf(a) * s_, me.y + __sinf(a) * s_)) { f = (s_ - 0.5f) / NEAR_RANGE; break; }
#endif
        }
        me.nearc[k] = f;
    }
    float wpx = me.navc[0] - me.x, wpy = me.navc[1] - me.y;
    me.nearc[5] = 0.0f;
    me.nearc[6] = fminf(sqrtf(wpx * wpx + wpy * wpy) / RANGE, 1.0f);
    if (nv && me.navc[7] < 0.5f) {
        // The bend: the route again from the waypoint, and the turn between the two legs.
        float w2x, w2y, l2;
        bool wl2;
        if (nv->bk_ver == nv->ver && nv->bk_wx == me.navc[0] && nv->bk_wy == me.navc[1] && nv->bk_gx == nv->gx && nv->bk_gy == nv->gy) {
            w2x = nv->bk_w2x; w2y = nv->bk_w2y;
        } else {
            route_from(*nv, w, me.navc[0], me.navc[1], &w2x, &w2y, &l2, &wl2);
            nv->bk_ver = nv->ver; nv->bk_wx = me.navc[0]; nv->bk_wy = me.navc[1]; nv->bk_gx = nv->gx; nv->bk_gy = nv->gy;
            nv->bk_w2x = w2x; nv->bk_w2y = w2y;
        }
        float b1 = atan2f(wpy, wpx), b2 = atan2f(w2y - me.navc[1], w2x - me.navc[0]);
        me.nearc[5] = wrap(b2 - b1) / 3.14159265f;
    }
#endif
}
#endif

#if defined(NAV) && defined(FOREST)
// THE SPARRING PARTNER'S WAY ROUND (the game's rules go where they go by map.route): on the game's ground a partner that
// closes on its enemy takes the route round the water and the walls, as the learner's errand does, instead of pressing
// on the bank for the whole duel. Only on the ground (the old arena's partners drive as they did), and only the styles
// that close (not the Expander, bound for a pillbox, nor the Timid). The route and the arcs every NAV_SENSE steps, as
// a net's.
__device__ inline void spar_route(Tank& me, const Arena& w, Nav* nv, Skill k, float* out) {
    if (!w.tm || me.hp <= 0.0f) return;
    if (me.tick++ % NAV_SENSE == 0) nav_refresh(me, w, nv);
    if (out[1] <= 0.0f || me.navc[7] > 0.5f || k.style == 3 || k.style == 4) return;
    float wb = wrap(atan2f(me.navc[1] - me.y, me.navc[0] - me.x) - me.a);
    out[0] = fmaxf(-1.0f, fminf(1.0f, wb / 3.14159265f));
}
#endif

// What a net-driven tank does. Returns 1 when the net's own say reached the tank.
__device__ int decide(const float* __restrict__ wt, Tank& me, const Tank& en, const Arena& w, float* in, float* out, Nav* nv = nullptr) {
#ifdef NAV
    if (me.tick++ % NAV_SENSE == 0) nav_refresh(me, w, nv);
#endif
    sense(me, en, w, in, nv);
#ifdef HYBRID
    float rules[3];
    scripted(me, en, YARDSTICK, w, rules);
#if defined(NAV) && ERRAND
    if (nv) errand(me, en, w, *nv, rules);
#endif
    in[32] = rules[0]; in[33] = rules[1]; in[34] = rules[2];
#if CENSUS
    census_in(in, me);
#endif
#if ATTEND
    think_attend(wt, in, out, me);
#else
    think(wt, in, out);
#endif
#if CENSUS
    census_out(out);
#endif
    bool open = out[3] > 0.0f;
#if defined(NAV) && ANTI_SPIN
    // THE GATE'S WATCHDOG (Paul, 3 December 2026: "yes continue. build the anti-spin"). On the pac-maze's empty gun
    // M0083 opened its gate and asked a full turn every step for 150 s: the driver pivots past TURN_PIVOT, the error
    // never closes, and the tank spun on one spot (and the same in treadcore's game). A gate open on a turn past
    // SPIN_TURN (by the driver's pivot) while the tank makes under SPIN_V tiles a second, for SPIN_S seconds, is held shut
    // SPIN_HOLD_S: the rules drive the tank out, then the net has its say again. ANTI_SPIN=0: as before.
    // ONLY THE NET'S SPIN: the rules want way made (speed past SPIN_GO) and their own turn would not pivot. And ONLY A
    // JOURNEY STOPPED: the tank has driven SPIN_WENT tiles since it was set down (not half a tile's roll at the start). The first watchdog counted every hard turn standing
    // still, and T3 (take the ground and hold it) fell from 256 of 256 to 0. There the nets turn on their spawn and never
    // fire: their own pillbox kills the raider. Held shut at 1.5 s, the rules fired at the raider 25 tiles off, the
    // shells died at 10 tiles in their own pillbox, and it fell. A tank that has not set out is not stalled.
    if (me.went < SPIN_WENT) me.went += me.v * DT;
    if (me.spin_hold > 0.0f) { me.spin_hold -= DT; open = false; }
    else if (open && me.went >= SPIN_WENT && rules[1] > SPIN_GO && fabsf(rules[0]) <= SPIN_TURN
             && fabsf(fmaxf(-1.0f, fminf(1.0f, rules[0] + out[0]))) > SPIN_TURN && me.v < SPIN_V) {
        me.spin_t += DT;
        if (me.spin_t >= SPIN_S - 1e-4f) { me.spin_hold = SPIN_HOLD_S; me.spin_t = 0.0f; open = false; }
    } else me.spin_t = 0.0f;
#endif
#pragma unroll
    for (int i = 0; i < 3; i++) out[i] = open ? fmaxf(-1.0f, fminf(1.0f, rules[i] + out[i])) : rules[i];
#ifdef NAV
    for (int m = 0; m < MEM; m++) me.mem[m] = out[NOUT_BASE + m];
#endif
    return open ? 1 : 0;
#else
    think(wt, in, out);
#ifdef NAV
    for (int m = 0; m < MEM; m++) me.mem[m] = out[NOUT_BASE + m];
#endif
    return 1;
#endif
}

__device__ void drive(Tank& t, const float* act, const Arena& w) {
    if (t.hp <= 0.0f) return;
#ifdef WORLD
    // treadcore's driver (treadcore-sim, the tank's step): the turn output
    // names a heading error, as a waypoint does there (-1..1 is -pi..pi);
    // the hull turns toward it at most TURN a second; past TURN_BRAKE_ANGLE
    // the tank eases off, to TURN_CRAWL for a turn right round, and past
    // TURN_PIVOT it pivots where it stands. Speed comes up at ACCEL and goes
    // down at BRAKE. There is no reverse in treadcore, so none here.
    float err = act[0] * 3.14159265f, ae = fabsf(err);
    float top = VMAX;
    if (ae > TURN_BRAKE_ANGLE) {
        float over = fminf(fmaxf((ae - TURN_BRAKE_ANGLE) / (3.14159265f - TURN_BRAKE_ANGLE), 0.0f), 1.0f);
        top = ae > TURN_PIVOT ? 0.0f : VMAX * (1.0f - over * (1.0f - TURN_CRAWL));
    }
#ifdef FOREST
    // Terrain::Forest's move_cost: a tank in the trees goes at 1/1.8 of its speed.
    if (in_forest(t.x, t.y, w, 0.0f)) top /= FOREST_COST;
    // On the game's ground, the move_cost of the tile it is on: a road 0.6 (VMAX / 0.6, the game's 1.67 of its speed
    // on the speed sense), forest 1.8, rubble 1.5.
    // The throttle is a share of that ground's speed, as the game's tank goes at its ground's best.
    float ox_ = t.x, oy_ = t.y, ground = 1.0f;
    if (w.tm) {
        unsigned int k_ = T_KIND(tile_of(w, t.x, t.y));
        ground = k_ == 1u ? 1.0f / 0.6f : k_ == 2u ? 1.0f / FOREST_COST : k_ == 3u ? 1.0f / 1.5f : 1.0f;
        top *= ground;
    }
#else
    const float ground = 1.0f;
#endif
    float want = fminf(fmaxf(act[1], 0.0f) * VMAX * ground, top);
    t.v = t.v < want ? fminf(t.v + ACCEL * DT, want) : fmaxf(t.v - BRAKE * DT, want);
    t.a = wrap(t.a + fminf(fmaxf(err, -TURN * DT), TURN * DT));
#else
    t.a = wrap(t.a + act[0] * TURN * DT);
    t.v += (act[1] * VMAX - t.v) * 0.3f;
#endif
    t.x = fminf(fmaxf(t.x + __cosf(t.a) * t.v * DT, TANK_R), ARENA - TANK_R);
    t.y = fminf(fmaxf(t.y + __sinf(t.a) * t.v * DT, TANK_R), ARENA - TANK_R);
#pragma unroll
    for (int p = 0; p < PILLARS; p++) {
        float dx = t.x - w.px[p], dy = t.y - w.py[p];
        float d = sqrtf(dx * dx + dy * dy), m = w.pr[p] + TANK_R;
        if (d < m && d > 1e-4f) { t.x = w.px[p] + dx / d * m; t.y = w.py[p] + dy / d * m; t.v *= 0.5f; }
    }
#ifdef FOREST
    for (int b = 0; b < w.nwall; b++) {
        float cx = fminf(fmaxf(t.x, w.wx0[b]), w.wx1[b]), cy = fminf(fmaxf(t.y, w.wy0[b]), w.wy1[b]);
        float dx = t.x - cx, dy = t.y - cy, d = sqrtf(dx * dx + dy * dy);
        if (d < TANK_R) {
            if (d > 1e-4f) { t.x = cx + dx / d * TANK_R; t.y = cy + dy / d * TANK_R; }
            else { t.x -= __cosf(t.a) * t.v * DT; t.y -= __sinf(t.a) * t.v * DT; }
            t.v *= 0.5f;
        }
    }
    // The game's ground, as treadcore moves a tank: a step onto a tile it cannot cross is not taken, and it stops.
    if (w.tm && (tile_of(w, t.x, t.y) & T_SOLID)) { t.x = ox_; t.y = oy_; t.v = 0.0f; }
#endif
#ifdef WORLD
    // A pillbox, live or rubble, is driven round as a pillar is.
#pragma unroll
    for (int k = 0; k < PILLBOXES; k++) {
        float dx = t.x - w.bx[k], dy = t.y - w.by[k];
        float d = sqrtf(dx * dx + dy * dy), m = PB_R + TANK_R;
        if (d < m && d > 1e-4f) { t.x = w.bx[k] + dx / d * m; t.y = w.by[k] + dy / d * m; t.v *= 0.5f; }
    }
#endif
    t.reload -= DT;
#ifdef WORLD
    if (act[2] > 0.0f && t.reload <= 0.0f && t.slife <= 0.0f && t.shells >= 1.0f) {
        t.shells -= 1.0f;
#else
    if (act[2] > 0.0f && t.reload <= 0.0f && t.slife <= 0.0f) {
#endif
        t.sdx = __cosf(t.a) * SSPEED; t.sdy = __sinf(t.a) * SSPEED;
        t.sx = t.x + __cosf(t.a) * (TANK_R + 0.2f); t.sy = t.y + __sinf(t.a) * (TANK_R + 0.2f);
        t.slife = SLIFE; t.reload = RELOAD;
    }
}

// A shell's flight, a tenth of a second in two halves so it cannot pass
// through a tank. Returns 1 for a hit.
__device__ int fly(Tank& t, Tank& en, const Arena& w) {
    if (t.slife <= 0.0f) return 0;
#pragma unroll
    for (int k = 0; k < 2; k++) {
        t.sx += t.sdx * DT * 0.5f; t.sy += t.sdy * DT * 0.5f;
        if (t.sx < 0 || t.sy < 0 || t.sx > ARENA || t.sy > ARENA) { t.slife = 0; return 0; }
#pragma unroll
        for (int p = 0; p < PILLARS; p++) {
            float dx = t.sx - w.px[p], dy = t.sy - w.py[p];
            if (dx * dx + dy * dy < w.pr[p] * w.pr[p]) { t.slife = 0; return 0; }
        }
        float dx = t.sx - en.x, dy = t.sy - en.y;
        if (en.hp > 0.0f && dx * dx + dy * dy < TANK_R * TANK_R) { en.hp -= 1.0f; t.slife = 0; return 1; }
    }
    t.slife -= DT;
    return 0;
}

#ifdef WORLD
// A shell's flight under WORLD: 40 tiles/s is four tiles a step, past a
// tank of hit radius 0.8 in one half-step, so the path is tested whole, as
// a segment, and the first thing on it takes the shell: a wall or pillar
// stops it, the enemy within HIT_R is hit for DAMAGE, a live pillbox within
// PB_HIT is hit for DAMAGE. Returns 0 nothing, 1 the tank, 2 a pillbox,
// 3 a pillbox destroyed.
__device__ int fly_world(Tank& t, Tank& en, Arena& w) {
    if (t.slife <= 0.0f) return 0;
    float dx = t.sdx / SSPEED, dy = t.sdy / SSPEED;
    float L = fminf(SSPEED * DT, t.slife * SSPEED);
    float hit = L;
    int what = 0, box = -1;
    float tw = ray_wall(t.sx, t.sy, dx, dy);
    if (tw < hit) { hit = tw; what = 9; }
#pragma unroll
    for (int p = 0; p < PILLARS; p++) {
        float tp = ray_circle_in(t.sx, t.sy, dx, dy, w.px[p], w.py[p], w.pr[p]);
        if (tp < hit) { hit = tp; what = 9; }
    }
#ifdef FOREST
    int wall = -1;
    for (int b = 0; b < w.nwall; b++) {
        float tb = ray_box(t.sx, t.sy, dx, dy, w.wx0[b], w.wy0[b], w.wx1[b], w.wy1[b]);
        if (tb < hit) { hit = tb; what = 9; wall = b; }
    }
    // The game's ground: the first tile on the shell's path that stops a flat shot (forest, wall, concrete). The
    // ground's walls do not fall here (the game's fall to the mortar's splash; a window is laid fresh each duel).
    if (w.tm) {
        float tt = ray_tiles(w, t.sx, t.sy, dx, dy, hit, T_FIRE);
        if (tt < hit) { hit = tt; what = 9; wall = -1; }
    }
    // blocks_fire: a flat shot stops in the trees (past the half tile of a grove's edge it may skim). A
    // shell fired from deep in a grove stops where it starts, as treadcore refuses the shot outright.
#pragma unroll
    for (int g = 0; g < GROVES; g++) {
        float r = w.gr[g] - GROVE_EDGE;
        if (r <= 0.0f) continue;
        float tg = ray_circle_in(t.sx, t.sy, dx, dy, w.gx[g], w.gy[g], r);
        if (tg < hit) { hit = tg; what = 9; }
    }
#endif
    if (en.hp > 0.0f) {
        float te = ray_circle_in(t.sx, t.sy, dx, dy, en.x, en.y, HIT_R);
        if (te < hit) { hit = te; what = 1; }
    }
#pragma unroll
    for (int k = 0; k < PILLBOXES; k++) {
        if (w.bhp[k] <= 0.0f || mine(w, k, t)) continue;
        float tb = ray_circle_in(t.sx, t.sy, dx, dy, w.bx[k], w.by[k], PB_HIT);
        if (tb < hit) { hit = tb; what = 2; box = k; }
    }
    if (what == 0) {
        t.sx += dx * L; t.sy += dy * L;
        t.slife -= DT;
        return 0;
    }
    t.slife = 0.0f;
#ifdef FOREST
    // THE BREACH: a wall takes the shot, and at WALL_HP gone a gap of WALL_GAP opens where it struck.
    if (what == 9 && wall >= 0 && w.whp[wall] > 0.0f) {
        w.whp[wall] -= DAMAGE;
        if (w.whp[wall] <= 0.0f) {
            float hx = t.sx + dx * hit, hy = t.sy + dy * hit;
            bool along_x = w.wx1[wall] - w.wx0[wall] >= w.wy1[wall] - w.wy0[wall];
            float lo = along_x ? w.wx0[wall] : w.wy0[wall], hi = along_x ? w.wx1[wall] : w.wy1[wall];
            float h = fminf(fmaxf(along_x ? hx : hy, lo), hi), g0 = h - 0.5f * WALL_GAP, g1 = h + 0.5f * WALL_GAP;
            // The far piece into a free slot (if there is none, it falls with the gap); the near one stays.
            if (g1 < hi - 0.25f && w.nwall < WALLS) {
                int n = w.nwall++;
                w.wx0[n] = along_x ? g1 : w.wx0[wall]; w.wx1[n] = w.wx1[wall];
                w.wy0[n] = along_x ? w.wy0[wall] : g1; w.wy1[n] = w.wy1[wall];
                w.whp[n] = WALL_HP;
            }
            if (g0 > lo + 0.25f) {
                if (along_x) w.wx1[wall] = g0; else w.wy1[wall] = g0;
                w.whp[wall] = WALL_HP;
            } else {
                w.wx0[wall] = w.wy0[wall] = 1e9f; w.wx1[wall] = w.wy1[wall] = -1e9f;
            }
            w.changed = 1;
        }
        return 0;
    }
#endif
    if (what == 1) { en.hp -= DAMAGE; return 1; }
    if (what == 2) { w.bhp[box] -= DAMAGE; return w.bhp[box] <= 0.0f ? 3 : 2; }
    return 0;
}

#ifdef FOREST
// THE TAKEOVER: a tank within CAPTURE_R of a pillbox's rubble takes it; it stands again, armed in
// PB_RELOAD, its taker's. Returns 1 when tank `a` took one this step.
__device__ int takeover(Arena& w, Tank& a, Tank& b) {
    int took = 0;
    for (int k = 0; k < PILLBOXES; k++) {
        if (w.bhp[k] > 0.0f || w.bx[k] < -100.0f) continue;
        Tank* t[2] = {&a, &b};
        for (int i = 0; i < 2; i++) {
            if (t[i]->hp <= 0.0f) continue;
            float dx = t[i]->x - w.bx[k], dy = t[i]->y - w.by[k];
            if (dx * dx + dy * dy < CAPTURE_R * CAPTURE_R) {
                w.bhp[k] = PB_HEALTH; w.brl[k] = PB_RELOAD; w.bown[k] = t[i]->side;
                if (i == 0) took++;
                break;
            }
        }
    }
    return took;
}

// Pillboxes tank `a` holds, standing: the game pays SCORE_HOLD for each every ten seconds.
__device__ inline int held_by(const Arena& w, const Tank& a) {
    int n = 0;
    for (int k = 0; k < PILLBOXES; k++) n += w.bhp[k] > 0.0f && w.bown[k] == a.side;
    return n;
}
#endif

// The neutral pillboxes' guns (treadcore-sim, the pillboxes' step): each
// live one, when loaded, fires at the nearest tank within PB_RANGE with a
// clear line, hitscan, for PB_DAMAGE. Neutral: either tank. Returns how
// many struck tank `a`, the learner.
__device__ int guns(Arena& w, Tank& a, Tank& b) {
    int on_a = 0;
#pragma unroll
    for (int k = 0; k < PILLBOXES; k++) {
        if (w.bhp[k] <= 0.0f) continue;
        w.brl[k] -= DT;
        if (w.brl[k] > 0.0f) continue;
        float da = 1e9f, db = 1e9f;
        if (a.hp > 0.0f) { float dx = a.x - w.bx[k], dy = a.y - w.by[k]; da = sqrtf(dx * dx + dy * dy); }
        if (b.hp > 0.0f) { float dx = b.x - w.bx[k], dy = b.y - w.by[k]; db = sqrtf(dx * dx + dy * dy); }
        bool sa = da <= PB_RANGE && line_clear(w.bx[k], w.by[k], a.x, a.y, w) && !hidden_from(a.x, a.y, da, w) && !mine(w, k, a);
        bool sb = db <= PB_RANGE && line_clear(w.bx[k], w.by[k], b.x, b.y, w) && !hidden_from(b.x, b.y, db, w) && !mine(w, k, b);
        if (sa && (!sb || da <= db)) { a.hp -= PB_DAMAGE; w.brl[k] = PB_RELOAD; on_a++; }
        else if (sb) { b.hp -= PB_DAMAGE; w.brl[k] = PB_RELOAD; }
    }
    return on_a;
}

// THE MORTAR, THE GAME'S GUN (Paul, 17 December 2026: "we do need them to represent the same world"). In the game the
// gun is the rules' (treadcore-brain lib.rs, the gun): an enemy within DIRECT_RANGE is shot flat, one 12 to 60 tiles
// off is lobbed at, blind, with the same gun -- and a lob ties the gun up INDIRECT_RELOAD_TICKS, 12 s to the flat
// shot's 4 (rules.rs: "99% of the shots in a match were mortars"). The net reads that reload through the one input the
// flat gun's reload has (x[19] of the world's twenty, reload / RELOAD: up to 3 in the game, 57% of its steps above 1),
// and its `ready` (x[26] of the 32). The arena's tank never lobbed, so it read 0.01 where the game reads 1.3. MORTAR=1
// (the default): every tank's rules lob as the game's do -- a shell spent, the hull turned to the target, the gun
// tied up 12 s, and the shell landing where it was aimed give or take CEP_BLIND (scattered over the disc, as the
// game's rng.disc), after range / SHELL_SPEED_INDIRECT seconds (at least one), striking every tank and pillbox within
// SPLASH_RADIUS for INDIRECT_DAMAGE, less with distance, never under a quarter. The duels only: the gauntlet's
// files are as they were. MORTAR=0: no lob, as before.
#ifndef MORTAR
#define MORTAR 1
#endif
#ifndef M_RELOAD
#define M_RELOAD 12.0f         // INDIRECT_RELOAD_TICKS, in seconds
#endif
#ifndef M_MIN
#define M_MIN 12.0f            // INDIRECT_MIN_RANGE
#endif
#ifndef M_MAX
#define M_MAX 60.0f            // INDIRECT_MAX_RANGE
#endif
#ifndef M_SPEED
#define M_SPEED 10.0f          // SHELL_SPEED_INDIRECT, tiles a second
#endif
#ifndef M_CEP
#define M_CEP 4.0f             // CEP_BLIND (a tank's own eyes reach 10, short of the lob's 12: never spotted here)
#endif
#ifndef M_SPLASH
#define M_SPLASH 2.5f          // SPLASH_RADIUS
#endif
#ifndef M_DAMAGE
#define M_DAMAGE 70.0f         // INDIRECT_DAMAGE
#endif
#ifdef FOREST
// CRATES AND FALLING WALLS on the ground (the Arena's fields above). --crates N lays up to N crates a duel (3 by
// default, at most CRATES; 0: none), half of them behind a wall where the window has one and the rest along the way
// between the two tanks; --crate-pay P pays the learner P a shell it takes (0.05: a full crate of 6 is 0.3 of a hit);
// --falls 0 keeps every wall standing. Crates and falls draw their own dice, so with --crates 0 --falls 0 a duel is
// the one it was before them, number for number.
__device__ int g_crates = 3;
__device__ float g_crate_pay = 0.05f;
__device__ int g_falls = 1;
#define CRATE_SHELLS 6.0f
// The game's splash on walls (lib.rs): every wall tile whose centre is within 0.7 of the splash falls to rubble. The
// game's concrete cracks to a wall first; the window's bytes do not tell concrete from wall, so here both fall at once.
__device__ inline void fall_walls(Arena& w, float mx, float my) {
    if (!w.tm || !g_falls) return;
    float reach = M_SPLASH * 0.7f;
    int cx = (int)floorf(mx), cy = (int)floorf(my);
    for (int dy = -3; dy <= 3; dy++) for (int dx = -3; dx <= 3; dx++) {
        int tx = cx + dx, ty = cy + dy;
        if ((unsigned)tx >= (unsigned)T_SIDE || (unsigned)ty >= (unsigned)T_SIDE) continue;
        float px = tx + 0.5f - mx, py = ty + 0.5f - my;
        if (px * px + py * py > reach * reach) continue;
        unsigned int c = tile_at(w, tx, ty);
        if ((c & (T_SOLID | T_FIRE)) != (T_SOLID | T_FIRE) || w.nfall >= FALLS) continue;
        if (!(w.tsym & T_FELL)) {
            for (int i = 0; i < T_TILES / 32; i++) w.fbits[i] = 0u;
            w.tsym |= T_FELL;
        }
        unsigned int k = (unsigned int)(ty * T_SIDE + tx);
        w.fbits[k >> 5] |= 1u << (k & 31u);
        w.nfall++;
        w.changed = 1;                       // the route looks again
    }
}
// Nothing fallen, nothing lying: every arena begins so.
__device__ inline void ground_clear(Arena& w) {
    w.nfall = 0;
    for (int k = 0; k < CRATES; k++) { w.cx[k] = w.cy[k] = -1000.0f; w.cs[k] = 0.0f; }
}
__device__ inline bool wall_tile(const Arena& w, int tx, int ty) {
    unsigned int c = tile_at(w, tx, ty);
    return (unsigned)tx < (unsigned)T_SIDE && (unsigned)ty < (unsigned)T_SIDE && (c & (T_SOLID | T_FIRE)) == (T_SOLID | T_FIRE);
}
// The crates of a duel on the ground, by dice of their own (SEED, the duel's): the even ones behind a wall -- an open
// tile beside a wall, on the wall's far side from the learner -- where one is found, the odd ones (and the even ones
// that found none) near the line between the two tanks, a few tiles off it, where both pass.
__device__ void lay_crates(Arena& w, const Tank& A, const Tank& B, uint32_t seed) {
    int n = min(g_crates, CRATES);
    Rng cr{seed};
    for (int k = 0; k < n; k++) {
        bool put = false;
        if ((k & 1) == 0) {
            for (int tries = 0; tries < 24 && !put; tries++) {
                int tx = 2 + (int)(cr.u() * (T_SIDE - 4)), ty = 2 + (int)(cr.u() * (T_SIDE - 4));
                unsigned int c = tile_at(w, tx, ty);
                if (c & T_SOLID) continue;
                // A wall beside it, between it and the learner: the step toward the learner lands on a wall.
                float dx = A.x - (tx + 0.5f), dy = A.y - (ty + 0.5f);
                int sx = fabsf(dx) > fabsf(dy) ? (dx > 0 ? 1 : -1) : 0, sy = sx == 0 ? (dy > 0 ? 1 : -1) : 0;
                if (!wall_tile(w, tx + sx, ty + sy)) continue;
                w.cx[k] = tx + 0.5f; w.cy[k] = ty + 0.5f; put = true;
            }
        }
        for (int tries = 0; tries < 16 && !put; tries++) {
            float f = cr.in(0.2f, 0.8f), off = cr.in(-4.0f, 4.0f);
            float lx = B.x - A.x, ly = B.y - A.y, l = fmaxf(sqrtf(lx * lx + ly * ly), 1e-3f);
            float x = A.x + lx * f - ly / l * off, y = A.y + ly * f + lx / l * off;
            if (x < 1.0f || y < 1.0f || x > ARENA - 1.0f || y > ARENA - 1.0f || (tile_of(w, x, y) & T_SOLID)) continue;
            w.cx[k] = floorf(x) + 0.5f; w.cy[k] = floorf(y) + 0.5f; put = true;
        }
        if (put) w.cs[k] = CRATE_SHELLS;
    }
}
// Game 13's pickup: each crate gives what fits to the nearest living tank within CRATE_R, shells up to the gun's
// load. Returns the shells the learner (A) took this step.
__device__ inline float take_crates(Arena& w, Tank& A, Tank& B) {
    float got = 0.0f;
    for (int k = 0; k < CRATES; k++) {
        if (w.cs[k] <= 0.0f) continue;
        float da = A.hp > 0.0f ? (A.x - w.cx[k]) * (A.x - w.cx[k]) + (A.y - w.cy[k]) * (A.y - w.cy[k]) : 1e9f;
        float db = B.hp > 0.0f ? (B.x - w.cx[k]) * (B.x - w.cx[k]) + (B.y - w.cy[k]) * (B.y - w.cy[k]) : 1e9f;
        if (fminf(da, db) > CRATE_R * CRATE_R) continue;
        Tank& t = da <= db ? A : B;
        float g = fminf(w.cs[k], SHELLS - t.shells);
        if (g <= 0.0f) continue;
        t.shells += g; w.cs[k] -= g;
        if (&t == &A) got += g;
    }
    return got;
}
#endif

// The rules' lob, when the gun is ready and a shell is left: at the enemy in the lob's reach, else (the game's
// shell_boxes) at the nearest live pillbox not its own in that reach.
__device__ inline void lob(Tank& t, const Tank& en, const Arena& w, Rng& r) {
#if MORTAR
    if (t.hp <= 0.0f || t.reload > 0.0f || t.shells < 1.0f || t.mt > 0.0f) return;
    float tx = en.x, ty = en.y, dx = en.x - t.x, dy = en.y - t.y, d = sqrtf(dx * dx + dy * dy);
    if (en.hp <= 0.0f || d < M_MIN || d > M_MAX) {
        d = 1e9f;
        for (int k = 0; k < PILLBOXES; k++) {
            if (w.bhp[k] <= 0.0f || mine(w, k, t)) continue;
            float px = w.bx[k] - t.x, py = w.by[k] - t.y, pd = sqrtf(px * px + py * py);
            if (pd >= M_MIN && pd <= M_MAX && pd < d) { d = pd; tx = w.bx[k]; ty = w.by[k]; dx = px; dy = py; }
        }
        if (d > M_MAX) return;
    }
    float a = r.u() * 6.2831853f, q = M_CEP * sqrtf(r.u());
    t.mx = tx + q * __cosf(a); t.my = ty + q * __sinf(a);
    t.mt = fmaxf(d / M_SPEED, 1.0f);
    t.shells -= 1.0f; t.reload = M_RELOAD;
    t.a = atan2f(dy, dx);
#endif
}
// Tank t's lob in the air: a tenth of a second on, and where it lands the splash. Returns the armour it took from EN.
__device__ inline float land(Tank& t, Tank& en, Arena& w) {
#if MORTAR
    if (t.mt <= 0.0f) return 0.0f;
    t.mt -= DT;
    if (t.mt > 1e-4f) return 0.0f;
    t.mt = 0.0f;
    float took = 0.0f;
    Tank* hit[2] = {&t, &en};
    for (int i = 0; i < 2; i++) {
        if (hit[i]->hp <= 0.0f) continue;
        float dx = hit[i]->x - t.mx, dy = hit[i]->y - t.my, d = sqrtf(dx * dx + dy * dy);
        if (d > M_SPLASH) continue;
        float dmg = M_DAMAGE * fmaxf(1.0f - d / M_SPLASH, 0.25f);
        hit[i]->hp -= dmg;
        if (i == 1) took += dmg;
    }
    for (int k = 0; k < PILLBOXES; k++) {
        if (w.bhp[k] <= 0.0f) continue;
        float dx = w.bx[k] - t.mx, dy = w.by[k] - t.my;
        if (dx * dx + dy * dy <= M_SPLASH * M_SPLASH) w.bhp[k] -= M_DAMAGE * fmaxf(1.0f - sqrtf(dx * dx + dy * dy) / M_SPLASH, 0.25f);
    }
#ifdef FOREST
    fall_walls(w, t.mx, t.my);
#endif
    return took;
#else
    return 0.0f;
#endif
}

#ifdef FOREST
// THE FIGHT THAT GOES NOWHERE (Paul, 17 December 2026: "I don't want to slow down the computation, but we do need them
// to represent the same world"). On the game's ground a duel can stall: the two tanks at the rules' stand-off, a tree
// between their guns, neither moving, nothing in the air, out of every pillbox's reach -- and so for the rest of the two
// minutes, a draw all along. In the game such a fight does not last (the Duelist's tank goes about the rules' business);
// in the arena it was 58% of the champion's duels and most of the steps played. A duel where nothing has changed for
// g_stall steps (--stall S seconds, 10 by default; 0: never) -- both tanks still, no shell or lob in the air, no armour
// lost -- ends there, the draw it was going to be. A net that breaks the stall in time is what this pays for.
__device__ int g_stall = 0;
__device__ inline bool stall_steps(const Arena& w, const Tank& A, const Tank& B, float& hsum, int& still) {
    if (g_stall <= 0 || !w.tm) return false;
    float h = A.hp + B.hp;
    bool same = fabsf(A.v) < 0.05f && fabsf(B.v) < 0.05f && A.slife <= 0.0f && B.slife <= 0.0f && A.mt <= 0.0f && B.mt <= 0.0f && h == hsum;
    hsum = h;
    still = same ? still + 1 : 0;
    return still >= g_stall;
}
#endif
#endif

__device__ void place(Tank& t, Rng& r, float x0, float x1, const Arena& w) {
    for (int tries = 0; tries < 16; tries++) {
        t.x = r.in(x0, x1); t.y = r.in(4.0f, ARENA - 4.0f);
        bool ok = true;
        for (int p = 0; p < PILLARS; p++) {
            float dx = t.x - w.px[p], dy = t.y - w.py[p];
            if (dx * dx + dy * dy < (w.pr[p] + 2.0f) * (w.pr[p] + 2.0f)) ok = false;
        }
#ifdef FOREST
        for (int b = 0; b < w.nwall; b++)
            if (t.x > w.wx0[b] - 2.0f && t.x < w.wx1[b] + 2.0f && t.y > w.wy0[b] - 2.0f && t.y < w.wy1[b] + 2.0f) ok = false;
#endif
        if (ok) break;
    }
    t.a = r.in(-3.14159f, 3.14159f);
    t.v = 0; t.hp = HP; t.reload = 0; t.slife = 0; t.sx = t.sy = -100.0f; t.sdx = t.sdy = 0;
#ifdef WORLD
    t.shells = SHELLS;
    t.mt = 0.0f; t.mx = t.my = -1000.0f;
#endif
#ifdef NAV
    for (int m = 0; m < MEM; m++) t.mem[m] = 0.0f;
    for (int k = 0; k < 8; k++) t.navc[k] = 0.0f;
    t.spin_t = t.spin_hold = t.went = 0.0f;
#if NEAR_IN
    for (int k = 0; k < NEAR_IN; k++) t.nearc[k] = 0.0f;
#endif
    t.tick = 0;
#endif
#if CENSUS
    t.cstep = 0;
#endif
#if ATTEND
    t.an = 0; t.ahead = 0; t.astep = 0;
#endif
}

#ifdef FOREST
// ---- THE GAME'S GROUND UNDER EVERY DUEL, AND THE GAME'S MOMENT (Paul, 17 December 2026) ------------------------------
// The windows (host: load_windows), each tile a byte (TILES above), in global memory once; a duel lays one of them
// under it, turned and mirrored one of eight ways (Arena.tsym): the scrolling. No windows: the old arena.
__device__ const tile_t* g_win = nullptr;
__device__ int g_nwin = 0;
// THE GAME'S MOMENT: a duel begins as a fight in the game finds the tanks, not fresh from the depot. The quantiles below
// (seventeen, 0 to 1 by sixteenths) are the champion's own senses in twelve census games of every map (17 December
// 2026, ONENET_SENSE_LOG, the world gap's game half): its shells, its armour, the enemy's armour, its gun's reload in
// RELOAD's (the mortar's 12 s is 3), and of a hostile pillbox, when one is there (68% of the game's steps), its health
// and, when nearer than RANGE (46% of those), its distance.
__constant__ float Q_SHELLS[17] = {0.000f, 0.042f, 0.333f, 0.500f, 0.625f, 0.708f, 0.750f, 0.792f, 0.833f, 0.833f, 0.875f, 0.917f, 0.917f, 0.958f, 0.958f, 1.000f, 1.000f};
__constant__ float Q_HP[17] = {0.008f, 0.339f, 0.540f, 0.650f, 0.825f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f};
__constant__ float Q_ENHP[17] = {0.001f, 0.300f, 0.475f, 0.550f, 0.650f, 0.825f, 0.999f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f};
__constant__ float Q_RELOAD[17] = {0.000f, 0.000f, 0.000f, 0.162f, 0.375f, 0.600f, 0.812f, 1.025f, 1.263f, 1.487f, 1.712f, 1.938f, 2.150f, 2.362f, 2.575f, 2.787f, 2.987f};
__constant__ float Q_PBHP[17] = {0.002f, 0.208f, 0.303f, 0.500f, 0.500f, 0.500f, 0.500f, 0.500f, 0.500f, 0.500f, 0.708f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f, 1.000f};
__constant__ float Q_PBNEAR[17] = {0.663f, 9.564f, 12.269f, 15.035f, 18.374f, 20.444f, 22.716f, 24.999f, 27.092f, 29.013f, 30.955f, 32.812f, 34.465f, 35.746f, 37.182f, 38.590f, 39.998f};
#define PB_FAR_SHARE 0.544f            // of the game's steps with a hostile pillbox, those with it RANGE or more away
#define PB_COUNT_MAX 4                 // a duel's pillboxes: 0 to 4, as many as the arena keeps
#define PB_OWN_NEUTRAL 0.5f            // whose each is: neutral, the learner's, the enemy's (an estimate: the census's
#define PB_OWN_MINE 0.3f               // senses do not say whose a pillbox is; the 68% above is met by these)
#define START_NEAR 10.0f               // the enemy starts 10 to 40 tiles off (the Duelist steps in under RANGE)
#define START_FAR 40.0f
// FAR STARTS (Paul, 18 December 2026, the world gap: in the game no enemy is in sight on 97.5% of the steps, in these
// duels on 53%; the champion's gate opened on 25% of the game's travelling steps and the game paid it for none, so the
// CPUs' evolution shut it, and the cards, which never saw the travel, dropped that net). --far P: a share P of the
// duels on the ground puts the enemy at the farthest of FAR_TRIES free places on the window, a journey first. 0 draws
// no dice, so every duel is the one it was.
#define FAR_TRIES 32
__device__ float g_far = 0.0f;
__device__ inline float quant(const float* q, float u) {
    float f = fminf(fmaxf(u, 0.0f), 0.99999f) * 16.0f;
    int i = (int)f;
    return q[i] + (q[i + 1] - q[i]) * (f - (float)i);
}
// A place for a tank on the ground: a tile it can cross, nothing solid within a tile of it.
__device__ inline bool ground_free(const Arena& w, float x, float y) {
    if (x < 2.0f || y < 2.0f || x > ARENA - 2.0f || y > ARENA - 2.0f) return false;
    unsigned int c = tile_of(w, x, y);
    return !(c & T_SOLID) && T_DIST(c) >= 1u;
}
// A tank as the game's moment has it: armour, shells and its gun's reload from the game's own spread.
__device__ inline void moment(Tank& t, Rng& r, const float* qhp) {
    t.hp = fmaxf(HP * quant(qhp, r.u()), 1.0f);
    t.shells = floorf(SHELLS * quant(Q_SHELLS, r.u()) + 0.5f);
    t.reload = RELOAD * quant(Q_RELOAD, r.u());
}
// The duel on window WIN (turned SYM): no pillars, groves or bars (the ground has its own), the learner anywhere it
// can stand, the enemy 10 to 40 tiles off, both at the game's moment, and 0 to 4 pillboxes of the game's health,
// whose each is drawn, the nearest hostile one at the game's distance (or past RANGE, off the window, as often as the
// game has it), the others farther.
__device__ void lay_ground(Arena& w, Tank& A, Tank& B, Rng& r, const tile_t* win, unsigned int sym) {
    for (int p = 0; p < PILLARS; p++) { w.px[p] = -1000.0f; w.py[p] = -1000.0f; w.pr[p] = 0.0f; }
    for (int g = 0; g < GROVES; g++) { w.gx[g] = -1000.0f; w.gy[g] = -1000.0f; w.gr[g] = 0.0f; }
    for (int b = 0; b < WALLS; b++) { w.wx0[b] = w.wy0[b] = 1e9f; w.wx1[b] = w.wy1[b] = -1e9f; w.whp[b] = -1.0f; }
    w.nwall = 0; w.changed = 0;
    w.tm = win; w.tsym = sym;
    ground_clear(w);
    A.side = 0; B.side = 1;
    place(A, r, 3.0f, 14.0f, w);
    place(B, r, 50.0f, 61.0f, w);
    bool at = false;
    for (int tries = 0; tries < 64 && !at; tries++) {
        float x = r.in(2.0f, ARENA - 2.0f), y = r.in(2.0f, ARENA - 2.0f);
        if (ground_free(w, x, y)) { A.x = x; A.y = y; at = true; }
    }
    for (int c = 0; c < T_SIDE * T_SIDE && !at; c++) {           // the dice found none: the first free tile
        float x = (c % T_SIDE) + 0.5f, y = (c / T_SIDE) + 0.5f;
        if (ground_free(w, x, y)) { A.x = x; A.y = y; at = true; }
    }
    bool far = g_far > 0.0f && r.u() < g_far;
    if (far) {
        float best = -1.0f;
        for (int tries = 0; tries < FAR_TRIES; tries++) {
            float x = r.in(2.0f, ARENA - 2.0f), y = r.in(2.0f, ARENA - 2.0f);
            float d2 = (x - A.x) * (x - A.x) + (y - A.y) * (y - A.y);
            if (d2 > best && ground_free(w, x, y)) { best = d2; B.x = x; B.y = y; }
        }
    }
    for (int tries = 0; tries < 64 && !far; tries++) {
        float b = r.in(-3.14159265f, 3.14159265f), d = r.in(START_NEAR, START_FAR);
        float x = A.x + d * __cosf(b), y = A.y + d * __sinf(b);
        if (ground_free(w, x, y)) { B.x = x; B.y = y; break; }
        if (tries >= 32) {                                      // nowhere at that range: anywhere it can stand
            x = r.in(2.0f, ARENA - 2.0f); y = r.in(2.0f, ARENA - 2.0f);
            if (ground_free(w, x, y)) { B.x = x; B.y = y; break; }
        }
    }
    for (int c = T_SIDE * T_SIDE - 1; c >= 0 && !ground_free(w, B.x, B.y); c--) { B.x = (c % T_SIDE) + 0.5f; B.y = (c / T_SIDE) + 0.5f; }
    moment(A, r, Q_HP);
    moment(B, r, Q_ENHP);
    int n = min((int)(r.u() * (PB_COUNT_MAX + 1)), PB_COUNT_MAX);
    float u1 = -1.0f;                                           // the nearest hostile's quantile, once drawn
    for (int k = 0; k < PILLBOXES; k++) {
        w.bx[k] = w.by[k] = -1000.0f; w.bhp[k] = 0.0f; w.brl[k] = 0.0f; w.bown[k] = -1;
        if (k >= n) continue;
        float o = r.u();
        int own = o < PB_OWN_NEUTRAL ? -1 : (o < PB_OWN_NEUTRAL + PB_OWN_MINE ? 0 : 1);
        float u = r.u();
        if (own != 0) { u = u1 < 0.0f ? u : u1 + (1.0f - u1) * u; if (u1 < 0.0f) u1 = u; }
        float d = u < 1.0f - PB_FAR_SHARE ? quant(Q_PBNEAR, u / (1.0f - PB_FAR_SHARE)) : RANGE + 20.0f * r.u();
        d = fmaxf(d, 2.0f);
        bool put = false;
        for (int tries = 0; tries < 8 && !put; tries++) {
            float b = r.in(-3.14159265f, 3.14159265f), x = A.x + d * __cosf(b), y = A.y + d * __sinf(b);
            bool in = x >= 0.0f && y >= 0.0f && x < ARENA && y < ARENA;
            // On the window, as the game builds one: a tile a tank can cross, not in the trees; off it, the map beyond.
            if (in) { unsigned int c = tile_of(w, x, y); if ((c & T_SOLID) || T_KIND(c) == 2u) continue; }
            w.bx[k] = x; w.by[k] = y; put = true;
        }
        if (!put) { w.bx[k] = w.by[k] = -1000.0f; continue; }
        w.bhp[k] = fmaxf(PB_HEALTH * quant(Q_PBHP, r.u()), 1.0f);
        w.bown[k] = own;
    }
    lay_crates(w, A, B, hash32(r.s ^ 0x0c7a7e50u));   // dice of their own: r is not drawn from
}
#endif

// A duel's arena and both tanks' places, drawn from r: training's and the
// trace's, one function so the two can never draw different worlds. With the
// game's ground loaded (g_nwin), window WIN turned SYM (lay_ground); else the
// arena of circles and boxes.
__device__ inline void lay_out(Arena& w, Tank& A, Tank& B, Rng& r, int win = -1, unsigned int sym = 0u) {
#ifdef FOREST
    w.tm = nullptr; w.tsym = 0u; ground_clear(w);
    if (win >= 0 && g_nwin > 0) { lay_ground(w, A, B, r, g_win + (size_t)(win % g_nwin) * (T_SIDE * T_SIDE), sym & 7u); return; }
#endif
#pragma unroll
    for (int p = 0; p < PILLARS; p++) { w.px[p] = r.in(14.0f, 50.0f); w.py[p] = r.in(6.0f, 58.0f); w.pr[p] = r.in(1.5f, 3.5f); }
#ifdef FOREST
    // The groves anywhere between the starting bands' inner edges, 2 to 4.5 tiles across the radius:
    // cover to fight from and to hide in, near enough to both starts to be used.
#pragma unroll
    for (int g = 0; g < GROVES; g++) { w.gx[g] = r.in(10.0f, 54.0f); w.gy[g] = r.in(6.0f, 58.0f); w.gr[g] = r.in(2.0f, 4.5f); }
    // Bars of wall, a tile thick and 6 to 14 long, upright or across, between the starts: something to
    // drive round, as a maze's corridors are.
    w.nwall = TRAIN_WALLS;
    for (int b = 0; b < WALLS; b++) {
        if (b >= TRAIN_WALLS) { w.wx0[b] = w.wy0[b] = 1e9f; w.wx1[b] = w.wy1[b] = -1e9f; continue; }
        float cx = r.in(18.0f, 46.0f), cy = r.in(8.0f, 56.0f), len = r.in(6.0f, 14.0f);
        bool up = r.u() < 0.5f;
        w.wx0[b] = cx - (up ? 0.5f : 0.5f * len); w.wx1[b] = cx + (up ? 0.5f : 0.5f * len);
        w.wy0[b] = cy - (up ? 0.5f * len : 0.5f); w.wy1[b] = cy + (up ? 0.5f * len : 0.5f);
    }
    for (int b = 0; b < WALLS; b++) w.whp[b] = b < TRAIN_WALLS ? WALL_HP : -1.0f;
    w.changed = 0;
    for (int k = 0; k < PILLBOXES; k++) w.bown[k] = -1;
    A.side = 0; B.side = 1;
#endif
#ifdef WORLD
    // The pillboxes in the middle band, x 24 to 40: their 8 tiles reach 16
    // and 48, short of where the tanks start (x 3 to 14 and 50 to 61), so a
    // duel begins out of range and the ring is something to cross or take.
    // Clear of the pillars, and PILLBOX_SPACING (3) apart.
    for (int k = 0; k < PILLBOXES; k++) {
        for (int tries = 0; tries < 16; tries++) {
            w.bx[k] = r.in(24.0f, 40.0f); w.by[k] = r.in(6.0f, 58.0f);
            bool ok = true;
            for (int p = 0; p < PILLARS; p++) {
                float dx = w.bx[k] - w.px[p], dy = w.by[k] - w.py[p];
                if (dx * dx + dy * dy < (w.pr[p] + 1.5f) * (w.pr[p] + 1.5f)) ok = false;
            }
            for (int j = 0; j < k; j++) {
                float dx = w.bx[k] - w.bx[j], dy = w.by[k] - w.by[j];
                if (dx * dx + dy * dy < 9.0f) ok = false;
            }
#ifdef FOREST
            // A pillbox stands in the open: on a passable tile, never in the trees or a wall.
            for (int g = 0; g < GROVES; g++) {
                float dx = w.bx[k] - w.gx[g], dy = w.by[k] - w.gy[g];
                if (dx * dx + dy * dy < (w.gr[g] + 1.0f) * (w.gr[g] + 1.0f)) ok = false;
            }
            for (int b = 0; b < w.nwall; b++)
                if (w.bx[k] > w.wx0[b] - 1.5f && w.bx[k] < w.wx1[b] + 1.5f && w.by[k] > w.wy0[b] - 1.5f && w.by[k] < w.wy1[b] + 1.5f) ok = false;
#endif
            if (ok) break;
        }
        w.bhp[k] = PB_HEALTH; w.brl[k] = 0.0f;
    }
#endif
    place(A, r, 3.0f, 14.0f, w);
    place(B, r, 50.0f, 61.0f, w);
}

// ---- the gauntlet: one decision at a time, as treadcore's ---------------------------------------
//
// Paul, 6 November: "More Cuda gauntlets that match the style of the CPU gauntlet." Treadcore's gauntlet
// (scenarios/gauntlet/*.toml, LAB-REPORT-BRAIN.md section 102) puts a brain in front of one decision with
// little else on the map -- an enemy in reach, an enemy behind, a pillbox from outside its ring -- and
// counts the share of runs it passes, each file with a floor that is today's success. --gauntlet DIR
// reads files in the same words (a [[tank]], [[pillbox]], [[brain]] and [expect] each, and [[grove]] for
// the trees) and plays them here: a block a file, a thread a run, every run's dice the run's index, so
// two nets meet the same runs and their difference is paired. A seat without a [[brain]] stands idle, as
// in treadcore; a [[brain]] may be the net or one of the sparring partners' styles.
#define G_PB 4
// The camp's (FOREST builds; the others parse none): stages a file may chain, and a stage done at once pays
// (1 + CAMP_QUICK) times its reward.
#define STAGES 4
#define CAMP_QUICK 1.0f
// THE GAME'S ECONOMY IN A FILE (Paul, 3 December 2026: "pellets to collect, perhaps resources to mine and extract
// quick for rapid expansion"; "a pacman situation where it start with a base nearby, and the tank starts with zero
// ammo"; "seems like crucible needs to be expanded to match the rules of the game more accurately"). treadcore's
// numbers (rules.rs): a depot serves within DEPOT_RADIUS 2, every RESUPPLY_EVERY half second, a shell a second in
// all ("a depot makes one thing a second") and REPAIR_PER_TICK 4 armour; a deposit is mined ORE_TICKS 6 s for
// ORE_HARVEST 4, carried up to PILLBOY_ORE_MAX 8, unloaded within SMELTER_RANGE 3 of a working smelter -- here
// the side's depot is its smelter. The pellets are the maze's own: the arcade's dots, paid once each. A file
// that names none of it plays as before, to the bit.
#define G_DEP 2
#define G_ORE 4
#define G_PEL 32
#define DEPOT_R 2.0f
#define RESUPPLY_S 0.5f
#define REPAIR_HP 4.0f
#define SMELT_R 3.0f
#define ORE_R 1.5f
#define ORE_S 6.0f
#define ORE_HARVEST 4.0f
#define ORE_MAX 8.0f
#define PEL_R 1.0f
// AMMO (Paul, 3 December 2026: "can the tanks have some way to get resources and ammo . such that they could possibly
// take out the inner pillbox, and base ... modify the rewards to also include ammo one at a time ... refilling faster,
// using harvesting"): crates of shells in the maze, picked up within AMMO_R, each shell gained (from a crate or a
// depot) paying `ammo_pay`; and with `smelt`, ore delivered becomes the depot's stock of shells, one ore one shell, as
// treadcore's smelter makes one a second into the side's depot: a depot with stock rearms a second shell a second.
#define G_AMMO 8
#define G_SITE 8                        // ENDLESS: the places a new pillbox may rise
#define G_DROP 3                        // DROPS: the crates a fallen tank left, lying at once
#define MEND_LOW 0.4f                   // ENDLESS (READY=0): under this share of its armour, a learner with a depot mends first,
#define MEND_FULL 0.9f                  // until this share
// READY (Paul, 3 December 2026, the empty gun's fourth stage): every generation on P3 delivered its ore, went for the
// house with 40 armour, and fell to the castle's first shell (DAMAGE 45) before it fired; risen on its last chance
// with the file's load, none, it drove back to the gate with an empty gun and fell again. treadcore's Commander goes
// home first (needs_home: shells at or under LOW_SHELLS 4, or armour low, until the gun is full and the armour 95%).
// Here: in a stage that fights a pillbox (take, destroy) or an endless file's next one, with a depot of its own, the
// learner whose armour the living guard's one shell would end (at or under DAMAGE), or whose shells are READY_SHELLS
// or fewer, goes home to its depot by the route, and goes on with MEND_FULL of its armour and a full gun (SHELLS).
// It goes out of a fight, never from one: in its first form it turned for home at the castle's first shell, before it
// fired back, and on P4 the siege the house was taken in no run of 96 (15 without it); the house falls to the castle
// worn down, a life at a time, and the castle does not mend. In its second it went home from the rubble it had made,
// with 4 shells, before driving onto it, and fell on the way (three runs of P4's 15): a pillbox felled is not a fight.
// The route alone goes home: the run's progress is still measured toward the pillbox. A file with no depot plays as
// before. READY=0: as before.
#ifndef READY
#define READY 1
#endif
#define READY_SHELLS 4.0f               // treadcore's LOW_SHELLS
#define AMMO_R 1.2f
#define G_GROVES 4
#define G_IDLE -2
#define G_NET -1
#define G_CENTRE -1
struct Scen {
    float seconds;
    float off[2][2];
    int rel[2], around[2], head_any[2], head_to[2];
    float head[2], armor[2], reload[2];
    int brain[2];
    int npb, pb_near[G_PB], pb_toward[G_PB], pb_own[G_PB];
    float pb_off[G_PB][2], pb_away[G_PB];
    int ngr, gr_near[G_GROVES], gr_toward[G_GROVES];
    float gr_off[G_GROVES][2], gr_away[G_GROVES], gr_r[G_GROVES];
    // A maze's walls: boxes about a place, [x0, x1] by [y0, y1] tiles from it (treadcore's [[terrain]]).
    int nwall, w_near[12], w_break[12];
    float w_box[12][4];
    // The takeover: pillboxes that must end the learner's (a bit each), and one held this long.
    int captured, hold_pb;
    float hold_s;
    int early;                        // the run may end once the ask is met (no ask that needs the whole time)
    // The expectations, -1 where a file does not ask one.
    int hits_min, hits_on_max, alive, pb_dead, pb_dmg_max, standing_max, outscores, win;
    float armor_share;
    int reaction;                     // 0 fire, 1 move
    // treadcore's `ends_near`: the learner ends within en_r tiles of a still point (the centre or a
    // pillbox, and an offset): the route without the capture. en_r < 0 where a file does not ask it.
    int en_near;
    float en_off[2], en_r;
    // THE CAMP (Paul, 6 November: "a good set of rewards and cookies for after correctly solving the maze ... the
    // first items done right should score good reward ... step through milestones like a maze that unravels in
    // complexity. Like driving onto a spot, then spawning castles at a predictable location after stepping on the
    // beacon, or taking over base, or castle. We need events that a human would feel accomplished over"). Up to
    // STAGES stages, in order: 0 reach a point (st_near + st_off, within st_r), 1 take pillbox st_pb, 2 destroy it.
    // Each pays st_reward, doubled when done at once and falling to itself at st_quick seconds after the stage
    // began (a slow finish still earns the reward). A pillbox in pb_dormant is not in the arena until the stage
    // whose st_spawn names it begins: the castle that rises when the beacon is reached. FOREST builds only.
    int nst, st_kind[STAGES], st_pb[STAGES], st_near[STAGES], st_spawn[STAGES], pb_dormant;
    float st_off[STAGES][2], st_r[STAGES], st_reward[STAGES], st_quick[STAGES];
    // THE LAST CHANCE (Paul, 6 November: "this will turn the test into a reinforcement camp. Gladiator style,
    // where you are given final chances to win and adapt"). A camp file's `last_chance = p`: a learner killed
    // before its last stage rises once, whole, where the stage it fell in began, its memory kept, and every
    // stage it does from then pays p of what it would have. 0, a file that does not say it, has none.
    // THE JUDGE STAYS STRICT: a pass is every stage done on the first life, so the gauntlet asks the same
    // question with or without it and its floors and the GPU's bar keep their meaning; the last chance is the
    // camp's training -- a run that falls early still learns the stages after, at a price, where before it
    // ended and taught nothing past the stage it died in.
    float last_pay;
    // The economy (above): each seat's shells at the start (SHELLS, unless the file says); the depots, the
    // deposits and the pellets, each an offset from the centre; what a pellet and a delivered ore pay; every
    // `expand` ore delivered raises the next dormant pillbox of the learner's (0: none); `hold_pays`, the
    // learner's standing pillboxes pay the game's hold. Stage kinds 3 "deliver" (st_n ore delivered) and
    // 4 "arm" (st_n shells in the gun).
    float shells[2];
    int ndep, dep_own[G_DEP], nore, npel, expand, hold_pays;
    // A CAPTURE VESTS (Paul, 3 December: "a single base exchanged and not defended would result in an unreasonable
    // high score, so we need a way to reward maintaining a base, equal or greater than swapping bases"): with
    // `vest = S`, a pillbox taken pays the game's capture only once it has stood the learner's S seconds, and once
    // a run whatever it changes hands. The game's numbers make S = 125 the even point (a capture's 25 is the hold's
    // 2 a ten seconds for 125 s): from there, holding pays at least what trading it would. 0: as before.
    float vest;
    float dep_off[G_DEP][2], ore_off[G_ORE][2], ore_stock[G_ORE], pel_off[G_PEL][2], pel_pay, ore_pay, st_n[STAGES];
    // Ammo (above): the crates (offsets from the centre, shells each), the pay a shell gained, the smelter.
    int nammo, smelt;
    float ammo_off[G_AMMO][2], ammo_n[G_AMMO], ammo_pay;
    // ENDLESS (Paul, 3 December: "when the pillbox is taken down, a second appears somewhere else. infinatly. and at
    // the point, the tank should continue to try to take the pillboxes and colelct crates"). With `endless`, once the
    // camp's stages are done (or from the start, a file without stages), the pillbox to take is the target: taken by
    // the learner, it stays the learner's and pays `take_pay`, and a new one rises, the other side's, whole, at the
    // next of the file's `[[site]] offset` places in turn, with its guard (seat 1) beside it, risen whole if it fell.
    // The run goes on to its time. A free slot is used first, else the learner's pillbox taken longest ago.
    // DROPS (the same: "when a tank is killed. its resources are dropped on the map like crates"): with `drops`, a
    // tank that falls leaves a crate where it fell with its shells and, the learner's, the ore it carried; the
    // learner drives over it to take them, up to the gun's load and ORE_MAX, each shell paid as a crate's.
    int endless, nsite, drops;
    float site_off[G_SITE][2], take_pay;
};

// A scenario played: what the judge reads at its end.
struct ScenRun {
    int hits, hits_on, pb_on, took;
    float when, held, a0, d0, g0;
    // The camp's: the stage reached, when it began, what the stages done have paid, each stage's point, and where
    // each dormant pillbox will rise.
    int stage;
    float st_at, camp, gx[STAGES], gy[STAGES], sx[G_PB], sy[G_PB];
    // The last chance: taken or not, and where the stage now played began (the learner's place and heading).
    int last;
    float lx, ly, la;
    // The economy's: the pellets eaten (a bit each), each deposit's stock, the ore carried and delivered, the
    // time on a deposit, the depots' half-second clock and its count, the pillboxes the deliveries raised (a bit
    // each), and the time the learner's own pillboxes have stood.
    unsigned int pel, raised, vested, crates;
    float dstock;                     // the learner's depot's shells from smelted ore
    // ENDLESS: the pillbox to take now, the next site, the takes since the stages, when each slot was taken.
    int target, site, ends, falls, mending;
    float took_at[PILLBOXES];
    // DROPS: the crates lying (x, y, shells, ore; empty when both are 0), and whether each seat's fall has dropped.
    float drop[G_DROP][4];
    int dropped[2];
    int ticks;
    float own_t[PILLBOXES];
    float ostock[G_ORE], carry, delivered, at_ore, resup, held_own;
};

#ifdef WORLD
// The nearest of the learner's depots to (x, y), as a place; the centre when the file has none.
__device__ inline void econ_depot(const Scen& sc, float x, float y, float& gx, float& gy) {
    const float c = 0.5f * ARENA;
    float best = 1e30f;
    gx = gy = c;
    for (int k = 0; k < sc.ndep; k++) {
        if (sc.dep_own[k] != 0) continue;
        float dx = c + sc.dep_off[k][0], dy = c + sc.dep_off[k][1], dd = (x - dx) * (x - dx) + (y - dy) * (y - dy);
        if (dd < best) { best = dd; gx = dx; gy = dy; }
    }
}
// Where an "arm" or "deliver" stage sends the learner: to its depot to arm, or to unload; else to the nearest
// deposit with ore left.
__device__ inline void econ_goal(const Scen& sc, const Tank* T, const ScenRun& run, int s, float& gx, float& gy) {
    const Tank& A = T[0];
    const float c = 0.5f * ARENA;
    bool home = sc.st_kind[s] == 4 || run.carry >= ORE_MAX || run.delivered + run.carry >= sc.st_n[s];
    float best = 1e30f;
    if (!home) {
        for (int k = 0; k < sc.nore; k++) {
            if (run.ostock[k] <= 0.0f) continue;
            float ox = c + sc.ore_off[k][0], oy = c + sc.ore_off[k][1], dd = (A.x - ox) * (A.x - ox) + (A.y - oy) * (A.y - oy);
            if (dd < best) { best = dd; gx = ox; gy = oy; }
        }
        home = best > 1e29f && run.carry > 0.0f;
        if (best > 1e29f && !home) { econ_depot(sc, A.x, A.y, gx, gy); return; }
    }
    if (home) econ_depot(sc, A.x, A.y, gx, gy);
}

// The goal a task is measured toward: its first pillbox when the file is about pillboxes, else the enemy.
// `route`: the goal the route leads to, which READY may send home first; the goal progress is measured to, which
// it does not.
__device__ inline void scen_goal(const Scen& sc, const Arena& w, const Tank* T, float& gx, float& gy, const ScenRun* run = nullptr,
                                 bool route = false) {
    if (sc.endless && run && (sc.nst == 0 || run->stage >= sc.nst) && run->target >= 0) {
#ifdef WORLD
        // MEND FIRST: an endless learner low on armour goes to its depot (4 armour every half second there)
        // before the next pillbox, as treadcore's Commander goes home to resupply.
#if READY
        if (route && run->mending && sc.ndep) { econ_depot(sc, T[0].x, T[0].y, gx, gy); return; }
#else
        if (run->mending && sc.ndep) { econ_depot(sc, T[0].x, T[0].y, gx, gy); return; }
#endif
#endif
        gx = w.bx[run->target]; gy = w.by[run->target];
        return;
    }
    if (sc.nst > 0 && run) {
        int s = min(run->stage, sc.nst - 1);
        if (sc.st_kind[s] == 0) { gx = run->gx[s]; gy = run->gy[s]; }
        else if (sc.st_kind[s] >= 3) econ_goal(sc, T, *run, s, gx, gy);
#if defined(WORLD) && READY
        else if (route && run->mending && sc.ndep) econ_depot(sc, T[0].x, T[0].y, gx, gy);
#endif
        else { gx = w.bx[sc.st_pb[s]]; gy = w.by[sc.st_pb[s]]; }
        return;
    }
    if (sc.en_r > 0.0f) {
        gx = (sc.en_near >= 10 ? w.bx[sc.en_near - 10] : 0.5f * ARENA) + sc.en_off[0];
        gy = (sc.en_near >= 10 ? w.by[sc.en_near - 10] : 0.5f * ARENA) + sc.en_off[1];
        return;
    }
    bool pb = sc.npb > 0 && (sc.captured || sc.hold_pb >= 0 || sc.pb_dead || sc.standing_max >= 0 || sc.pb_dmg_max >= 0);
    gx = pb ? w.bx[0] : T[1].x; gy = pb ? w.by[0] : T[1].y;
}

#ifdef FOREST
// The camp's castles: each dormant pillbox in `bits` rises where the file put it, whole, its first shot a
// reload away.
__device__ inline void camp_spawn(Arena& w, const ScenRun& run, int bits) {
    for (int q = 0; q < PILLBOXES; q++)
        if (bits & (1 << q)) { w.bx[q] = run.sx[q]; w.by[q] = run.sy[q]; w.bhp[q] = PB_HEALTH; w.brl[q] = PB_RELOAD; }
}
#endif

// The arena and both tanks of a file, from the dice: training's tasks and the gauntlet's runs alike.
__device__ void scen_setup(const Scen& sc, Rng& r, Arena& w, Tank* T, ScenRun& run) {
    for (int p = 0; p < PILLARS; p++) { w.px[p] = -1000.0f; w.py[p] = -1000.0f; w.pr[p] = 0.01f; }
    for (int q = 0; q < PILLBOXES; q++) { w.bx[q] = -1000.0f; w.by[q] = -1000.0f; w.bhp[q] = 0.0f; w.brl[q] = 0.0f; }
#ifdef FOREST
    for (int g = 0; g < GROVES; g++) { w.gx[g] = -1000.0f; w.gy[g] = -1000.0f; w.gr[g] = 0.0f; }
    for (int b = 0; b < WALLS; b++) { w.wx0[b] = w.wy0[b] = 1e9f; w.wx1[b] = w.wy1[b] = -1e9f; w.whp[b] = -1.0f; }
    w.nwall = 0;
    w.changed = 0;
    for (int q = 0; q < PILLBOXES; q++) w.bown[q] = -1;
    w.tm = nullptr; w.tsym = 0u; ground_clear(w);          // a gauntlet's file lays its own arena: no ground under it
#endif
    const float c = 0.5f * ARENA;
    for (int i = 0; i < 2; i++) {
        float bx = c, by = c;
        if (sc.rel[i] >= 0) { bx = T[sc.rel[i]].x; by = T[sc.rel[i]].y; }
        float rot = sc.around[i] ? r.in(-3.14159265f, 3.14159265f) : 0.0f;
        float ox = sc.off[i][0] * __cosf(rot) - sc.off[i][1] * __sinf(rot), oy = sc.off[i][0] * __sinf(rot) + sc.off[i][1] * __cosf(rot);
        Tank& t = T[i];
        t.x = fminf(fmaxf(bx + ox, 1.5f), ARENA - 1.5f);
        t.y = fminf(fmaxf(by + oy, 1.5f), ARENA - 1.5f);
        t.v = 0; t.hp = sc.armor[i] * HP; t.reload = sc.reload[i]; t.slife = 0; t.sx = t.sy = -100.0f; t.sdx = t.sdy = 0; t.shells = sc.shells[i];
        t.mt = 0.0f; t.mx = t.my = -1000.0f;
        t.a = sc.head_any[i] ? r.in(-3.14159265f, 3.14159265f) : sc.head[i];
#ifdef FOREST
        t.side = i;
#endif
    }
    for (int i = 0; i < 2; i++)
        if (sc.head_to[i] >= 0) T[i].a = atan2f(T[sc.head_to[i]].y - T[i].y, T[sc.head_to[i]].x - T[i].x);
    // A pillbox, a grove or a wall: from where it is near (the centre, a seat, an earlier pillbox), its
    // offset, then `away` tiles toward a seat (from it, when negative), as treadcore's placer does.
    auto spot = [&](int near, const float* off, int toward, float away, float& x, float& y) {
        x = c; y = c;
        if (near >= 10) { x = w.bx[near - 10]; y = w.by[near - 10]; }
        else if (near >= 0) { x = T[near].x; y = T[near].y; }
        x += off[0]; y += off[1];
        if (toward >= 0) {
            float dx = T[toward].x - x, dy = T[toward].y - y, dl = fmaxf(sqrtf(dx * dx + dy * dy), 1e-4f);
            x += dx / dl * away; y += dy / dl * away;
        }
    };
    for (int q = 0; q < sc.npb && q < PILLBOXES; q++) {
        spot(sc.pb_near[q], sc.pb_off[q], sc.pb_toward[q], sc.pb_away[q], w.bx[q], w.by[q]);
        w.bhp[q] = PB_HEALTH; w.brl[q] = 0.0f;
#ifdef FOREST
        w.bown[q] = sc.pb_own[q];
#endif
    }
#ifdef FOREST
    for (int g = 0; g < sc.ngr && g < GROVES; g++) {
        spot(sc.gr_near[g], sc.gr_off[g], sc.gr_toward[g], sc.gr_away[g], w.gx[g], w.gy[g]);
        w.gr[g] = sc.gr_r[g];
    }
    for (int b = 0; b < sc.nwall && b < WALLS; b++) {
        float z[2] = {0.0f, 0.0f}, px, py;
        spot(sc.w_near[b], z, -1, 0.0f, px, py);
        w.wx0[b] = px + sc.w_box[b][0]; w.wx1[b] = px + sc.w_box[b][1];
        w.wy0[b] = py + sc.w_box[b][2]; w.wy1[b] = py + sc.w_box[b][3];
        w.whp[b] = WALL_HP;                 // every wall takes the gun (LR 154); `breakable` is now every wall's
        w.nwall = b + 1;
    }
#endif
#ifdef NAV
    for (int i = 0; i < 2; i++) {
        for (int m = 0; m < MEM; m++) T[i].mem[m] = 0.0f;
        for (int k = 0; k < 8; k++) T[i].navc[k] = 0.0f;
        T[i].spin_t = T[i].spin_hold = T[i].went = 0.0f;
#if NEAR_IN
        for (int k = 0; k < NEAR_IN; k++) T[i].nearc[k] = 0.0f;
#endif
        T[i].tick = 0;
#if CENSUS
        T[i].cstep = 0;
#endif
#if ATTEND
        T[i].an = 0; T[i].ahead = 0; T[i].astep = 0;
#endif
    }
#endif
    run.hits = run.hits_on = run.pb_on = run.took = 0;
    run.when = -1.0f; run.held = 0.0f; run.a0 = T[0].hp;
    run.stage = 0; run.st_at = 0.0f; run.camp = 0.0f;
    run.last = 0; run.lx = T[0].x; run.ly = T[0].y; run.la = T[0].a;
    run.pel = run.raised = run.vested = run.crates = 0; run.ticks = 0; run.dstock = 0.0f;
    run.target = sc.nst > 0 ? sc.st_pb[sc.nst - 1] : 0; run.site = 0; run.ends = 0; run.falls = 0; run.mending = 0;
    for (int q = 0; q < PILLBOXES; q++) run.took_at[q] = -1.0f;
    for (int k = 0; k < G_DROP; k++) run.drop[k][0] = run.drop[k][1] = run.drop[k][2] = run.drop[k][3] = 0.0f;
    run.dropped[0] = run.dropped[1] = 0;
    for (int q = 0; q < PILLBOXES; q++) run.own_t[q] = 0.0f;
    run.carry = run.delivered = run.at_ore = run.resup = run.held_own = 0.0f;
    for (int k = 0; k < G_ORE; k++) run.ostock[k] = k < sc.nore ? sc.ore_stock[k] : 0.0f;
#ifdef FOREST
    for (int s = 0; s < sc.nst && s < STAGES; s++) {
        float z = 0.0f;
        spot(sc.st_near[s], sc.st_off[s], -1, z, run.gx[s], run.gy[s]);
    }
    for (int q = 0; q < PILLBOXES; q++) {
        run.sx[q] = w.bx[q]; run.sy[q] = w.by[q];
        if (sc.pb_dormant & (1 << q)) { w.bx[q] = w.by[q] = -1000.0f; w.bhp[q] = 0.0f; }
    }
    if (sc.nst > 0) camp_spawn(w, run, sc.st_spawn[0]);
#endif
    float gx, gy;
    scen_goal(sc, w, T, gx, gy, &run);
    run.d0 = sqrtf((T[0].x - gx) * (T[0].x - gx) + (T[0].y - gy) * (T[0].y - gy));
    run.g0 = -1.0f;
}

#ifdef NAV
// A run's route: the grid of its arena and the field toward its goal, again every NAV_EVERY steps (the
// goal may be a tank that moves) or when a wall has fallen.
__device__ void scen_nav(const Scen& sc, Arena& w, const Tank* T, Grid& g, Nav& nv, int t, const ScenRun& run) {
    if (t == 0 || w.changed) { nav_reset(w, g, nv, nullptr); w.changed = 0; }
    scen_goal(sc, w, T, nv.gx, nv.gy, &run, true);
    if (nv.stage != run.stage) { nv.gc = -1; nv.stage = run.stage; }
    // An "arm" or "deliver" stage's goal changes within the stage (a deposit, then home): the field follows it.
    // Every other goal stands still for its stage, or is a tank, whose field the reset above keeps as it was.
    if (sc.nst > 0 && run.stage < sc.nst && sc.st_kind[run.stage] >= 3 && nv.gc >= 0 && nv.gc != cell_of(nv.gx, nv.gy)) nv.gc = -1;
    // ENDLESS: the target moves (a new pillbox, or the depot to mend): the field follows it.
    if (sc.endless && nv.gc >= 0 && nv.gc != cell_of(nv.gx, nv.gy)) nv.gc = -1;
#if defined(WORLD) && READY
    // READY: home to the depot and back to the pillbox: the field follows.
    if (sc.ndep && nv.gc >= 0 && nv.gc != cell_of(nv.gx, nv.gy)) nv.gc = -1;
#endif
    nv.now = t;
    // A task's goal mostly stands still (a pillbox, a point), so its field is made once a run; the run's
    // progress along the route (run.g0, g1) reads it at the start and the end.
    if (nv.gc < 0) nav_field(g, nv.gx, nv.gy, nv);
}
// The field brought up to the goal where it is now, for the run's last reading of its progress.
__device__ inline void nav_fresh(Nav& nv) {
    if (nv.gc != cell_of(nv.gx, nv.gy)) nav_field(*nv.g, nv.gx, nv.gy, nv);
}
// The steps of the route from a place to the goal, in tiles; -1 when there is no way.
__device__ inline float geo_of(const Nav& nv, float x, float y) {
    int d = nv.d[cell_of(x, y)];
    return d >= 255 ? -1.0f : d * CELL;
}
#endif

#ifdef FOREST
// One step of the economy (above): depots rearm and mend their side, the learner eats pellets, mines and hauls,
// and what it delivers raises its pillboxes. What it earns goes to the camp's pay, as a stage's does, and at the
// last chance's price after a fall.
__device__ void scen_economy(const Scen& sc, Arena& w, Tank* T, ScenRun& run) {
    const float c = 0.5f * ARENA;
    Tank& A = T[0];
    float price = run.last ? sc.last_pay : 1.0f;
    run.resup += DT;
    bool tick = run.resup >= RESUPPLY_S - 1e-4f;
    if (tick) { run.resup -= RESUPPLY_S; run.ticks++; }
    for (int k = 0; k < sc.ndep; k++) {
        float x = c + sc.dep_off[k][0], y = c + sc.dep_off[k][1];
        for (int i = 0; i < 2; i++) {
            Tank& u = T[i];
            if (u.hp <= 0.0f || sc.dep_own[k] != i) continue;
            float dd = (u.x - x) * (u.x - x) + (u.y - y) * (u.y - y);
            if (tick && dd <= DEPOT_R * DEPOT_R) {
                u.hp = fminf(u.hp + REPAIR_HP, HP);
                float before = u.shells;
                if ((run.ticks & 1) == 0) u.shells = fminf(u.shells + 1.0f, SHELLS);
                // The smelter's shells: a second a second while the learner's depot has stock.
                if (i == 0 && sc.smelt && run.dstock >= 1.0f && (run.ticks & 1) == 1 && u.shells < SHELLS) { u.shells += 1.0f; run.dstock -= 1.0f; }
                if (i == 0) run.camp += price * sc.ammo_pay * (u.shells - before);
            }
            if (i == 0 && run.carry > 0.0f && dd <= SMELT_R * SMELT_R) {
                run.camp += price * sc.ore_pay * run.carry;
                run.delivered += run.carry;
                if (sc.smelt) run.dstock += run.carry;
                run.carry = 0.0f;
                // Rapid expansion: each `expand` ore delivered raises the next dormant pillbox of the learner's.
                while (sc.expand > 0 && run.delivered >= (float)(sc.expand * (__popc(run.raised) + 1))) {
                    int q = -1;
                    for (int b = 0; b < sc.npb && b < PILLBOXES; b++)
                        if ((sc.pb_dormant & (1 << b)) && sc.pb_own[b] == 0 && !(run.raised & (1 << b)) && w.bhp[b] <= 0.0f) { q = b; break; }
                    if (q < 0) break;
                    run.raised |= 1 << q;
                    camp_spawn(w, run, 1 << q);
                    w.bown[q] = 0;
                }
            }
        }
    }
    if (A.hp > 0.0f) {
        // The deposits: standing on one with ore left, ORE_S seconds for ORE_HARVEST, up to ORE_MAX carried.
        bool on = false;
        for (int k = 0; k < sc.nore; k++) {
            float x = c + sc.ore_off[k][0], y = c + sc.ore_off[k][1];
            if (run.ostock[k] <= 0.0f || run.carry >= ORE_MAX || (A.x - x) * (A.x - x) + (A.y - y) * (A.y - y) > ORE_R * ORE_R) continue;
            on = true;
            run.at_ore += DT;
            if (run.at_ore >= ORE_S - 1e-4f) {
                float h = fminf(fminf(ORE_HARVEST, run.ostock[k]), ORE_MAX - run.carry);
                run.ostock[k] -= h; run.carry += h; run.at_ore = 0.0f;
            }
            break;
        }
        if (!on) run.at_ore = 0.0f;
        // The crates: each once, as the tank passes over it, its shells up to the gun's load, each one paid.
        for (int k = 0; k < sc.nammo; k++) {
            if (run.crates & (1u << k)) continue;
            float x = c + sc.ammo_off[k][0], y = c + sc.ammo_off[k][1];
            if ((A.x - x) * (A.x - x) + (A.y - y) * (A.y - y) > AMMO_R * AMMO_R) continue;
            float got = fminf(sc.ammo_n[k], SHELLS - A.shells);
            if (got <= 0.0f) continue;          // a full gun leaves the crate where it lies
            run.crates |= 1u << k;
            A.shells += got;
            run.camp += price * sc.ammo_pay * got;
        }
        // DROPS: what a fallen tank left, taken as the learner passes over it, each shell paid as a crate's.
        for (int k = 0; k < G_DROP; k++) {
            float* d = run.drop[k];
            if (d[2] <= 0.0f && d[3] <= 0.0f) continue;
            if ((A.x - d[0]) * (A.x - d[0]) + (A.y - d[1]) * (A.y - d[1]) > AMMO_R * AMMO_R) continue;
            float got = fminf(d[2], SHELLS - A.shells), ore = fminf(d[3], ORE_MAX - run.carry);
            if (got > 0.0f) { A.shells += got; d[2] -= got; run.camp += price * sc.ammo_pay * got; }
            if (ore > 0.0f) { run.carry += ore; d[3] -= ore; }
        }
        // The pellets: each once, as the tank passes over it.
        for (int k = 0; k < sc.npel; k++) {
            if (run.pel & (1u << k)) continue;
            float x = c + sc.pel_off[k][0], y = c + sc.pel_off[k][1];
            if ((A.x - x) * (A.x - x) + (A.y - y) * (A.y - y) <= PEL_R * PEL_R) { run.pel |= 1u << k; run.camp += price * sc.pel_pay; }
        }
    }
    if (sc.hold_pays)
        for (int q = 0; q < sc.npb && q < PILLBOXES; q++)
            if (w.bhp[q] > 0.0f && w.bown[q] == 0) run.held_own += DT;
    // The vesting clock: a pillbox that was not the learner's at the start (nor raised by its deliveries) and stands
    // its now; lost or down, the clock starts again.
    if (sc.vest > 0.0f)
        for (int q = 0; q < sc.npb && q < PILLBOXES; q++) {
            bool mine_now = w.bhp[q] > 0.0f && w.bown[q] == 0 && sc.pb_own[q] != 0 && !(run.raised & (1u << q));
            run.own_t[q] = mine_now ? run.own_t[q] + DT : 0.0f;
            if (run.own_t[q] >= sc.vest - 1e-4f) run.vested |= 1u << q;
        }
}
#endif

// One step of a file: the learner (seat 0) by `net`, the other seat by its file's brain.
__device__ int scen_step(const Scen& sc, const float* net, Arena& w, Tank* T, float* in, float* actA, float* actB, ScenRun& run, int t, Nav* nv = nullptr) {
    Tank& A = T[0];
    Tank& B = T[1];
    for (int i = 0; i < NOUT; i++) { actA[i] = 0.0f; actB[i] = 0.0f; }
    actA[2] = actB[2] = -1.0f;
    if (A.hp > 0.0f) decide(net, A, B, w, in, actA, nv);
    if (B.hp > 0.0f && sc.brain[1] >= 0) scripted(B, A, Skill{0.12f, 8.0f, sc.brain[1]}, w, actB);
    float shells = A.shells;
    drive(A, actA, w);
    drive(B, actB, w);
    if (run.when < 0.0f && ((sc.reaction == 0 && A.shells < shells) || (sc.reaction == 1 && A.v > 0.5f))) run.when = t * DT;
    int fa = fly_world(A, B, w), fb = fly_world(B, A, w);
    if (fa == 1) run.hits++;
    if (fb == 1) run.hits_on++;
    int pa = guns(w, A, B);
    run.pb_on += pa;
#ifdef FOREST
    run.took += takeover(w, A, B);
    if (sc.hold_pb >= 0 && w.bhp[sc.hold_pb] > 0.0f && w.bown[sc.hold_pb] == 0) run.held += DT;
    // DROPS: a tank that has just fallen leaves its crate (the oldest crate gives way when all are lying).
    if (sc.drops)
        for (int i = 0; i < 2; i++) {
            Tank& u = T[i];
            if (u.hp > 0.0f) { run.dropped[i] = 0; continue; }
            if (run.dropped[i]) continue;
            run.dropped[i] = 1;
            float ore = i == 0 ? run.carry : 0.0f;
            if (u.shells <= 0.0f && ore <= 0.0f) continue;
            int k = 0;
            for (int j = 0; j < G_DROP; j++) if (run.drop[j][2] <= 0.0f && run.drop[j][3] <= 0.0f) { k = j; break; } else if (j == G_DROP - 1) k = run.ends % G_DROP;
            run.drop[k][0] = u.x; run.drop[k][1] = u.y; run.drop[k][2] = u.shells; run.drop[k][3] = ore;
            u.shells = 0.0f;
            if (i == 0) run.carry = 0.0f;
        }
    if (sc.ndep || sc.nore || sc.npel || sc.nammo || sc.hold_pays || sc.vest > 0.0f || sc.drops) scen_economy(sc, w, T, run);
    if (sc.nst > 0 && run.stage < sc.nst) {
        int s = run.stage, q = sc.st_pb[s];
        bool done = sc.st_kind[s] == 0 ? (A.x - run.gx[s]) * (A.x - run.gx[s]) + (A.y - run.gy[s]) * (A.y - run.gy[s]) <= sc.st_r[s] * sc.st_r[s]
                  : sc.st_kind[s] == 1 ? w.bhp[q] > 0.0f && w.bown[q] == 0
                  : sc.st_kind[s] == 3 ? run.delivered >= sc.st_n[s]
                  : sc.st_kind[s] == 4 ? A.shells >= sc.st_n[s]
                  : w.bhp[q] <= 0.0f;
        if (done && A.hp > 0.0f) {
            float took = t * DT - run.st_at;
            run.camp += (run.last ? sc.last_pay : 1.0f) * sc.st_reward[s] * (1.0f + CAMP_QUICK * fmaxf(0.0f, 1.0f - took / fmaxf(sc.st_quick[s], 0.1f)));
            run.stage++;
            run.st_at = t * DT;
            run.lx = A.x; run.ly = A.y; run.la = A.a;
            if (run.stage < sc.nst) {
                camp_spawn(w, run, sc.st_spawn[run.stage]);
                // The next stage's progress is measured from here.
                float gx, gy;
                scen_goal(sc, w, T, gx, gy, &run);
                run.d0 = sqrtf((A.x - gx) * (A.x - gx) + (A.y - gy) * (A.y - gy));
                run.g0 = -1.0f;
            }
        }
        // The last chance: fallen before the last stage, the learner rises once where this stage began, its
        // armour, gun and shells as at the start and its memory as it is; the stage's quick clock starts again.
        // The castles stay as they stand. Its progress is still measured from the stage's start, where it is.
        if (A.hp <= 0.0f && sc.last_pay > 0.0f && !run.last && run.stage < sc.nst) {
            run.last = 1;
            A.hp = run.a0; A.x = run.lx; A.y = run.ly; A.a = run.la; A.v = 0.0f;
            A.reload = sc.reload[0]; A.slife = 0.0f; A.sx = A.sy = -100.0f; A.sdx = A.sdy = 0.0f; A.shells = sc.shells[0];
            run.st_at = t * DT;
        }
    }
#endif
#ifdef FOREST
    if (sc.endless && sc.nsite > 0 && (sc.nst == 0 || run.stage >= sc.nst)) {
        // The endless learner never stops: fallen, it rises at once at its depot (else where its last stage began),
        // whole, its gun at the file's load, its memory kept; what it carried lies where it fell (DROPS), and every
        // take from then pays last_chance's share. Under MEND_LOW of its armour it mends first, to MEND_FULL.
        if (A.hp <= 0.0f) {
            float gx = run.lx, gy = run.ly;
#ifdef WORLD
            if (sc.ndep) econ_depot(sc, A.x, A.y, gx, gy);
#endif
            run.last = 1; run.falls++;
            A.hp = run.a0; A.x = gx; A.y = gy; A.v = 0.0f;
            A.reload = sc.reload[0]; A.slife = 0.0f; A.sx = A.sy = -100.0f; A.sdx = A.sdy = 0.0f; A.shells = sc.shells[0];
        }
#if !READY
        if (A.hp < MEND_LOW * run.a0) run.mending = 1;
        else if (A.hp >= MEND_FULL * run.a0) run.mending = 0;
#endif
    }
    // ENDLESS: the target taken (the stages done), a new one rises at the next site, the other side's, its guard beside it.
    if (sc.endless && sc.nsite > 0 && (sc.nst == 0 || run.stage >= sc.nst) && A.hp > 0.0f) {
        int q = run.target;
        if (q >= 0 && q < PILLBOXES && w.bhp[q] > 0.0f && w.bown[q] == 0) {
            run.took_at[q] = t * DT;
            run.ends++;
            run.camp += (run.last ? sc.last_pay : 1.0f) * sc.take_pay;
            int k = -1;
            for (int j = 0; j < PILLBOXES; j++) if (w.bx[j] < -100.0f && !(sc.pb_dormant & (1 << j))) { k = j; break; }
            if (k < 0)
                for (int j = 0; j < PILLBOXES; j++)
                    if (j != q && w.bown[j] == 0 && (k < 0 || run.took_at[j] < run.took_at[k])) k = j;
            if (k < 0) k = q;
            const float c = 0.5f * ARENA;
            int s_ = run.site++ % sc.nsite;
            w.bx[k] = c + sc.site_off[s_][0]; w.by[k] = c + sc.site_off[s_][1];
            w.bhp[k] = PB_HEALTH; w.brl[k] = PB_RELOAD; w.bown[k] = 1;
            run.target = k;
            if (sc.brain[1] >= 0) {
                Tank& G = T[1];
                if (G.hp <= 0.0f) {
                    G.hp = HP; G.v = 0.0f; G.reload = sc.reload[1]; G.slife = 0.0f; G.sx = G.sy = -100.0f; G.sdx = G.sdy = 0.0f;
                    G.shells = sc.shells[1];
                }
                G.x = w.bx[k] + 2.0f; G.y = w.by[k];
            }
        }
    }
#if defined(WORLD) && READY
    // READY: going for a pillbox that stands, home first -- out of the fight, never from it -- when the living guard's
    // one shell would end the learner or its gun is near empty; on with MEND_FULL of its armour (while the guard lives)
    // and a full gun. A guard is fought where GUARD_FIRST fights it: alive, in the gun's reach, seen, in a clear line.
    // A pillbox felled is taken by driving onto it, which needs no shells.
    if (sc.ndep && A.hp > 0.0f) {
        const Tank& G = T[1];
        bool staged = sc.nst > 0 && run.stage < sc.nst;
        int q = staged ? sc.st_pb[run.stage] : run.target;
        bool fight = (staged ? sc.st_kind[run.stage] == 1 || sc.st_kind[run.stage] == 2 : sc.endless && sc.nsite > 0)
                     && q >= 0 && q < PILLBOXES && w.bhp[q] > 0.0f && w.bown[q] != 0;
        bool guard = G.hp > 0.0f;
        float ex = G.x - A.x, ey = G.y - A.y, ed = sqrtf(ex * ex + ey * ey);
        bool engaged = guard && ed < GUN_RANGE && !hidden_from(G.x, G.y, ed, w) && line_clear(A.x, A.y, G.x, G.y, w);
        bool low = (guard && A.hp <= DAMAGE) || A.shells <= READY_SHELLS;
        bool ready = (!guard || A.hp >= MEND_FULL * run.a0) && A.shells >= SHELLS;
        if (!fight) run.mending = 0;
        else if (low && !engaged) run.mending = 1;
        else if (ready) run.mending = 0;
    }
#endif
#endif
    // What the shells and the pillboxes did this step, for a trace: A's shell, B's, pillbox shots on A.
    return fa | (fb << 2) | (min(pa, 3) << 4);
}

// A camp whose stages are all done is over, passed or (done on its last chance) not: for the early end.
__device__ inline bool camp_over(const Scen& sc, const ScenRun& run) { return !sc.endless && sc.nst > 0 && run.stage >= sc.nst; }

// Did the run do what its file asks?
__device__ bool scen_judge(const Scen& sc, const Arena& w, const Tank* T, const ScenRun& run) {
    const Tank& A = T[0];
    const Tank& B = T[1];
    bool ok = true;
    if (sc.hits_min >= 0) ok = ok && run.hits >= sc.hits_min;
    if (sc.hits_on_max >= 0) ok = ok && run.hits_on + run.pb_on <= sc.hits_on_max;
    if (sc.alive >= 0) ok = ok && A.hp > 0.0f;
    for (int q = 0; q < PILLBOXES; q++)
        if (sc.pb_dead & (1 << q)) ok = ok && w.bhp[q] <= 0.0f;
    if (sc.pb_dmg_max >= 0) ok = ok && run.pb_on <= sc.pb_dmg_max;
    if (sc.standing_max >= 0) {
        int st = 0;
        for (int q = 0; q < sc.npb && q < PILLBOXES; q++) st += w.bhp[q] > 0.0f;
        ok = ok && st <= sc.standing_max;
    }
    if (sc.armor_share >= 0.0f) ok = ok && A.hp >= sc.armor_share * run.a0 - 1e-3f;
    if (sc.outscores >= 0) ok = ok && run.hits > run.hits_on;
    if (sc.win >= 0) ok = ok && B.hp <= 0.0f && A.hp > 0.0f;
    if (sc.en_r > 0.0f) {
        float gx, gy;
        scen_goal(sc, w, T, gx, gy);
        ok = ok && (A.x - gx) * (A.x - gx) + (A.y - gy) * (A.y - gy) <= sc.en_r * sc.en_r;
    }
#ifdef FOREST
    if (sc.nst > 0) ok = ok && run.stage >= sc.nst && !run.last;
    for (int q = 0; q < PILLBOXES; q++)
        if (sc.captured & (1 << q)) ok = ok && w.bhp[q] > 0.0f && w.bown[q] == 0;
    if (sc.hold_pb >= 0) ok = ok && run.held >= sc.hold_s;
#endif
    return ok;
}

// THE TASK'S FITNESS (Paul, 6 November: "Make a better designed fitness"): what training pays a task run.
// Passing is worth TASK_PASS, more than a duel's win, because it is the decision the gauntlet will ask;
// short of passing, the run is paid for getting there -- the share of the way to its goal it closed
// (navigation, the maze's signal, which a pass alone gives too seldom to learn from) -- and for the
// game's score, as a duel is: hits given less taken, a pillbox taken, held ground.
#define TASK_PASS 3.0f
__device__ float scen_fitness(const Scen& sc, const Arena& w, const Tank* T, const ScenRun& run, bool pass, float g1 = -1.0f) {
    float gx, gy;
    scen_goal(sc, w, T, gx, gy, &run);
    float d1 = sqrtf((T[0].x - gx) * (T[0].x - gx) + (T[0].y - gy) * (T[0].y - gy));
    float progress = run.d0 > 1.0f ? fminf(fmaxf((run.d0 - d1) / run.d0, -1.0f), 1.0f) : 0.0f;
    // THE WAY CLOSED ALONG THE ROUTE, NOT THE CROW'S LINE (NAV): in the S maze the straight line to the
    // goal is the wrong way, and paying it taught a net to press against the first wall. Paid along the
    // route's steps (a potential, as Ng, Harada and Russell's shaping is), the detour is progress.
    if (run.g0 > 0.0f && g1 >= 0.0f) progress = fminf(fmaxf((run.g0 - g1) / run.g0, -1.0f), 1.0f);
    float f = (pass ? TASK_PASS : 0.0f) + progress + (float)run.hits - (float)run.hits_on - 0.33f * run.pb_on;
#ifdef FOREST
    // With `vest`, a capture pays once it has vested (above), not as it is taken.
    f += SCORE_CAPTURE_W * (sc.vest > 0.0f ? (float)__popc(run.vested) : (float)run.took) + SCORE_HOLD_W * (run.held / HOLD_EVERY_S) + SCORE_KILL_W * (T[1].hp <= 0.0f ? 1.0f : 0.0f);
    // The camp's stages, each paid as it was done (the quicker, the more); the progress above is toward the
    // stage it stands at. The economy's pellets and ore are in it too.
    f += run.camp;
    if (sc.hold_pays) f += SCORE_HOLD_W * (run.held_own / HOLD_EVERY_S);
#endif
    return f;
}
#endif

// ---- ONE NET, TWO TARGETS (orrery's docs/one-net-plan.md, phase U1) ----------------------------------
// treadcore-brain's onenet.rs runs this file's `think` on the CPU; the two must agree. `--parity-net FIXTURE OUT`
// reads the fixture onenet.rs writes (magic TCPAR1, a count, a TCNET2 net, the inputs), puts every input through
// the GPU's own `think` with the fixture's weights, and writes the outputs, NOUT floats an input, for onenet.rs's
// test to compare. The fixture's net must be this build's shape.
__global__ void parity_think(const float* __restrict__ w, const float* __restrict__ xs, float* ys, int n) {
    int k = blockIdx.x * blockDim.x + threadIdx.x;
    if (k >= n) return;
    float in[NIN], out[NOUT];
    for (int i = 0; i < NIN; i++) in[i] = xs[(size_t)k * NIN + i];
    think(w, in, out);
    for (int j = 0; j < NOUT; j++) ys[(size_t)k * NOUT + j] = out[j];
}

#if ATTEND
// ATTEND'S PARITY ON THE CARD (A4): orrery's attend.py writes a fixture (ATPAR1: magic, u32 version, NIN, NOUT, genes,
// steps, MLP genes; then the genes, the inputs, attend.py's outputs as f32); this build's think_attend plays its inputs
// one step after another on one thread, the cache of moments running on, and writes its outputs, NOUT floats a step, for
// attend_port.py to hold to attend.py's.
__global__ void parity_attend(const float* __restrict__ w, const float* __restrict__ xs, float* ys, int steps) {
    Tank me;
    me.an = 0; me.ahead = 0; me.astep = 0;
    for (int t = 0; t < steps; t++) {
        float in[NIN], out[NOUT];
        for (int i = 0; i < NIN; i++) in[i] = xs[(size_t)t * NIN + i];
        think_attend(w, in, out, me);
        for (int k = 0; k < NOUT; k++) ys[(size_t)t * NOUT + k] = out[k];
    }
}

static int run_parity_attend(const std::string& fx, const std::string& outp) {
    FILE* f = fopen(fx.c_str(), "rb");
    if (!f) { perror(fx.c_str()); return 1; }
    char mg[8];
    uint32_t hd[6];
    if (fread(mg, 1, 8, f) != 8 || fread(hd, 4, 6, f) != 6 || memcmp(mg, "ATPAR1\0\0", 8) != 0 || hd[1] != NIN || hd[2] != NOUT || hd[3] != (uint32_t)NW) {
        fprintf(stderr, "%s: not an ATTEND fixture of this build (genes %d)\n", fx.c_str(), NW);
        fclose(f);
        return 1;
    }
    int steps = (int)hd[4];
    std::vector<float> g(NW), xs((size_t)steps * NIN), ys((size_t)steps * NOUT);
    bool ok = fread(g.data(), 4, g.size(), f) == g.size() && fread(xs.data(), 4, xs.size(), f) == xs.size();
    fclose(f);
    if (!ok) { fprintf(stderr, "%s: short\n", fx.c_str()); return 1; }
    float *d_w, *d_x, *d_y;
    CK(cudaMalloc(&d_w, g.size() * 4)); CK(cudaMalloc(&d_x, xs.size() * 4)); CK(cudaMalloc(&d_y, ys.size() * 4));
    CK(cudaMemcpy(d_w, g.data(), g.size() * 4, cudaMemcpyHostToDevice));
    CK(cudaMemcpy(d_x, xs.data(), xs.size() * 4, cudaMemcpyHostToDevice));
    parity_attend<<<1, 1>>>(d_w, d_x, d_y, steps);
    CK(cudaGetLastError());
    CK(cudaDeviceSynchronize());
    CK(cudaMemcpy(ys.data(), d_y, ys.size() * 4, cudaMemcpyDeviceToHost));
    FILE* o = fopen(outp.c_str(), "wb");
    if (!o) { perror(outp.c_str()); return 1; }
    fwrite(ys.data(), 4, ys.size(), o);
    fclose(o);
    printf("# parity-attend: %d steps of %s through think_attend -> %s\n", steps, fx.c_str(), outp.c_str());
    cudaFree(d_w); cudaFree(d_x); cudaFree(d_y);
    return 0;
}
#endif

static int run_parity(const std::string& fx, const std::string& outp) {
    FILE* f = fopen(fx.c_str(), "rb");
    if (!f) { perror(fx.c_str()); return 1; }
    std::vector<unsigned char> b;
    unsigned char buf[65536];
    size_t got;
    while ((got = fread(buf, 1, sizeof buf, f)) > 0) b.insert(b.end(), buf, buf + got);
    fclose(f);
    auto u32 = [&](size_t at) { uint32_t v; memcpy(&v, &b[at], 4); return (int)v; };
    if (b.size() < 36 || memcmp(&b[0], "TCPAR1\0\0", 8) != 0 || memcmp(&b[12], "TCNET2\0\0", 8) != 0) { fprintf(stderr, "%s: not a parity fixture\n", fx.c_str()); return 1; }
    int n = u32(8), nin = u32(24), h = u32(28), nout = u32(32);
    if (nin != NIN || h != H || nout != NOUT) {
        fprintf(stderr, "%s: a %d-%d-%d-%d net; this build's is %d-%d-%d-%d\n", fx.c_str(), nin, h, h, nout, NIN, H, H, NOUT);
        return 1;
    }
    size_t at_w = 36, at_x = at_w + (size_t)NW * 4;
    if (b.size() != at_x + (size_t)n * NIN * 4) { fprintf(stderr, "%s: %zu bytes, not the fixture's own\n", fx.c_str(), b.size()); return 1; }
    std::vector<float> w(NW), xs((size_t)n * NIN), ys((size_t)n * NOUT);
    memcpy(w.data(), &b[at_w], (size_t)NW * 4);
    memcpy(xs.data(), &b[at_x], xs.size() * 4);
    float *d_w, *d_x, *d_y;
    CK(cudaMalloc(&d_w, w.size() * 4)); CK(cudaMalloc(&d_x, xs.size() * 4)); CK(cudaMalloc(&d_y, ys.size() * 4));
    CK(cudaMemcpy(d_w, w.data(), w.size() * 4, cudaMemcpyHostToDevice));
    CK(cudaMemcpy(d_x, xs.data(), xs.size() * 4, cudaMemcpyHostToDevice));
    parity_think<<<(n + 127) / 128, 128>>>(d_w, d_x, d_y, n);
    CK(cudaGetLastError());
    CK(cudaDeviceSynchronize());
    CK(cudaMemcpy(ys.data(), d_y, ys.size() * 4, cudaMemcpyDeviceToHost));
    FILE* o = fopen(outp.c_str(), "wb");
    if (!o) { perror(outp.c_str()); return 1; }
    fwrite(ys.data(), 4, ys.size(), o);
    fclose(o);
    printf("# parity: %d inputs through think, a %d-%d-%d-%d net, to %s\n", n, NIN, H, H, NOUT, outp.c_str());
    return 0;
}

#ifdef FOREST
// ---- THE GAME'S GROUND, ON THE HOST: windows.bin read, each tile made the byte TILES reads -----------------------------
// Treadcore's Terrain numbers (map.rs): 0 Grass, 1 Forest, 2 Road, 3 Water, 4 Bridge, 5 Rubble, 6 Depot, 7 Wall, 8 Pad,
// 9 Concrete. Solid (passable() false): Water, Wall, Concrete. Fire (blocks_fire()): Forest, Wall, Concrete. Kind: Road
// and Pad 1, Forest 2, Rubble 3. Then each tile's whole tiles to the nearest solid one, square to square, 15 at most;
// whether it is deep forest (it and its four neighbours on the window Forest); its whole tiles to the nearest tile
// that stops a shot, 15 at most; and to the nearest deep forest, 7 at most.
static void encode_ground(const unsigned char* terr, tile_t* out) {
    const int S = T_SIDE, R = 15;
    static std::vector<std::pair<float, std::pair<int, int>>> ring;
    if (ring.empty()) {
        for (int dy = -R - 1; dy <= R + 1; dy++)
            for (int dx = -R - 1; dx <= R + 1; dx++) {
                float ex = (float)std::max(std::abs(dx) - 1, 0), ey = (float)std::max(std::abs(dy) - 1, 0);
                ring.push_back({std::sqrt(ex * ex + ey * ey), {dx, dy}});
            }
        std::sort(ring.begin(), ring.end());
    }
    auto solid = [&](int t) { return t == 3 || t == 7 || t == 9; };
    auto fire = [&](int t) { return t == 1 || t == 7 || t == 9; };
    auto forest = [&](int x, int y) { return x >= 0 && y >= 0 && x < S && y < S && terr[y * S + x] == 1; };
    auto near = [&](int x, int y, auto is) {
        for (auto& q : ring) {
            if (q.first >= (float)R) break;
            int ax = x + q.second.first, ay = y + q.second.second;
            if (ax < 0 || ay < 0 || ax >= S || ay >= S || !is(terr[ay * S + ax])) continue;
            return (int)std::floor(q.first);
        }
        return R;
    };
    for (int y = 0; y < S; y++)
        for (int x = 0; x < S; x++) {
            int t = terr[y * S + x];
            unsigned int b = 0;
            if (solid(t)) b |= T_SOLID;
            if (t == 1 || t == 7 || t == 9) b |= T_FIRE;
            unsigned int kind = (t == 2 || t == 8) ? 1u : t == 1 ? 2u : t == 5 ? 3u : 0u;
            b |= kind << 2;
            b |= (unsigned int)std::min(near(x, y, solid), R) << 4;
            if (forest(x, y) && forest(x + 1, y) && forest(x - 1, y) && forest(x, y + 1) && forest(x, y - 1)) b |= T_DEEP;
            b |= (unsigned int)std::min(near(x, y, fire), R) << 9;
            out[y * S + x] = (tile_t)b;
        }
    // Then each tile's whole tiles to the nearest deep forest, 7 at most.
    std::vector<unsigned char> deep(S * S);
    for (int i = 0; i < S * S; i++) deep[i] = (out[i] & T_DEEP) ? 1 : 0;
    for (int y = 0; y < S; y++)
        for (int x = 0; x < S; x++) {
            int d = 7;
            for (auto& q : ring) {
                if (q.first >= 7.0f) break;
                int ax = x + q.second.first, ay = y + q.second.second;
                if (ax < 0 || ay < 0 || ax >= S || ay >= S || !deep[ay * S + ax]) continue;
                d = (int)std::floor(q.first);
                break;
            }
            out[y * S + x] = (tile_t)(out[y * S + x] | ((unsigned int)d << 13));
        }
}
// --windows PATH (default windows.bin here, else beside the binary; "none": no ground). Returns the windows loaded.
static int load_windows(const std::string& want, const char* argv0) {
    std::vector<std::string> tries;
    if (want == "none") return 0;
    if (!want.empty()) tries.push_back(want);
    else {
        tries.push_back("windows.bin");
        std::string a = argv0 ? argv0 : "";
        size_t sl = a.rfind('/');
        if (sl != std::string::npos) tries.push_back(a.substr(0, sl + 1) + "windows.bin");
    }
    for (auto& path : tries) {
        FILE* f = fopen(path.c_str(), "rb");
        if (!f) continue;
        char mg[8];
        uint32_t hd[2];
        if (fread(mg, 1, 8, f) != 8 || fread(hd, 4, 2, f) != 2 || memcmp(mg, "TCWIN1\0\0", 8) != 0 || hd[1] != (uint32_t)T_SIDE || hd[0] == 0) {
            fprintf(stderr, "%s: not a windows file (TCWIN1, %d x %d)\n", path.c_str(), T_SIDE, T_SIDE);
            fclose(f);
            exit(1);
        }
        int n = (int)hd[0];
        const size_t per = (size_t)T_SIDE * T_SIDE;
        std::vector<unsigned char> packed(n * per / 2), terr(per);
        std::vector<tile_t> enc(n * per);
        bool ok = fread(packed.data(), 1, packed.size(), f) == packed.size();
        fclose(f);
        if (!ok) { fprintf(stderr, "%s: short\n", path.c_str()); exit(1); }
        for (int k = 0; k < n; k++) {
            for (size_t i = 0; i < per; i++) { unsigned char b = packed[(k * per + i) / 2]; terr[i] = (i % 2 == 0) ? (b & 15) : (b >> 4); }
            encode_ground(terr.data(), &enc[k * per]);
        }
        tile_t* d_w;
        CK(cudaMalloc(&d_w, enc.size() * sizeof(tile_t)));
        CK(cudaMemcpy(d_w, enc.data(), enc.size() * sizeof(tile_t), cudaMemcpyHostToDevice));
        CK(cudaMemcpyToSymbol(g_win, &d_w, sizeof(d_w)));
        CK(cudaMemcpyToSymbol(g_nwin, &n, sizeof(n)));
        printf("# ground: %d windows of the game's maps from %s\n", n, path.c_str());
        return n;
    }
    if (!want.empty()) { fprintf(stderr, "%s: no such windows file\n", want.c_str()); exit(1); }
    printf("# ground: none (no windows.bin): the arena of circles and boxes\n");
    return 0;
}
#endif

#if defined(NAV) && defined(HYBRID) && NEAR_IN && !ATTEND
// ---- ONE SHAPE, TWO WORLDS: THE SENSES (Paul, 17 December 2026: "the computation in the GPU and CPU should be of the same
// sensors, nets and inputs. How much do they differ?") ------------------------------------------------------------------
// treadcore-brain's onenet_parity_senses.rs lays out situations in this arena's own terms and writes them (magic TCSNS1,
// the count, SNS_REC, NIN, then SNS_REC floats a situation; the layout is sns_arena's and sns_tank's below). Each is
// played through this file's own code, not a copy: the route, the arcs and NEAR's seven (nav_refresh, as decide works
// them out at a tank's first step), sense, and the hybrid's rules (scripted with the yardstick's skill, then the
// errand), so in[0..NIN) is what decide hands the net. The CPU's copy is held to it input by input.
#define SNS_REC 164
__device__ void sns_tank(const float* r, Tank& t) {
    t.x = r[0]; t.y = r[1]; t.a = r[2]; t.v = r[3]; t.hp = r[4]; t.reload = r[5];
    t.sx = r[6]; t.sy = r[7]; t.sdx = r[8]; t.sdy = r[9]; t.slife = r[10];
    t.shells = r[11]; t.side = (int)r[12]; t.mem[0] = r[13]; t.mem[1] = r[14];
    t.mt = 0.0f; t.mx = t.my = -1000.0f;
    for (int k = 0; k < 8; k++) t.navc[k] = 0.0f;
    for (int k = 0; k < NEAR_IN; k++) t.nearc[k] = 0.0f;
    t.spin_t = t.spin_hold = t.went = 0.0f;
    t.tick = 0;
#if CENSUS
    t.cstep = 0;
#endif
}
__device__ void sns_arena(const float* r, Arena& w) {
    for (int p = 0; p < PILLARS; p++) { w.px[p] = r[p]; w.py[p] = r[6 + p]; w.pr[p] = r[12 + p]; }
    for (int q = 0; q < PILLBOXES; q++) { w.bx[q] = r[18 + q]; w.by[q] = r[22 + q]; w.bhp[q] = r[26 + q]; w.brl[q] = r[30 + q]; w.bown[q] = (int)r[34 + q]; }
    for (int g = 0; g < GROVES; g++) { w.gx[g] = r[38 + g]; w.gy[g] = r[44 + g]; w.gr[g] = r[50 + g]; }
    for (int b = 0; b < WALLS; b++) { w.wx0[b] = r[56 + b]; w.wy0[b] = r[68 + b]; w.wx1[b] = r[80 + b]; w.wy1[b] = r[92 + b]; w.whp[b] = r[104 + b]; }
    w.nwall = (int)r[116];
    w.changed = 0;
    w.tm = nullptr; w.tsym = 0u;
    ground_clear(w);
    // The reward sense's crates (17 December): x, y and shells of each, from 152.
    for (int k = 0; k < CRATES; k++) { w.cx[k] = r[152 + 3 * k]; w.cy[k] = r[153 + 3 * k]; w.cs[k] = r[154 + 3 * k]; }
}
__global__ void parity_senses(const float* __restrict__ fx, float* ys, int n, const tile_t* __restrict__ ground) {
    int k = blockIdx.x * blockDim.x + threadIdx.x;
    if (k >= n) return;
    const float* r = fx + (size_t)k * SNS_REC;
    Arena w;
    Tank me, en;
    sns_arena(r, w);
    // TCSNS2: a situation on the game's ground (r[149] set) reads its 64 x 64 tiles, as a training duel reads a window.
    if (ground && r[149] > 0.5f) w.tm = ground + (size_t)k * T_SIDE * T_SIDE;
    sns_tank(r + 117, me);
    sns_tank(r + 132, en);
    Grid g;
    Nav nv;
    nv.ver = 0;
    nav_reset(w, g, nv, nullptr);
    nv.gx = r[147]; nv.gy = r[148]; nv.now = 0;
    float in[NIN], rules[3];
    nav_refresh(me, w, &nv);
    sense(me, en, w, in, &nv);
    scripted(me, en, YARDSTICK, w, rules);
#if ERRAND
    errand(me, en, w, nv, rules);
#endif
    in[32] = rules[0]; in[33] = rules[1]; in[34] = rules[2];
    for (int i = 0; i < NIN; i++) ys[(size_t)k * NIN + i] = in[i];
}

static int run_parity_senses(const std::string& fx, const std::string& outp) {
    FILE* f = fopen(fx.c_str(), "rb");
    if (!f) { perror(fx.c_str()); return 1; }
    char mg[8];
    uint32_t hd[3];
    bool v2 = false;
    if (fread(mg, 1, 8, f) != 8 || fread(hd, 4, 3, f) != 3 || (memcmp(mg, "TCSNS1\0\0", 8) != 0 && !(v2 = memcmp(mg, "TCSNS2\0\0", 8) == 0)) || hd[1] != SNS_REC || hd[2] != NIN) {
        fprintf(stderr, "%s: not a senses fixture for this build (%d floats a situation, %d inputs)\n", fx.c_str(), SNS_REC, NIN);
        fclose(f);
        return 1;
    }
    int n = (int)hd[0];
    std::vector<float> xs((size_t)n * SNS_REC), ys((size_t)n * NIN);
    bool ok = fread(xs.data(), 4, xs.size(), f) == xs.size();
    // TCSNS2: then each situation's ground, 64 x 64 of treadcore's Terrain numbers (zeros where it has none).
    std::vector<unsigned char> terr;
    std::vector<tile_t> enc;
    if (ok && v2) {
        terr.resize((size_t)n * T_SIDE * T_SIDE);
        enc.resize(terr.size());
        ok = fread(terr.data(), 1, terr.size(), f) == terr.size();
        for (int k = 0; ok && k < n; k++) encode_ground(&terr[(size_t)k * T_SIDE * T_SIDE], &enc[(size_t)k * T_SIDE * T_SIDE]);
    }
    fclose(f);
    if (!ok) { fprintf(stderr, "%s: short\n", fx.c_str()); return 1; }
    float *d_x, *d_y;
    tile_t* d_g = nullptr;
    CK(cudaMalloc(&d_x, xs.size() * 4)); CK(cudaMalloc(&d_y, ys.size() * 4));
    CK(cudaMemcpy(d_x, xs.data(), xs.size() * 4, cudaMemcpyHostToDevice));
    if (v2) { CK(cudaMalloc(&d_g, enc.size() * sizeof(tile_t))); CK(cudaMemcpy(d_g, enc.data(), enc.size() * sizeof(tile_t), cudaMemcpyHostToDevice)); }
    parity_senses<<<(n + 63) / 64, 64>>>(d_x, d_y, n, d_g);
    CK(cudaGetLastError());
    CK(cudaDeviceSynchronize());
    CK(cudaMemcpy(ys.data(), d_y, ys.size() * 4, cudaMemcpyDeviceToHost));
    FILE* o = fopen(outp.c_str(), "wb");
    if (!o) { perror(outp.c_str()); return 1; }
    uint32_t oh[2] = {(uint32_t)n, (uint32_t)NIN};
    fwrite("TCSNO1\0\0", 1, 8, o);
    fwrite(oh, 4, 2, o);
    fwrite(ys.data(), 4, ys.size(), o);
    fclose(o);
    printf("# parity-senses: %d situations through nav_refresh, sense, scripted and errand%s -> %s\n", n, v2 ? " (TCSNS2: with the ground)" : "", outp.c_str());
    cudaFree(d_x); cudaFree(d_y);
    if (d_g) cudaFree(d_g);
    return 0;
}

// ---- THE SENSES AS THE NET SEES THEM IN TRAINING (--sense-log OUT --champions C.bin) ----------------------------------
// The world gap's arena half: the champion plays --trace-duels duels as play() lays them out (lay_out, training's own
// arena), its opponent with chance --spar a sparring partner of drawn skill and style as play() draws one, else the
// champion itself standing in for the hall of fame; every SENSE_EVERY-th step the NIN numbers decide handed the
// learner's net are kept. Duels only: training's task warps (--task-p) are not played here. The file: magic TCSLG1, NIN,
// the rows, then NIN floats a row.
#define SENSE_EVERY 10
__global__ void sense_log_play(const float* __restrict__ champ, int duels, int steps, float spar, uint32_t seed, float* rec, int* nrec, int cap) {
    extern __shared__ float sm[];
    for (int i = threadIdx.x; i < NW; i += blockDim.x) sm[i] = champ[i];
    __syncthreads();
    int d = blockIdx.x * blockDim.x + threadIdx.x;
    if (d >= duels) return;
    Rng br{mix(mix(seed, 0x51u), (uint32_t)d)};
    Skill skill = YARDSTICK;
    bool net_opp = true;
    if (br.u() < spar) {
        skill = Skill{br.in(0.05f, 0.6f), br.in(SPAR_NEAR, SPAR_FAR), 0};
        skill.style = min((int)(br.u() * STYLES), STYLES - 1);
        net_opp = false;
    }
    Rng r{mix(mix(seed, 0x52u), (uint32_t)d + 1u)};
    Arena w;
    Tank A, B;
    // The ground as play() lays it: a window a warp, turned duel by duel.
    Rng wr{mix(mix(seed ^ 0x3d1c0000u, 0x53u), (uint32_t)(d >> 5) + 1u)};
    int win = (int)(wr.u() * 1048576.0f);
    lay_out(w, A, B, r, win, hash32(wr.s + (uint32_t)d) & 7u);
    float in[NIN], actA[NOUT], actB[NOUT];
    Grid grid;
    Nav navA, navB;
    navA.ver = navB.ver = 0;
    int m = 0;
    float hsum = A.hp + B.hp;
    int still = 0;
    for (int t = 0; t < steps; t++) {
        if (A.hp <= 0.0f || B.hp <= 0.0f) break;
        // A fallen wall is routed round anew at most every FALL_ROUTE steps (2 s): a reset rebuilds the whole grid, and
        // one at every fall made training 16% slower; the rays and the hull see a fall at once.
        if (t == 0 || (w.changed && t % FALL_ROUTE == 0)) { nav_reset(w, grid, navA, &navB); w.changed = 0; }
        navA.gx = B.x; navA.gy = B.y; navA.now = t;
        navB.gx = A.x; navB.gy = A.y; navB.now = t;
        decide(sm, A, B, w, in, actA, &navA);
        if (t % SENSE_EVERY == 0 && m < cap) {
            for (int i = 0; i < NIN; i++) rec[((size_t)d * cap + m) * NIN + i] = in[i];
            m++;
        }
        if (net_opp) decide(sm, B, A, w, in, actB, &navB);
        else {
            scripted(B, A, skill, w, actB);
#if defined(NAV) && defined(FOREST)
            spar_route(B, w, &navB, skill, actB);
#endif
        }
        lob(A, B, w, r);
        lob(B, A, w, r);
        drive(A, actA, w);
        drive(B, actB, w);
        fly_world(A, B, w);
        fly_world(B, A, w);
        land(A, B, w);
        land(B, A, w);
        guns(w, A, B);
        takeover(w, A, B);
        take_crates(w, A, B);
        if (stall_steps(w, A, B, hsum, still)) break;
    }
    nrec[d] = m;
}

static bool read_champion(const std::string& path, std::vector<float>& w, std::string* note);
static int run_sense_log(const std::string& outp, const std::string& champ, int duels, int steps, float spar, uint32_t seed) {
    std::vector<float> wt;
    std::string note;
    if (!read_champion(champ, wt, &note)) { fprintf(stderr, "%s: not a champion this build reads\n", champ.c_str()); return 1; }
    int cap = steps / SENSE_EVERY + 1;
    float *d_w, *d_r;
    int* d_n;
    CK(cudaMalloc(&d_w, (size_t)NW * 4));
    CK(cudaMalloc(&d_r, (size_t)duels * cap * NIN * 4));
    CK(cudaMalloc(&d_n, (size_t)duels * 4));
    CK(cudaMemcpy(d_w, wt.data(), (size_t)NW * 4, cudaMemcpyHostToDevice));
    sense_log_play<<<(duels + 63) / 64, 64, (size_t)NW * 4>>>(d_w, duels, steps, spar, seed, d_r, d_n, cap);
    CK(cudaGetLastError());
    CK(cudaDeviceSynchronize());
    std::vector<float> rec((size_t)duels * cap * NIN);
    std::vector<int> n(duels);
    CK(cudaMemcpy(rec.data(), d_r, rec.size() * 4, cudaMemcpyDeviceToHost));
    CK(cudaMemcpy(n.data(), d_n, n.size() * 4, cudaMemcpyDeviceToHost));
    uint32_t rows = 0;
    int full = 0;
    for (int d = 0; d < duels; d++) { rows += (uint32_t)n[d]; full += n[d] >= steps / SENSE_EVERY; }
    printf("# sense-log: a duel lasted %.0f steps on average; %d of %d ran to the last step (%d)\n", rows * (double)SENSE_EVERY / duels, full, duels, steps);
    FILE* o = fopen(outp.c_str(), "wb");
    if (!o) { perror(outp.c_str()); return 1; }
    uint32_t oh[2] = {(uint32_t)NIN, rows};
    fwrite("TCSLG1\0\0", 1, 8, o);
    fwrite(oh, 4, 2, o);
    for (int d = 0; d < duels; d++) fwrite(&rec[(size_t)d * cap * NIN], 4, (size_t)n[d] * NIN, o);
    fclose(o);
    printf("# sense-log: %s%s%s, %d duels of %d steps (spar %.2f, else itself), %u rows of %d senses -> %s\n", champ.c_str(),
           note.empty() ? "" : ", ", note.c_str(), duels, steps, spar, rows, NIN, outp.c_str());
    cudaFree(d_w); cudaFree(d_r); cudaFree(d_n);
    return 0;
}
#endif

// ---- one generation's play ----------------------------------------------------------

struct Totals {
    unsigned long long steps; // tank-steps actually played (both tanks)
    unsigned long long opened, decided; // the learner's steps where the net had its say, of its steps
    unsigned int wins, losses, draws;
    unsigned int tasks, tasks_passed;  // training's task runs, and those that passed
#ifdef WORLD
    // The learner's: pillbox shots that struck it, pillboxes it destroyed,
    // shells it fired, and of those the ones that struck a tank or a pillbox.
    unsigned long long pill_struck, pill_killed, shots, hits;
#endif
};

// Block b plays individual b / reps (reps blocks to an individual, for the
// yardstick) for blockDim.x duels. opp_mode 0, training: with chance
// `spar` a sparring partner of drawn skill, with chance `lad` a milestone
// of the ladder, else an opponent from the hall of fame, half the time one
// of the newest 16. 1: the yardstick. 2: the ladder's milestone `rung`.
__global__ void __launch_bounds__(256, MINB) play(const float* __restrict__ pop, const float* __restrict__ hall, int hall_n, int hall_cap, int hall_next,
                     const float* __restrict__ ladder, int ladder_n, float lad, int rung, float drawv,
                     int reps, int opp_mode, float spar, int steps, uint32_t seed, int gen, float* fitness, Totals* tot,
                     const Scen* __restrict__ tasks, int ntasks, float task_p) {
    extern __shared__ float sm[];
    float* wA = sm;
#if ATTEND
    const float* wB = nullptr;                 // the opponent, read where it lies (global memory, the read-only cache)
#else
    float* wB = sm + NW;
#endif
    __shared__ float score;
    __shared__ unsigned int sw, sl, sd;
#ifdef WORLD
    __shared__ unsigned int s_ps, s_pk, s_sh, s_hi;
#endif
    int ind = blockIdx.x / reps;
    Rng br{mix(mix(seed, gen), blockIdx.x)};
    Skill skill = YARDSTICK;
    const float* opp = nullptr;
    if (opp_mode == 0) {
        float u = br.u();
        if (u < spar) {
            skill = Skill{br.in(0.05f, 0.6f), br.in(SPAR_NEAR, SPAR_FAR), 0};
#ifdef WORLD
            skill.style = min((int)(br.u() * STYLES), STYLES - 1);
#endif
        }
        else if (u < spar + lad && ladder_n > 0) opp = ladder + (size_t)min((int)(br.u() * ladder_n), ladder_n - 1) * NW;
        else {
            bool recent = br.u() < 0.5f;
            int k = (int)(br.u() * (recent ? min(hall_n, 16) : hall_n));
            opp = hall + (size_t)(recent ? (hall_next - 1 - k + hall_cap) % hall_cap : k) * NW;
        }
    } else if (opp_mode == 2) opp = ladder + (size_t)rung * NW;
    bool net_opp = opp != nullptr;
#if ATTEND
    wB = opp;
    for (int i = threadIdx.x; i < NW; i += blockDim.x) wA[i] = pop[(size_t)ind * NW + i];
#else
    for (int i = threadIdx.x; i < NW; i += blockDim.x) {
        wA[i] = pop[(size_t)ind * NW + i];
        if (net_opp) wB[i] = opp[i];
    }
#endif
    if (threadIdx.x == 0) { score = 0; sw = sl = sd = 0; }
#ifdef WORLD
    if (threadIdx.x == 0) { s_ps = s_pk = s_sh = s_hi = 0; }
#endif
    __syncthreads();

    Rng r{mix(mix(mix(seed, gen), blockIdx.x), threadIdx.x + 1)};
    Arena w;
    Tank A, B;
    // THE GROUND: a window for each warp, the same for every individual of the generation (their fitnesses compare like
    // with like, as the tasks' do, and a warp reads one window's 4 KB), turned one of eight ways duel by duel.
    Rng wr{mix(mix(seed ^ 0x3d1c0000u, gen), (uint32_t)(threadIdx.x >> 5) + 1u)};
    int win = (int)(wr.u() * 1048576.0f);
    lay_out(w, A, B, r, win, hash32(wr.s + threadIdx.x) & 7u);
    // A TASK IN PLACE OF A DUEL (Paul, 6 November: "more training aspects ... More tests can be added"):
    // with chance task_p, in training only, this thread plays one of the gauntlet's families -- a maze,
    // a pillbox to take, a base to hold, the trees -- on dice of training's own (never the gauntlet's
    // seed, so the gauntlet's runs stay unseen), paid by scen_fitness. The champion is then chosen on
    // the decisions the gauntlet will ask, not only on duels.
    bool task = false;
#ifdef WORLD
    // WHOLE WARPS, AND THE SAME TASKS FOR EVERY INDIVIDUAL: the first task_p of a block's warps play
    // tasks (with 128 duels and 0.25, one warp of 32), each warp the task the generation's dice give it,
    // the same for every individual of the generation, so their fitnesses compare like with like and no
    // warp waits on a 150-second maze for one thread. The tasks rotate with the generations.
    int warps = blockDim.x >> 5, task_warps = (int)(task_p * warps + 0.5f), wi = threadIdx.x >> 5;
    if (opp_mode == 0 && ntasks > 0 && wi < task_warps) {
        task = true;
        Rng tr{mix(mix(seed ^ 0x7a5c0000u, gen), (uint32_t)wi)};
        const Scen& sc = tasks[min((int)(tr.u() * ntasks), ntasks - 1)];
        Tank T[2];
        ScenRun run;
        scen_setup(sc, r, w, T, run);
        float tin[NIN], ta[NOUT], tb[NOUT];
        int st = (int)(sc.seconds / DT + 0.5f), t = 0;
        float g1 = -1.0f;
#ifdef NAV
        Grid tg;
        Nav tn;
#endif
        for (; t < st && T[0].hp > 0.0f; t++) {
#ifdef NAV
            scen_nav(sc, w, T, tg, tn, t, run);
            if (run.g0 < 0.0f) run.g0 = geo_of(tn, T[0].x, T[0].y);
            scen_step(sc, wA, w, T, tin, ta, tb, run, t, &tn);
#else
            scen_step(sc, wA, w, T, tin, ta, tb, run, t);
#endif
            if (sc.early && t % 5 == 4 && (camp_over(sc, run) || scen_judge(sc, w, T, run))) break;
        }
#ifdef NAV
        nav_fresh(tn);
        g1 = geo_of(tn, T[0].x, T[0].y);
#endif
        bool ok = scen_judge(sc, w, T, run);
        atomicAdd(&score, scen_fitness(sc, w, T, run, ok, g1));
        atomicAdd(&tot->steps, (unsigned long long)(2 * t));
        atomicAdd(&tot->tasks, 1u);
        if (ok) atomicAdd(&tot->tasks_passed, 1u);
    }
#endif
    if (!task) {

    float in[NIN], actA[NOUT], actB[NOUT];
    const float hp0 = A.hp;
#ifdef WORLD
    const float shells0 = A.shells;        // the shells it began with (the game's moment: not always a full gun)
#endif
    float aim = 0;
    unsigned int opened = 0;
#ifdef WORLD
    unsigned int a_hit_tank = 0, a_hit_box = 0, a_killed = 0, a_struck = 0;
    float a_lobbed = 0.0f;                 // the armour the learner's lobs took from the enemy
    unsigned int a_lob_hits = 0;           // and the lobs that took any
#endif
#ifdef FOREST
    unsigned int a_took = 0;
    float held_s = 0.0f;
    float a_crate = 0.0f;                  // the shells the learner took from crates
    float hsum = A.hp + B.hp;              // STALL: the armour both had last step, and the steps nothing has changed
    int still = 0;
#endif
    int t = 0;
#ifdef NAV
    Grid grid;
    Nav navA, navB;
    navA.ver = navB.ver = 0;
#endif
    for (; t < steps; t++) {
        if (A.hp <= 0.0f || B.hp <= 0.0f) break;
#ifdef NAV
        // A fallen wall is routed round anew at most every FALL_ROUTE steps (2 s): a reset rebuilds the whole grid, and
        // one at every fall made training 16% slower; the rays and the hull see a fall at once.
        if (t == 0 || (w.changed && t % FALL_ROUTE == 0)) { nav_reset(w, grid, navA, &navB); w.changed = 0; }
        navA.gx = B.x; navA.gy = B.y; navA.now = t;
        navB.gx = A.x; navB.gy = A.y; navB.now = t;
        opened += decide(wA, A, B, w, in, actA, &navA);
#else
        opened += decide(wA, A, B, w, in, actA);
#endif
        aim += in[29] > 0.0f ? in[29] * (in[28] * in[28] < 0.01f ? 1.0f : 0.2f) : 0.0f;
#ifdef NAV
        if (net_opp) decide(wB, B, A, w, in, actB, &navB);
#else
        if (net_opp) decide(wB, B, A, w, in, actB);
#endif
        else {
            scripted(B, A, skill, w, actB);
#if defined(NAV) && defined(FOREST)
            spar_route(B, w, &navB, skill, actB);
#endif
        }
#ifdef WORLD
        lob(A, B, w, r);
        lob(B, A, w, r);
#endif
        drive(A, actA, w);
        drive(B, actB, w);
#ifdef WORLD
        int fa = fly_world(A, B, w);
        fly_world(B, A, w);
        { float l_ = land(A, B, w); a_lobbed += l_; a_lob_hits += l_ > 0.0f; }
        land(B, A, w);
        if (fa == 1) a_hit_tank++;
        if (fa >= 2) a_hit_box++;
        if (fa == 3) a_killed++;
        a_struck += guns(w, A, B);
#ifdef FOREST
        a_took += takeover(w, A, B);
        held_s += held_by(w, A) * DT;
        a_crate += take_crates(w, A, B);
        if (stall_steps(w, A, B, hsum, still)) { t++; break; }
#endif
#else
        fly(A, B, w);
        fly(B, A, w);
#endif
    }
#ifdef WORLD
    // In hits, as before: what the learner's own shells did to the enemy (a
    // pillbox's work on it is not the learner's), and all it lost, the
    // pillboxes' included.
    // Under the start's moment the learner may begin hurt: what it lost is from the armour it began with.
    float dealt = (float)a_hit_tank + a_lobbed / DAMAGE, taken = (hp0 - fmaxf(A.hp, 0.0f)) / DAMAGE;
#else
    float dealt = HP - fmaxf(B.hp, 0.0f), taken = HP - fmaxf(A.hp, 0.0f);
#endif
    bool won = B.hp <= 0.0f && A.hp > 0.0f, lost = A.hp <= 0.0f && B.hp > 0.0f;
    // A draw is worth `drawv` (--draw): at 0 a net that waits for an
    // attacker loses nothing by never finishing a duel, and two such nets
    // drew all 2,048 duels of the first exam (28 October); below 0 it pays
    // to finish the fight.
    bool drew = !won && !lost;
    float f = dealt - taken + (won ? 2.0f : 0.0f) - (lost ? 2.0f : 0.0f) + (drew ? drawv : 0.0f) + 0.5f * aim / steps;
#ifdef FOREST
    // The game's score of the duel, in kills: the kill, each pillbox taken, each held ten seconds.
    f += SCORE_KILL_W * (B.hp <= 0.0f ? 1.0f : 0.0f) + SCORE_CAPTURE_W * a_took + SCORE_HOLD_W * (held_s / HOLD_EVERY_S);
    // A crate's shells, each paid (--crate-pay): the reward Paul asked for, seen by both tanks, taken by the nearer.
    f += g_crate_pay * a_crate;
#endif
    atomicAdd(&score, f);
    if (won) atomicAdd(&sw, 1u); else if (lost) atomicAdd(&sl, 1u); else atomicAdd(&sd, 1u);
    atomicAdd(&tot->steps, (unsigned long long)(2 * t));
    atomicAdd(&tot->opened, (unsigned long long)opened);
    atomicAdd(&tot->decided, (unsigned long long)t);
#ifdef WORLD
    atomicAdd(&s_ps, a_struck);
    atomicAdd(&s_pk, a_killed);
    atomicAdd(&s_sh, (unsigned int)(shells0 - A.shells + 0.5f));
    atomicAdd(&s_hi, a_hit_tank + a_hit_box + a_lob_hits);
#endif
    }
    __syncthreads();
    if (threadIdx.x == 0) {
        atomicAdd(&fitness[ind], score / (blockDim.x * reps));
        atomicAdd(&tot->wins, sw); atomicAdd(&tot->losses, sl); atomicAdd(&tot->draws, sd);
#ifdef WORLD
        atomicAdd(&tot->pill_struck, (unsigned long long)s_ps);
        atomicAdd(&tot->pill_killed, (unsigned long long)s_pk);
        atomicAdd(&tot->shots, (unsigned long long)s_sh);
        atomicAdd(&tot->hits, (unsigned long long)s_hi);
#endif
    }
}

#ifdef WORLD
// ---- the trace: one champion's duels, every step of every one -----------------------------
//
// Paul, 4 November: "a montage of kill shots and pillbox fights ... watch the
// multitudes of permutations in the same world such that the camera following
// the best winning tank as it grows via generations ... All the other
// permutations are ghosts." --trace plays each champion named, a block of
// --trace-duels duels, IN ONE ARENA FROM ONE START: the pillars, the pillboxes
// and both tanks' places drawn once from --trace-seed. The dice choose each
// duel's opponent as training's do, a sparring partner of drawn skill or a
// milestone, and the dice are the duel's index, not the champion's: duel d is
// the same contest in every chapter, so a montage compares like with like.
// Nothing here is training's: play() is untouched, and the arena is lay_out(),
// training's own. Each step of each duel is TREC floats: both tanks (x, y,
// heading, armour, shell x, shell y, shell life), the pillboxes' health, what
// each tank's shell did that step (fly_world's 0 to 3), and how many pillbox
// shots struck each tank. Version 2 (Paul, 4 November: "show all the inputs,
// transform and output ... the activation of the circuits"): each step also
// TNET floats of the champion's mind, the NIN numbers its net read and the
// NOUT it drove with, so the film can draw the net thinking; the hidden
// layers are recomputed from its weights, the forward pass being exact.
// Version 4 (orrery, 3 December, the endless files): 40 floats a step, the first 22 as before, then the pillboxes'
// x and y (they rise elsewhere), the crates lying (x, y, shells, three of them) and the endless takes so far.
#define TREC 40
#define TNET (NIN + NOUT)
// The arena as the trace writes it: pillars' x, y, r, pillboxes' x, y, and under FOREST the groves' x, y,
// r. A forest trace is version 3, and says how many groves after the net's shape.
#ifdef FOREST
#define ARENA_REC (3 * PILLARS + 2 * PILLBOXES + 3 * GROVES + 4 * WALLS)
#define TRACE_VERSION 3
#else
#define ARENA_REC (3 * PILLARS + 2 * PILLBOXES)
#define TRACE_VERSION 2
#endif
//
// THE SPREAD (Paul, 5 November: "can you show more ghosts in the movie"). One start and eleven kinds of
// opponent made 128 duels only eight to twelve games: the nets are deterministic, and a duel with the
// same opponent from the same place played out the same, so the film's ghosts stood on one another.
// --trace-spread S moves each duel's two tanks up to S tiles from the start and turns them up to a fifth
// of a turn, by dice that are the duel's index (a stream apart from the opponent's, so duel d keeps its
// opponent): the arena, the pillars and the pillboxes are one world still, duel d is still the same
// contest in every chapter, and the permutations are permutations. A moved tank is kept off the pillars
// as place() keeps it, and inside its own starting band; 0 is the one start of before.
__global__ void __launch_bounds__(256, 1) trace_play(const float* __restrict__ champ, const float* __restrict__ opps, int n_opps, int steps,
                                                     uint32_t seed, float drawv, float spread, float* rec, int* outcome, int* lasted, float* fit,
                                                     int* opp_of, float* arena_out, float* mind) {
    int d = threadIdx.x;
    Rng r{mix(seed, 0x7a11u)};
    Arena w;
    Tank A, B;
    lay_out(w, A, B, r);
    Rng dice{mix(seed, (uint32_t)d + 1u)};
    Skill skill = YARDSTICK;
    const float* opp = nullptr;
    int oi = -1;
    if (n_opps < 0) { oi = -1; }     // --trace-yardstick: the yardstick (skill as set above, style 0, the script)
    else if (dice.u() >= 0.5f && n_opps > 0) { oi = min((int)(dice.u() * n_opps), n_opps - 1); opp = opps + (size_t)oi * NW; }
    else {
        skill = Skill{dice.in(0.05f, 0.6f), dice.in(SPAR_NEAR, SPAR_FAR), 0};
        skill.style = min((int)(dice.u() * STYLES), STYLES - 1);
        oi = -1 - skill.style;
    }
    opp_of[d] = oi;
    if (spread > 0.0f) {
        Rng jit{mix(seed, 0x51ed0000u + (uint32_t)d)};
        Tank* ts[2] = {&A, &B};
        const float band[2][2] = {{3.0f, 14.0f}, {50.0f, 61.0f}};
        for (int i = 0; i < 2; i++) {
            Tank& t = *ts[i];
            float x = fminf(fmaxf(t.x + jit.in(-spread, spread), band[i][0]), band[i][1]);
            float y = fminf(fmaxf(t.y + jit.in(-spread, spread), 4.0f), ARENA - 4.0f);
            bool ok = true;
            for (int p = 0; p < PILLARS; p++) {
                float dx = x - w.px[p], dy = y - w.py[p];
                if (dx * dx + dy * dy < (w.pr[p] + 2.0f) * (w.pr[p] + 2.0f)) ok = false;
            }
            if (ok) { t.x = x; t.y = y; }
            t.a += jit.in(-1.25f, 1.25f);
        }
    }
    if (d == 0) {
        for (int p = 0; p < PILLARS; p++) { arena_out[p] = w.px[p]; arena_out[PILLARS + p] = w.py[p]; arena_out[2 * PILLARS + p] = w.pr[p]; }
        for (int k = 0; k < PILLBOXES; k++) { arena_out[3 * PILLARS + k] = w.bx[k]; arena_out[3 * PILLARS + PILLBOXES + k] = w.by[k]; }
#ifdef FOREST
        for (int g = 0; g < GROVES; g++) {
            arena_out[3 * PILLARS + 2 * PILLBOXES + g] = w.gx[g];
            arena_out[3 * PILLARS + 2 * PILLBOXES + GROVES + g] = w.gy[g];
            arena_out[3 * PILLARS + 2 * PILLBOXES + 2 * GROVES + g] = w.gr[g];
        }
        // The walls, x0 y0 x1 y1 each; one not laid is x0 > x1.
        for (int b = 0; b < WALLS; b++) {
            float* o = arena_out + 3 * PILLARS + 2 * PILLBOXES + 3 * GROVES + 4 * b;
            o[0] = w.wx0[b]; o[1] = w.wy0[b]; o[2] = w.wx1[b]; o[3] = w.wy1[b];
        }
#endif
    }
    float in[NIN], actA[NOUT], actB[NOUT];
    float aim = 0;
    unsigned int hit_tank = 0;
    float* out = rec + (size_t)d * steps * TREC;
    float* thought = mind + (size_t)d * steps * TNET;
    int t = 0;
#ifdef NAV
    Grid grid;
    Nav navA, navB;
    navA.ver = navB.ver = 0;
#endif
    for (; t < steps; t++) {
        if (A.hp <= 0.0f || B.hp <= 0.0f) break;
#ifdef NAV
        // A fallen wall is routed round anew at most every FALL_ROUTE steps (2 s): a reset rebuilds the whole grid, and
        // one at every fall made training 16% slower; the rays and the hull see a fall at once.
        if (t == 0 || (w.changed && t % FALL_ROUTE == 0)) { nav_reset(w, grid, navA, &navB); w.changed = 0; }
        navA.gx = B.x; navA.gy = B.y; navA.now = t;
        navB.gx = A.x; navB.gy = A.y; navB.now = t;
        decide(champ, A, B, w, in, actA, &navA);
#else
        decide(champ, A, B, w, in, actA);
#endif
        aim += in[29] > 0.0f ? in[29] * (in[28] * in[28] < 0.01f ? 1.0f : 0.2f) : 0.0f;
        // The mind before the opponent's turn reuses `in`.
        float* m = thought + (size_t)t * TNET;
        for (int i = 0; i < NIN; i++) m[i] = in[i];
        for (int k = 0; k < NOUT; k++) m[NIN + k] = actA[k];
#ifdef NAV
        if (opp) decide(opp, B, A, w, in, actB, &navB);
#else
        if (opp) decide(opp, B, A, w, in, actB);
#endif
        else scripted(B, A, skill, w, actB);
        drive(A, actA, w);
        drive(B, actB, w);
        int fa = fly_world(A, B, w);
        int fb = fly_world(B, A, w);
        float bh = B.hp;
        int pa = guns(w, A, B);
#ifdef FOREST
        takeover(w, A, B);
#endif
        int pb = (int)((bh - B.hp) / PB_DAMAGE + 0.5f);
        if (fa == 1) hit_tank++;
        float* o = out + (size_t)t * TREC;
        o[0] = A.x; o[1] = A.y; o[2] = A.a; o[3] = A.hp; o[4] = A.sx; o[5] = A.sy; o[6] = A.slife;
        o[7] = B.x; o[8] = B.y; o[9] = B.a; o[10] = B.hp; o[11] = B.sx; o[12] = B.sy; o[13] = B.slife;
        for (int k = 0; k < PILLBOXES; k++) o[14 + k] = w.bhp[k];
        o[18] = (float)fa; o[19] = (float)fb; o[20] = (float)pa; o[21] = (float)pb;
        for (int k = 0; k < PILLBOXES && k < 4; k++) { o[22 + 2 * k] = w.bx[k]; o[23 + 2 * k] = w.by[k]; }
    }
    bool won = B.hp <= 0.0f && A.hp > 0.0f, lost = A.hp <= 0.0f && B.hp > 0.0f, drew = !won && !lost;
    float dealt = (float)hit_tank, taken = (HP - fmaxf(A.hp, 0.0f)) / DAMAGE;
    lasted[d] = t;
    outcome[d] = won ? 1 : lost ? -1 : 0;
    fit[d] = dealt - taken + (won ? 2.0f : 0.0f) - (lost ? 2.0f : 0.0f) + (drew ? drawv : 0.0f) + 0.5f * aim / steps;
}

// ---- the maze's film: a champion's runs of one gauntlet file, every step (6 November) ----------------
// `--trace OUT --trace-scen FILE --champions C`: --trace-duels runs of FILE, each its own dice (the run's
// index), written as --trace writes duels, so montage.py draws them: the arena, its walls and groves from
// the first run, every run a ghost and one followed.
__global__ void __launch_bounds__(256, 1) trace_scen_play(const float* __restrict__ champ, const Scen* __restrict__ scp, int steps, uint32_t seed,
                                                          float* rec, int* outcome, int* lasted, float* fit, int* opp_of, float* arena_out, float* mind) {
    int d = threadIdx.x;
    const Scen& sc = *scp;
    Rng r{mix(mix(seed, 0x6a17u), (uint32_t)d + 1u)};
    Arena w;
    Tank T[2];
    ScenRun run;
    scen_setup(sc, r, w, T, run);
    opp_of[d] = sc.brain[1] >= 0 ? -1 - sc.brain[1] : -1;
    if (d == 0) {
        for (int p = 0; p < PILLARS; p++) { arena_out[p] = w.px[p]; arena_out[PILLARS + p] = w.py[p]; arena_out[2 * PILLARS + p] = w.pr[p]; }
        // A camp's castle is written where it will rise (run.sx, sy), not where it waits off the arena.
        for (int k = 0; k < PILLBOXES; k++) {
            bool sleeping = w.bx[k] < -500.0f && run.sx[k] > -500.0f;
            arena_out[3 * PILLARS + k] = sleeping ? run.sx[k] : w.bx[k];
            arena_out[3 * PILLARS + PILLBOXES + k] = sleeping ? run.sy[k] : w.by[k];
        }
#ifdef FOREST
        for (int g = 0; g < GROVES; g++) {
            arena_out[3 * PILLARS + 2 * PILLBOXES + g] = w.gx[g];
            arena_out[3 * PILLARS + 2 * PILLBOXES + GROVES + g] = w.gy[g];
            arena_out[3 * PILLARS + 2 * PILLBOXES + 2 * GROVES + g] = w.gr[g];
        }
        for (int b = 0; b < WALLS; b++) {
            float* o = arena_out + 3 * PILLARS + 2 * PILLBOXES + 3 * GROVES + 4 * b;
            o[0] = w.wx0[b]; o[1] = w.wy0[b]; o[2] = w.wx1[b]; o[3] = w.wy1[b];
        }
#endif
    }
    float in[NIN], actA[NOUT], actB[NOUT];
    float* out = rec + (size_t)d * steps * TREC;
    float* thought = mind + (size_t)d * steps * TNET;
    int t = 0, st = min(steps, (int)(sc.seconds / DT + 0.5f));
#ifdef NAV
    Grid g;
    Nav nv;
    nv.ver = 0;
#endif
    for (; t < st && T[0].hp > 0.0f; t++) {
#ifdef NAV
        scen_nav(sc, w, T, g, nv, t, run);
        int code = scen_step(sc, champ, w, T, in, actA, actB, run, t, &nv);
#else
        int code = scen_step(sc, champ, w, T, in, actA, actB, run, t);
#endif
        float* m = thought + (size_t)t * TNET;
        for (int i = 0; i < NIN; i++) m[i] = in[i];
        for (int k = 0; k < NOUT; k++) m[NIN + k] = actA[k];
        float* o = out + (size_t)t * TREC;
        const Tank& A = T[0];
        const Tank& B = T[1];
        o[0] = A.x; o[1] = A.y; o[2] = A.a; o[3] = A.hp; o[4] = A.sx; o[5] = A.sy; o[6] = A.slife;
        o[7] = B.x; o[8] = B.y; o[9] = B.a; o[10] = B.hp; o[11] = B.sx; o[12] = B.sy; o[13] = B.slife;
        for (int k = 0; k < PILLBOXES; k++) o[14 + k] = w.bx[k] < -500.0f ? -999.0f : w.bhp[k];   // -999: a castle not yet risen
        o[18] = (float)(code & 3); o[19] = (float)((code >> 2) & 3); o[20] = (float)((code >> 4) & 3); o[21] = (float)run.stage + 0.001f * fminf(run.camp, 999.0f);   // the camp's stage and pay so far (orrery's trial films)
        for (int k = 0; k < PILLBOXES && k < 4; k++) { o[22 + 2 * k] = w.bx[k]; o[23 + 2 * k] = w.by[k]; }
        for (int k = 0; k < G_DROP; k++) { o[30 + 3 * k] = run.drop[k][0]; o[31 + 3 * k] = run.drop[k][1]; o[32 + 3 * k] = run.drop[k][2] + run.drop[k][3]; }
        o[39] = (float)run.ends;
        if (sc.early && t % 5 == 4 && (camp_over(sc, run) || scen_judge(sc, w, T, run))) { t++; break; }
    }
    bool ok = scen_judge(sc, w, T, run);
    lasted[d] = t;
    outcome[d] = ok ? 1 : -1;
    fit[d] = scen_fitness(sc, w, T, run, ok);
}

__global__ void __launch_bounds__(256, 1) gauntlet_play(const float* __restrict__ net, const Scen* __restrict__ scen, int runs, uint32_t seed,
                                                        unsigned int* passed, float* react, unsigned char* pass_of) {
    extern __shared__ float wsh[];
    for (int i = threadIdx.x; i < NW; i += blockDim.x) wsh[i] = net[i];
    __syncthreads();
    const Scen& sc = scen[blockIdx.x];
    for (int k = threadIdx.x; k < runs; k += blockDim.x) {
        Rng r{mix(mix(seed, 0x6a17u + blockIdx.x), (uint32_t)k + 1u)};
        Arena w;
        Tank T[2];
        ScenRun run;
        scen_setup(sc, r, w, T, run);
        float in[NIN], actA[NOUT], actB[NOUT];
        int steps = (int)(sc.seconds / DT + 0.5f);
#ifdef NAV
        Grid tg;
        Nav tn;
#endif
        for (int t = 0; t < steps && T[0].hp > 0.0f; t++) {
#ifdef NAV
            scen_nav(sc, w, T, tg, tn, t, run);
            scen_step(sc, wsh, w, T, in, actA, actB, run, t, &tn);
#else
            scen_step(sc, wsh, w, T, in, actA, actB, run, t);
#endif
            if (sc.early && t % 5 == 4 && (camp_over(sc, run) || scen_judge(sc, w, T, run))) break;
        }
        bool ok = scen_judge(sc, w, T, run);
        if (ok) atomicAdd(&passed[blockIdx.x], 1u);
        react[(size_t)blockIdx.x * runs + k] = run.when;
        pass_of[(size_t)blockIdx.x * runs + k] = ok ? 1 : 0;
    }
}
#endif

// ---- the next generation ----------------------------------------------------------------

// The parent of every child: the elite keep their place, the rest are drawn
// from the top quarter of the ranking.
__global__ void choose(const int* rank, int n, int elite, uint32_t seed, int gen, int* parent) {
    int c = blockIdx.x * blockDim.x + threadIdx.x;
    if (c >= n) return;
    if (c < elite) { parent[c] = rank[c]; return; }
    int top = max(n / 4, 1);
    parent[c] = rank[hash32(mix(mix(seed ^ 0x5bd1e995u, gen), c)) % top];
}

// Every weight of every child: its parent's, and for all but the elite a
// gaussian nudge. One thread a weight.
__global__ void breed(const float* __restrict__ pop, const int* parent, int n, int elite, float sigma, uint32_t seed, int gen, float* next) {
    size_t i = (size_t)blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= (size_t)n * NW) return;
    int c = (int)(i / NW), j = (int)(i % NW);
    float v = pop[(size_t)parent[c] * NW + j];
    if (c >= elite) v += sigma * gauss(mix(mix(mix(seed, gen), c), j));
#if ATTEND
    // THE HEADS' TEMPERATURES IN PAUL'S RANGE (D4, 4 December: "1 to 16, start 4"). A head's scores are its
    // temperature times a cosine: at 1 it attends almost evenly, at 16 almost only to its best token. Mutation moves
    // the gene as it moves every gene; the range holds it.
    if (j >= AT_T && j < AT_T + HEADS) v = fminf(fmaxf(v, ATTEND_T_MIN), ATTEND_T_MAX);
#endif
    next[i] = v;
}

__global__ void seed_pop(float* pop, size_t n, uint32_t seed) {
    size_t i = (size_t)blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
#ifdef HYBRID
    // Beginning at the rules: small corrections, and every gate shut (the last number
    // is the confidence's bias).
    pop[i] = (i % NW == NW - 1) ? -0.5f : 0.03f * gauss(mix(seed, (uint32_t)i));
#else
    pop[i] = 0.3f * gauss(mix(seed, (uint32_t)i));
#endif
}

// ---- the host: setup, the loop, the numbers ---------------------------------------------

struct Opt {
    int pop = 8192, eps = 256, steps = STEPS_DEFAULT, gens = 100, elite = 16, every = 5, cap = 4096, yard = 10, yard_eps = 4096;
    float sigma = 0.03f, spar = 0.5f, lad = 0.2f, draw = -1.0f;
    int exam_eps = 2048;
    uint32_t seed = 1;
    std::string out = "", save = "", load = "", exp = "", imp = "", mig = "", ladder = "", exam = "";
    std::string trace = "", champs = "", opps = "";
    int trace_duels = 64;
    uint32_t trace_seed = 7;
    float trace_spread = 0.0f;
    bool trace_yard = false;          // --trace-yardstick: every trace duel against the yardstick (orrery's gen_trial.py films)
    std::string gauntlet = "", gauntlet_out = "", gauntlet_ref = "", trace_scen = "";
    std::string parity_fx = "", parity_out = "";   // --parity-net FIXTURE OUT (one-net plan, U1)
    std::string parity_at = "", parity_at_out = ""; // --parity-attend FIXTURE OUT (ATTEND builds: orrery's attend.py)
    std::string parity_sns = "", parity_sns_out = ""; // --parity-senses FIXTURE OUT (NEAR builds: onenet_parity_senses.rs)
    std::string sense_log = "";                      // --sense-log OUT --champions C.bin (the world gap)
    std::string windows = "";                        // --windows PATH|none: the game's ground (FOREST builds)
    float stall = 10.0f;                             // --stall S: a duel on the ground where nothing changes for S s ends (0: never)
    int crates = 3;                                  // --crates N: crates a duel on the ground lays (0: none; at most CRATES)
    float crate_pay = 0.05f;                         // --crate-pay P: what the learner is paid a shell it takes from one
    int falls = 1;                                   // --falls 0: the ground's walls never fall to the mortar
    float far = 0.0f;                                // --far P: the share of duels on the ground begun far apart
    int gauntlet_runs = 256;
    std::string tasks = "";
    float task_p = 0.25f;
    uint32_t gauntlet_seed = 0x6a75u;
    bool bench = false;
};

static void usage() {
    fprintf(stderr,
            "crucible [--pop N] [--eps N] [--steps N] [--gens N] [--elite N] [--every K] [--cap N]\n"
            "         [--sigma S] [--spar P] [--seed N] [--yard K] [--out FILE.tsv] [--save FILE] [--load FILE] [--bench]\n"
            "         [--export CHAMP.bin] [--import A.bin,B.bin,...] [--ladder M1.bin,M2.bin,...] [--lad P]\n"
            "         [--exam FILE.tsv] [--exam-eps N] [--draw V]\n"
            "crucible --trace OUT.bin --champions C1.bin,C2.bin,... [--opponents M1.bin,...] [--trace-duels N] [--trace-seed S] [--trace-spread TILES]\n"
            "crucible --gauntlet DIR --champions C1.bin,... [--gauntlet-runs N] [--gauntlet-out FILE.tsv]\n"
            "crucible --parity-senses FIXTURE OUT (NEAR builds): onenet_parity_senses.rs's situations through the senses\n"
            "crucible ... --windows PATH|none (FOREST builds): the game's ground under every duel (default windows.bin here or\n"
            "    beside the binary, written by treadcore-brain's onenet_windows.rs); none: the arena of circles and boxes\n"
            "crucible ... --stall S (FOREST builds, on the ground): a duel where nothing changes for S s ends a draw (10; 0 never)\n"
            "crucible ... --crates N --crate-pay P --falls 0|1 (FOREST builds, on the ground): N crates a duel (3; at most 4), P a\n"
            "    shell taken (0.05), walls falling to the mortar's splash (1)\n"
            "crucible ... --far P (FOREST builds, on the ground): a share P of the duels begins with the enemy as far off as the\n"
            "    window allows, a journey first (0)\n"
            "crucible --sense-log OUT --champions C.bin [--trace-duels N] [--trace-seed S] [--steps N] [--spar P] (NEAR builds):\n"
            "    the senses the champion's net reads in training's duels, every tenth step\n"            "  --tasks DIR [--task-p P]: the first P of each individual's warps play one of DIR's files instead of duels,\n"
            "    on training's own dice, paid for passing, for the way it closed to its goal and for the score;\n"
            "  with training: --gauntlet DIR [--gauntlet-ref NEWEST.bin] [--gauntlet-out FILE.tsv] reads the final champion\n"
            "    (and the reference on the same runs) through every file of DIR, treadcore's gauntlet's words;\n"
            "  --export writes the last generation's champion (its weights, as floats);\n"
            "  --import puts other islands' champions into the hall of fame first;\n"
            "  --migrate puts champions into the population itself, in its last places, to be bred from if they score;\n"
            "  --ladder loads milestones (oldest first): opponents with chance --lad, and a yardstick;\n"
            "  --exam writes the final champion's score against each milestone and the yardstick;\n"
            "  --draw is a drawn duel's worth in training (a win is +2, a loss -2, besides damage).\n"
            "  A state or champion of a smaller net is widened into this one, every new weight zero.\n"
            "  --trace (WORLD builds) plays each champion's N duels in one arena from one start, the\n"
            "    dice choosing each duel's opponent, and writes every step of every duel (montage.py).\n");
    exit(2);
}

// ---- the net's shape, and widening ------------------------------------------------------
//
// A state or a champion says how many weights it holds; a v3 state also says
// its shape. The shapes this program builds: 32 in and 3 out (plain), 35 and
// 4 (HYBRID), 52 and 3 (WORLD), 55 and 4 (both), each at any H.

#if defined(WORLD) && defined(HYBRID)
#define KIND "world hybrid"
#elif defined(WORLD)
#define KIND "world"
#elif defined(HYBRID)
#define KIND "hybrid"
#else
#define KIND "plain"
#endif

struct Dims { int nin, h, nout; };
static const Dims HERE = {NIN, H, NOUT};
static long nw_of(Dims d) { return (long)d.nin * d.h + d.h + (long)d.h * d.h + d.h + (long)d.h * d.nout + d.nout; }
static bool same(Dims a, Dims b) { return a.nin == b.nin && a.h == b.h && a.nout == b.nout; }
static std::string shape(Dims d) {
    char b[48];
    snprintf(b, sizeof b, "%d-%d-%d-%d", d.nin, d.h, d.h, d.nout);
    return b;
}

// The shape of `nw` weights: this build's own first, then each kind at the
// H that fits. False when none does.
static bool dims_of(long nw, Dims* out) {
    if (nw == nw_of(HERE)) { *out = HERE; return true; }
    static const int kinds[7][2] = {{32, 3}, {35, 4}, {52, 3}, {55, 4}, {61, 5}, {64, 6}, {71, 6}};
    for (auto& k : kinds)
        for (int h = 1; h <= 512; h++) {
            Dims d = {k[0], h, k[1]};
            long n = nw_of(d);
            if (n == nw) { *out = d; return true; }
            if (n > nw) break;
        }
    return false;
}

// Where an input of shape `s` goes in this build: the first 32 stay, a
// hybrid's rules stay at 32..34, the world's twenty move to AT_WORLD.
// -1: it has nowhere to go (a hybrid's rules into a plain net, the world's
// senses into a net without them), and the widening is refused.
static int input_to(int i, Dims s) {
    if (i < 32) return i;
    bool s_rules = s.nin == 35 || s.nin == 55 || s.nin == 64 || s.nin == 71;
    if (s_rules && i < 35) return RULES_IN ? i : -1;
    int at = s_rules ? 35 : 32;
    int s_world = (s.nin == 52 || s.nin == 55 || s.nin == 61 || s.nin == 64 || s.nin == 71) ? 20 : 0;
    if (i < at + s_world) return WORLD_IN ? AT_WORLD + (i - at) : -1;
    // A maze net's route, arcs and memory (NAV), after the world's twenty; then a NEAR net's seven.
    int s_nav = s.nin >= 61 ? 7 + 2 : 0;
    if (i < at + s_world + s_nav) return NAV_IN ? AT_NAV + (i - at - s_world) : -1;
    return NEAR_IN ? AT_NEAR + (i - at - s_world - s_nav) : -1;
}

// One net of shape `s` into this build's layout, every new weight zero: a
// new input reaches nothing, a new hidden unit is tanh(0) = 0 and reaches
// nothing, so the old net's answers come out unchanged. A new output
// starts at 0, except a hybrid's confidence, which starts shut (-0.5, as
// seed_pop's): a plain net brought into a hybrid begins at the rules.
// Returns a sentence when it cannot be done, else null.
static const char* widen_mlp(const float* src, Dims s, float* dst) {
    if (s.nin > NIN || s.h > H || s.nout > NOUT) return "a larger net never shrinks into a smaller one: its weights would be lost";
    for (int i = 0; i < s.nin; i++)
        if (input_to(i, s) < 0) return "its inputs have no place in this net (a hybrid's rules, or the world's senses, would be dropped)";
    const float *sW1 = src, *sb1 = sW1 + s.nin * s.h, *sW2 = sb1 + s.h, *sb2 = sW2 + s.h * s.h, *sW3 = sb2 + s.h, *sb3 = sW3 + s.h * s.nout;
    float *W1 = dst, *b1 = W1 + NIN * H, *W2 = b1 + H, *b2 = W2 + H * H, *W3 = b2 + H, *b3 = W3 + H * NOUT;
    std::fill(dst, dst + NW_MLP, 0.0f);
    for (int j = 0; j < s.h; j++) {
        for (int i = 0; i < s.nin; i++) W1[j * NIN + input_to(i, s)] = sW1[j * s.nin + i];
        b1[j] = sb1[j];
        for (int i = 0; i < s.h; i++) W2[j * H + i] = sW2[j * s.h + i];
        b2[j] = sb2[j];
    }
    for (int k = 0; k < s.nout; k++) {
        for (int i = 0; i < s.h; i++) W3[k * H + i] = sW3[k * s.h + i];
        b3[k] = sb3[k];
    }
#ifdef HYBRID
    // The confidence is output 3 (the memory, when there is one, comes after it and starts at 0).
    if (s.nout < 4) b3[3] = -0.5f;
#endif
    return nullptr;
}

#if ATTEND
#ifndef ATTEND_T0
#define ATTEND_T0 4.0f                   // the heads' temperature at the start (Paul, 4 December, D4: start 4)
#endif
// Today's net (NW_MLP, this build's shape) as an ATTEND-plus: its first layer kept whole, the heads' columns zero, the
// rest copied; the attention's genes zero but the temperatures. With the heads' columns at zero the tail never reads
// the heads, so the net answers as it did, to the bit (orrery's attend_port.py; on the card, A5).
static void expand_att(const float* m, float* w) {
    std::fill(w, w + NW, 0.0f);
    for (int h = 0; h < HEADS; h++) w[AT_T + h] = ATTEND_T0;
    const float *mW1 = m, *mb1 = mW1 + NIN * H, *mW2 = mb1 + H, *mb2 = mW2 + H * H, *mW3 = mb2 + H, *mb3 = mW3 + H * NOUT;
    for (int j = 0; j < H; j++) {
        for (int i = 0; i < NIN; i++) w[AT_W1 + j * AT_IN + i] = mW1[j * NIN + i];
        w[AT_B1 + j] = mb1[j];
    }
    std::copy(mW2, mW2 + H * H, w + AT_W2);
    std::copy(mb2, mb2 + H, w + AT_B2);
    std::copy(mW3, mW3 + H * NOUT, w + AT_W3);
    std::copy(mb3, mb3 + NOUT, w + AT_B3);
}
#endif

// Any older net into this build's layout: widened (and, in an ATTEND build, expanded).
static const char* widen(const float* src, Dims s, float* dst) {
#if ATTEND
    std::vector<float> m(NW_MLP);
    if (const char* why = widen_mlp(src, s, m.data())) return why;
    expand_att(m.data(), dst);
    return nullptr;
#else
    return widen_mlp(src, s, dst);
#endif
}

// A champion's file (raw floats, no header), widened when it is of a
// smaller net. False, with the old sentence, when it is of no shape here.
// ONE WEIGHTS FILE FOR BOTH (orrery's docs/one-net-plan.md, U4): a champion may be treadcore-brain's TCNET2 --
// eight bytes of magic, four little-endian u32 (the spec's version, NIN, H, NOUT), then the weights in this file's
// order -- as well as the bare weights the islands have always written. The header's shape must be one of the
// kinds dims_of knows, and agree with the weights that follow; then the net is read, and widened, as a bare one.
static bool read_champion(const std::string& path, std::vector<float>& w, std::string* note) {
    FILE* f = fopen(path.c_str(), "rb");
    if (!f) return false;
    fseek(f, 0, SEEK_END);
    long bytes = ftell(f);
    fseek(f, 0, SEEK_SET);
    long skip = 0;
    Dims s = {0, 0, 0};
    if (bytes >= 24) {
        unsigned char hd[24];
        if (fread(hd, 1, 24, f) == 24 && memcmp(hd, "TCNET2\0\0", 8) == 0) {
            uint32_t sp, ni, hh, no;
            memcpy(&sp, hd + 8, 4); memcpy(&ni, hd + 12, 4); memcpy(&hh, hd + 16, 4); memcpy(&no, hd + 20, 4);
            Dims t = {(int)ni, (int)hh, (int)no};
#if ATTEND
            if (sp == 2 && (long)NW * 4 == bytes - 24 && same(t, HERE)) {
                std::vector<float> raw(NW);
                bool ok = fread(raw.data(), 4, NW, f) == (size_t)NW;
                fclose(f);
                if (ok) { w = raw; *note = "an ATTEND TCNET2 file"; }
                return ok;
            }
#endif
            if (nw_of(t) * 4 != bytes - 24) { fclose(f); return false; }
            skip = 24;
            s = t;
        }
        fseek(f, skip, SEEK_SET);
    }
    bytes -= skip;
#if ATTEND
    if (!skip && bytes == (long)NW * 4) {
        w.assign(NW, 0.0f);
        bool ok = fread(w.data(), 4, NW, f) == (size_t)NW;
        fclose(f);
        return ok;
    }
#endif
    if (bytes <= 0 || bytes % 4 || (!skip && !dims_of(bytes / 4, &s))) { fclose(f); return false; }
    std::vector<float> raw(bytes / 4);
    bool ok = fread(raw.data(), 4, raw.size(), f) == raw.size();
    fclose(f);
    if (!ok) return false;
    if (skip) *note = "a TCNET2 file";
    w.assign(NW, 0.0f);
    if (same(s, HERE) && raw.size() == (size_t)NW) { w = raw; return true; }
    if (widen(raw.data(), s, w.data())) return false;
    *note = "widened from " + shape(s) + " to " + shape(HERE);
    return true;
}

static std::vector<std::string> split(const std::string& s) {
    std::vector<std::string> v;
    for (size_t a = 0; a <= s.size();) {
        size_t b = s.find(',', a);
        if (b == std::string::npos) b = s.size();
        if (b > a) v.push_back(s.substr(a, b - a));
        a = b + 1;
    }
    return v;
}

#ifdef WORLD
// ---- the gauntlet's files ------------------------------------------------------------------------
//
// The words of treadcore's scenarios/gauntlet/*.toml, as much of TOML as they use: comments, `key =
// value` (a number, a "string", true or false, [a, b], or an inline { k = v, ... }), [table] and
// [[array of tables]]. A file this arena cannot play -- a key it does not know, or trees without a
// FOREST build -- is said and left out, never half played.
struct TomlT { std::string kind; std::map<std::string, std::string> kv; };

static std::string trim(const std::string& s) {
    size_t a = s.find_first_not_of(" \t\r\n"), b = s.find_last_not_of(" \t\r\n");
    return a == std::string::npos ? "" : s.substr(a, b - a + 1);
}
static std::string unq(const std::string& v) {
    std::string t = trim(v);
    return t.size() >= 2 && t.front() == '"' && t.back() == '"' ? t.substr(1, t.size() - 2) : t;
}
static std::vector<TomlT> toml_read(const std::string& path) {
    std::vector<TomlT> out(1);
    FILE* f = fopen(path.c_str(), "r");
    if (!f) return {};
    char buf[4096];
    while (fgets(buf, sizeof buf, f)) {
        std::string l = buf;
        bool q = false;
        for (size_t i = 0; i < l.size(); i++) {
            if (l[i] == '"') q = !q;
            if (l[i] == '#' && !q) { l = l.substr(0, i); break; }
        }
        l = trim(l);
        if (l.empty()) continue;
        if (l.rfind("[[", 0) == 0) { out.push_back({trim(l.substr(2, l.find("]]") - 2)), {}}); continue; }
        if (l[0] == '[') { out.push_back({trim(l.substr(1, l.find(']') - 1)), {}}); continue; }
        size_t e = l.find('=');
        if (e != std::string::npos) out.back().kv[trim(l.substr(0, e))] = trim(l.substr(e + 1));
    }
    fclose(f);
    return out;
}
static std::map<std::string, std::string> inline_table(const std::string& v) {
    std::map<std::string, std::string> m;
    std::string t = trim(v);
    if (t.size() < 2 || t.front() != '{') return m;
    t = t.substr(1, t.size() - 2);
    int depth = 0;
    size_t a = 0;
    for (size_t i = 0; i <= t.size(); i++) {
        if (i < t.size() && (t[i] == '[' || t[i] == '{')) depth++;
        if (i < t.size() && (t[i] == ']' || t[i] == '}')) depth--;
        if (i == t.size() || (t[i] == ',' && depth == 0)) {
            std::string kv = t.substr(a, i - a);
            size_t e = kv.find('=');
            if (e != std::string::npos) m[trim(kv.substr(0, e))] = trim(kv.substr(e + 1));
            a = i + 1;
        }
    }
    return m;
}
static bool pair_of(const std::string& v, float* xy) { return sscanf(trim(v).c_str(), "[%f , %f]", xy, xy + 1) == 2 || sscanf(trim(v).c_str(), "[%f,%f]", xy, xy + 1) == 2; }
// "centre", "seat:N", "pillbox:N" as a place: G_CENTRE, N, 10 + N.
static int place_of(const std::string& v) {
    std::string s = unq(v);
    if (s.rfind("seat:", 0) == 0) return atoi(s.c_str() + 5);
    if (s.rfind("pillbox:", 0) == 0) return 10 + atoi(s.c_str() + 8);
    return G_CENTRE;
}
static int style_of(const std::string& v) {
    std::string s = unq(v);
    if (s == "net") return G_NET;
    if (s == "idle") return G_IDLE;
    const char* names[] = {"script", "raider", "castle", "expander", "timid", "lurker"};
    for (int i = 0; i < 6; i++)
        if (s == names[i]) return i < STYLES ? i : -99;
    return -99;
}

struct GFile { std::string name, path, reaction; float floor; Scen sc; };

static bool gauntlet_file(const std::string& path, GFile& g, std::string* why) {
    std::vector<TomlT> t = toml_read(path);
    if (t.empty()) { *why = "unreadable"; return false; }
    Scen sc;
    memset(&sc, 0, sizeof sc);
    for (int i = 0; i < 2; i++) { sc.rel[i] = G_CENTRE; sc.head_to[i] = -1; sc.armor[i] = 1.0f; sc.brain[i] = G_IDLE; sc.head_any[i] = 1; sc.shells[i] = SHELLS; }
    sc.hits_min = sc.hits_on_max = sc.alive = sc.pb_dmg_max = sc.standing_max = sc.outscores = sc.win = -1;
    sc.armor_share = -1.0f;
    sc.hold_pb = -1;
    sc.en_near = G_CENTRE;
    sc.en_r = -1.0f;
    auto& top = t[0].kv;
    g.name = unq(top["name"]);
    g.reaction = top.count("reaction") ? unq(top["reaction"]) : "fire";
    g.floor = top.count("floor") ? (float)atof(top["floor"].c_str()) : 0.0f;
    sc.seconds = top.count("seconds") ? (float)atof(top["seconds"].c_str()) : 10.0f;
    sc.last_pay = top.count("last_chance") ? (float)atof(top["last_chance"].c_str()) : 0.0f;
    if (sc.last_pay < 0.0f || sc.last_pay > 1.0f) { *why = "last_chance is a share, 0 to 1"; return false; }
    sc.reaction = g.reaction == "move" ? 1 : 0;
    // The economy's prices: a pellet, an ore delivered; the expansion's step; the learner's own hold.
    sc.pel_pay = top.count("pellet") ? (float)atof(top["pellet"].c_str()) : 0.05f;
    sc.ore_pay = top.count("ore_pay") ? (float)atof(top["ore_pay"].c_str()) : 0.25f;
    sc.expand = top.count("expand") ? atoi(top["expand"].c_str()) : 0;
    sc.hold_pays = top.count("hold_pays") && unq(top["hold_pays"]) == "true";
    sc.vest = top.count("vest") ? (float)atof(top["vest"].c_str()) : 0.0f;
    sc.ammo_pay = top.count("ammo_pay") ? (float)atof(top["ammo_pay"].c_str()) : 0.0f;
    sc.smelt = top.count("smelt") && unq(top["smelt"]) == "true";
    sc.endless = top.count("endless") && unq(top["endless"]) == "true";
    sc.drops = top.count("drops") && unq(top["drops"]) == "true";
    sc.take_pay = top.count("take_pay") ? (float)atof(top["take_pay"].c_str()) : 2.0f;
    if (top.count("needs") && unq(top["needs"]) == "forest") {
#ifndef FOREST
        *why = "it needs the trees: a FOREST=1 build";
        return false;
#endif
    }
    for (size_t k = 1; k < t.size(); k++) {
        auto& kv = t[k].kv;
        const std::string& kind = t[k].kind;
        if (kind == "terrain") {
            // Grass is the open field crucible's arena already is; a wall is a box of the maze.
            std::string tk = unq(kv["kind"]);
            if (tk == "grass" || tk == "road" || tk.empty()) continue;
            if (tk == "forest") {
                // treadcore's rectangle of forest, here the grove of the same area at its middle.
#ifndef FOREST
                *why = "forest terrain: a FOREST=1 build";
                return false;
#endif
                float xs[2], ys[2];
                if (!pair_of(kv["x"], xs) || !pair_of(kv["y"], ys) || sc.ngr >= G_GROVES) { *why = "a forest without x and y, or too many"; return false; }
                int n = sc.ngr++;
                float w_ = fabsf(xs[1] - xs[0]) + 1.0f, h_ = fabsf(ys[1] - ys[0]) + 1.0f;
                sc.gr_near[n] = kv.count("near") ? place_of(kv["near"]) : 0;
                sc.gr_off[n][0] = 0.5f * (xs[0] + xs[1]); sc.gr_off[n][1] = 0.5f * (ys[0] + ys[1]);
                sc.gr_toward[n] = -1; sc.gr_away[n] = 0.0f;
                sc.gr_r[n] = sqrtf(w_ * h_ / 3.14159265f);
                continue;
            }
            if (tk != "wall") { *why = "terrain of kind " + tk + ": grass, road, forest and wall here"; return false; }
#ifndef FOREST
            *why = "walls: a FOREST=1 build";
            return false;
#endif
            if (sc.nwall >= 12) { *why = "more than 12 walls"; return false; }
            float xs[2], ys[2];
            if (!pair_of(kv["x"], xs) || !pair_of(kv["y"], ys)) { *why = "a wall without x = [a, b] and y = [c, d]"; return false; }
            int n = sc.nwall++;
            sc.w_near[n] = kv.count("near") ? place_of(kv["near"]) : G_CENTRE;
            sc.w_box[n][0] = std::min(xs[0], xs[1]); sc.w_box[n][1] = std::max(xs[0], xs[1]);
            sc.w_box[n][2] = std::min(ys[0], ys[1]); sc.w_box[n][3] = std::max(ys[0], ys[1]);
            // Every wall falls to two direct hits now, as treadcore's do (LR 154); `breakable = true`, which
            // B1 says, is read and kept, and changes nothing.
            sc.w_break[n] = kv.count("breakable") && unq(kv["breakable"]) == "true";
            continue;
        }
        if (kind == "tank") {
            int s = atoi(kv["seat"].c_str());
            if (s < 0 || s > 1) { *why = "a third seat: crucible's duels are two tanks"; return false; }
            if (kv.count("at")) sc.rel[s] = place_of(kv["at"]) >= 10 ? G_CENTRE : place_of(kv["at"]);
            if (kv.count("offset") && !pair_of(kv["offset"], sc.off[s])) { *why = "an offset not [x, y]"; return false; }
            sc.around[s] = kv.count("around") && unq(kv["around"]) == "true";
            if (kv.count("heading")) {
                std::string h = unq(kv["heading"]);
                if (h == "any") sc.head_any[s] = 1;
                else if (h.rfind("seat:", 0) == 0) { sc.head_any[s] = 0; sc.head_to[s] = atoi(h.c_str() + 5); }
                // treadcore's heading is degrees, 0 east and 90 south: so here, a file read by both.
                else { sc.head_any[s] = 0; sc.head[s] = (float)atof(h.c_str()) * 3.14159265f / 180.0f; }
            }
            if (kv.count("toward")) { int to = place_of(kv["toward"]); if (to >= 0 && to < 10) { sc.head_any[s] = 0; sc.head_to[s] = to; } }
            if (kv.count("armor")) sc.armor[s] = (float)atof(kv["armor"].c_str());
            if (kv.count("reload")) sc.reload[s] = (float)atof(kv["reload"].c_str());
            if (kv.count("shells")) sc.shells[s] = fminf(fmaxf((float)atof(kv["shells"].c_str()), 0.0f), SHELLS);
        } else if (kind == "pillbox" || kind == "grove") {
            bool pb = kind == "pillbox";
            int n = pb ? sc.npb : sc.ngr;
            if (n >= (pb ? std::min(G_PB, PILLBOXES) : G_GROVES)) { *why = "more " + kind + "es than the arena holds"; return false; }
#ifndef FOREST
            if (!pb) { *why = "a grove: the trees need a FOREST=1 build"; return false; }
#endif
            float off[2] = {0, 0};
            if (kv.count("offset")) pair_of(kv["offset"], off);
            int near = kv.count("near") ? place_of(kv["near"]) : G_CENTRE, toward = kv.count("toward") ? place_of(kv["toward"]) : -1;
            float away = kv.count("away") ? (float)atof(kv["away"].c_str()) : 0.0f;
            if (toward >= 10) { *why = "toward a pillbox"; return false; }
            if (pb) {
                sc.pb_near[n] = near; sc.pb_off[n][0] = off[0]; sc.pb_off[n][1] = off[1]; sc.pb_toward[n] = toward; sc.pb_away[n] = away;
                // treadcore's owner: 1 is the enemy's, firing only at the learner; none is neutral.
                sc.pb_own[n] = kv.count("owner") ? atoi(kv["owner"].c_str()) : -1;
                // A camp's castle: not in the arena until a stage spawns it.
                if (kv.count("dormant") && unq(kv["dormant"]) == "true") sc.pb_dormant |= 1 << n;
                sc.npb++;
            }
            else {
                sc.gr_near[n] = near; sc.gr_off[n][0] = off[0]; sc.gr_off[n][1] = off[1]; sc.gr_toward[n] = toward; sc.gr_away[n] = away;
                sc.gr_r[n] = kv.count("radius") ? (float)atof(kv["radius"].c_str()) : 3.0f;
                sc.ngr++;
            }
        } else if (kind == "stage") {
            // `[[stage]] goal = "reach" at = "centre" offset = [x, y] within = 2`, or `goal = "take"` / "destroy"
            // `pillbox = k`; then `reward = 1`, `quick = 10` (seconds for the most of it), `spawn = [k, ...]`.
            if (sc.nst >= STAGES) { *why = "more stages than a camp holds"; return false; }
            int n = sc.nst++;
            std::string goal = unq(kv["goal"]);
            sc.st_kind[n] = goal == "reach" ? 0 : goal == "take" ? 1 : goal == "destroy" ? 2 : goal == "deliver" ? 3 : goal == "arm" ? 4 : -1;
            if (sc.st_kind[n] < 0) { *why = "a stage's goal: reach, take, destroy, deliver or arm"; return false; }
            // `goal = "deliver" ore = 8`: so much ore unloaded at the learner's depot; `goal = "arm" shells = 6`.
            sc.st_n[n] = kv.count("ore") ? (float)atof(kv["ore"].c_str()) : kv.count("shells") ? (float)atof(kv["shells"].c_str()) : 1.0f;
            sc.st_near[n] = kv.count("at") ? place_of(kv["at"]) : G_CENTRE;
            if (kv.count("offset")) pair_of(kv["offset"], sc.st_off[n]);
            sc.st_r[n] = kv.count("within") ? (float)atof(kv["within"].c_str()) : 2.0f;
            sc.st_pb[n] = kv.count("pillbox") ? atoi(kv["pillbox"].c_str()) : 0;
            sc.st_reward[n] = kv.count("reward") ? (float)atof(kv["reward"].c_str()) : 1.0f;
            sc.st_quick[n] = kv.count("quick") ? (float)atof(kv["quick"].c_str()) : 10.0f;
            if (kv.count("spawn")) {
                std::string v = trim(kv["spawn"]);
                for (char& ch : v) if (ch == '[' || ch == ']' || ch == ',') ch = ' ';
                std::istringstream is(v);
                int k;
                while (is >> k) sc.st_spawn[n] |= 1 << k;
            }
        } else if (kind == "site") {
            // `[[site]] offset = [x, y]`: a place an endless file's next pillbox may rise, from the centre.
            if (sc.nsite >= G_SITE) { *why = "more than 8 sites"; return false; }
            if (!kv.count("offset") || !pair_of(kv["offset"], sc.site_off[sc.nsite])) { *why = "site: offset = [x, y]"; return false; }
            sc.nsite++;
        } else if (kind == "depot" || kind == "ore" || kind == "pellet" || kind == "pellets" || kind == "ammo") {
            // The economy's places, each an offset from the centre: `[[depot]] offset = [x, y] owner = 0`,
            // `[[ore]] offset = [x, y] stock = 24`, `[[pellet]] offset = [x, y]`, or a row of them,
            // `[[pellets]] from = [x, y] to = [x, y] every = 3`.
#ifndef FOREST
            *why = "the economy: a FOREST=1 build"; return false;
#endif
            if (kv.count("near") && place_of(kv["near"]) != G_CENTRE) { *why = kind + ": an offset from the centre only"; return false; }
            float off[2] = {0, 0};
            if (kv.count("offset") && !pair_of(kv["offset"], off)) { *why = kind + ": offset not [x, y]"; return false; }
            if (kind == "ammo") {
                // `[[ammo]] offset = [x, y] shells = 6`: a crate of shells.
                if (sc.nammo >= G_AMMO) { *why = "more than 8 crates of ammo"; return false; }
                int n = sc.nammo++;
                sc.ammo_off[n][0] = off[0]; sc.ammo_off[n][1] = off[1];
                sc.ammo_n[n] = kv.count("shells") ? (float)atof(kv["shells"].c_str()) : 6.0f;
            } else if (kind == "depot") {
                if (sc.ndep >= G_DEP) { *why = "more than 2 depots"; return false; }
                int n = sc.ndep++;
                sc.dep_off[n][0] = off[0]; sc.dep_off[n][1] = off[1];
                sc.dep_own[n] = kv.count("owner") ? atoi(kv["owner"].c_str()) : 0;
                if (sc.dep_own[n] < 0 || sc.dep_own[n] > 1) { *why = "a depot's owner: seat 0 or 1"; return false; }
            } else if (kind == "ore") {
                if (sc.nore >= G_ORE) { *why = "more than 4 deposits"; return false; }
                int n = sc.nore++;
                sc.ore_off[n][0] = off[0]; sc.ore_off[n][1] = off[1];
                sc.ore_stock[n] = kv.count("stock") ? (float)atof(kv["stock"].c_str()) : 24.0f;
            } else if (kind == "pellet") {
                if (sc.npel >= G_PEL) { *why = "more than 32 pellets"; return false; }
                sc.pel_off[sc.npel][0] = off[0]; sc.pel_off[sc.npel][1] = off[1]; sc.npel++;
            } else {
                float a[2], b[2];
                if (!pair_of(kv["from"], a) || !pair_of(kv["to"], b)) { *why = "pellets: from = [x, y] and to = [x, y]"; return false; }
                float every = kv.count("every") ? (float)atof(kv["every"].c_str()) : 3.0f;
                float len = sqrtf((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1]));
                int n = every > 0.1f ? (int)(len / every + 0.5f) + 1 : 1;
                for (int k = 0; k < n; k++) {
                    if (sc.npel >= G_PEL) { *why = "more than 32 pellets"; return false; }
                    float f = n > 1 ? (float)k / (n - 1) : 0.0f;
                    sc.pel_off[sc.npel][0] = a[0] + f * (b[0] - a[0]); sc.pel_off[sc.npel][1] = a[1] + f * (b[1] - a[1]); sc.npel++;
                }
            }
        } else if (kind == "brain") {
            int s = atoi(kv["seat"].c_str());
            int b = style_of(kv["kind"]);
            if (s < 0 || s > 1 || b == -99 || (b == G_NET && s != 0)) { *why = "a brain this arena has not: " + unq(kv["kind"]); return false; }
            sc.brain[s] = b;
        } else if (kind == "expect") {
            for (auto& e : kv) {
                auto m = inline_table(e.second);
                if (e.first == "hits") sc.hits_min = atoi(m["at_least"].c_str());
                else if (e.first == "hits_on") sc.hits_on_max = atoi(m["max"].c_str());
                else if (e.first == "alive") sc.alive = 1;
                else if (e.first == "pillbox_alive") { if (unq(m["alive"]) == "false") sc.pb_dead |= 1 << atoi(m["pillbox"].c_str()); }
                else if (e.first == "pillbox_damage") sc.pb_dmg_max = atoi(m["max"].c_str());
                else if (e.first == "pillboxes_standing") sc.standing_max = atoi(m["max"].c_str());
                else if (e.first == "armor_at_least") sc.armor_share = (float)atof(m["share"].c_str());
                else if (e.first == "outscores") sc.outscores = 1;
                else if (e.first == "win") sc.win = 1;
                else if (e.first == "pillbox_captured") sc.captured |= 1 << atoi(m["pillbox"].c_str());
                else if (e.first == "pillbox_owned_by") {
                    // treadcore's words for the takeover: the pillbox became seat 0's.
                    if (atoi(m["seat"].c_str()) != 0) { *why = "pillbox_owned_by a seat other than the learner's"; return false; }
                    sc.captured |= 1 << atoi(m["pillbox"].c_str());
                }
                else if (e.first == "ends_near") {
                    // `ends_near = { seat = 0, at = "centre", offset = [x, y], within = r }`, treadcore's words.
                    // The run may end when it is met, so "ends" is where it arrived.
                    sc.en_near = m.count("at") ? place_of(m["at"]) : G_CENTRE;
                    if (atoi(m["seat"].c_str()) != 0 || (sc.en_near >= 0 && sc.en_near < 10)) { *why = "ends_near: seat 0, and a point that stands still"; return false; }
                    if (m.count("offset") && !pair_of(m["offset"], sc.en_off)) { *why = "ends_near: offset"; return false; }
                    sc.en_r = m.count("within") ? (float)atof(m["within"].c_str()) : 2.0f;
                }
                else if (e.first == "hold") { sc.hold_pb = atoi(m["pillbox"].c_str()); sc.hold_s = (float)atof(m["seconds"].c_str()); }
                else { *why = "an expectation this arena does not keep: " + e.first; return false; }
            }
        } else { *why = "a [" + kind + "] this arena does not play"; return false; }
    }
    if (sc.brain[0] != G_NET) { *why = "no net in seat 0"; return false; }
    if (sc.nst > 0) {
#ifndef FOREST
        *why = "a camp: a FOREST=1 build"; return false;
#endif
        int up = sc.pb_dormant ^ ((1 << sc.npb) - 1);   // the pillboxes standing from the start
        for (int s = 0; s < sc.nst; s++) {
            if (sc.st_spawn[s] & ~sc.pb_dormant) { *why = "a stage spawns a pillbox that is not dormant"; return false; }
            up |= sc.st_spawn[s];
            if ((sc.st_kind[s] == 1 || sc.st_kind[s] == 2) && (sc.st_pb[s] >= sc.npb || !(up & (1 << sc.st_pb[s])))) { *why = "a stage about a pillbox not yet in the arena"; return false; }
            if (sc.st_kind[s] >= 3 && !sc.ndep) { *why = "an arm or deliver stage with no depot of the learner's"; return false; }
            if (sc.st_kind[s] == 3 && !sc.nore) { *why = "a deliver stage with no deposit"; return false; }
        }
    }
    sc.early = sc.alive < 0 && sc.hold_pb < 0 && sc.hits_on_max < 0 && sc.armor_share < 0.0f && sc.outscores < 0 && sc.pb_dmg_max < 0 && !sc.endless;
    if (sc.endless && sc.nsite == 0) { *why = "endless: at least one [[site]]"; return false; }
    if (sc.hold_pb >= PILLBOXES || (sc.captured >> PILLBOXES)) { *why = "a pillbox the arena has not"; return false; }
#ifndef FOREST
    bool owned = false;
    for (int q = 0; q < sc.npb; q++) owned = owned || sc.pb_own[q] >= 0;
    if (sc.captured || sc.hold_pb >= 0 || owned) { *why = "the takeover: a FOREST=1 build"; return false; }
#endif
    g.sc = sc;
    g.path = path;
    return true;
}

static std::vector<GFile> gauntlet_files(const std::string& dir) {
    std::vector<std::string> paths;
    if (DIR* d = opendir(dir.c_str())) {
        while (struct dirent* e = readdir(d)) {
            std::string n = e->d_name;
            if (n.size() > 5 && n.substr(n.size() - 5) == ".toml") paths.push_back(dir + "/" + n);
        }
        closedir(d);
    }
    // In the order of their numbers, C1 before C10, as treadcore lists G1 before G10.
    std::sort(paths.begin(), paths.end(), [](const std::string& a, const std::string& b) {
        auto key = [](const std::string& p) {
            std::string n = p.substr(p.find_last_of('/') + 1);
            int num = 0;
            size_t i = 1;
            while (i < n.size() && isdigit((unsigned char)n[i])) num = num * 10 + (n[i++] - '0');
            return std::make_pair(std::string(1, n[0]), num);
        };
        return key(a) < key(b);
    });
    std::vector<GFile> out;
    for (auto& p : paths) {
        GFile g;
        std::string why;
        if (gauntlet_file(p, g, &why)) out.push_back(g);
        else printf("# gauntlet %s: left out, %s\n", p.c_str(), why.c_str());
    }
    return out;
}

// Each net through every file, on the same runs. The tsv is treadcore's gauntlet.tsv, column for column
// (item, brain, passed, runs, share, se, reaction_median, reaction_n), with the file's floor and whether
// the share holds it after. Against the first net, every other one's PAIRED difference over all files:
// runs the first passed and the other failed, and the other way round (McNemar's discordant pairs).
#if CENSUS
// The census's switches, host side: each champion's spec (after `@`), parsed and put in constant memory before the
// gauntlet plays it. A spec that does not parse ends the run, so a typo never plays as "no switch".
static std::vector<std::string> census_specs;

static bool census_range(const std::string& g, int& lo, int& hi) {
    struct { const char* name; int lo, hi; } G[] = {{"rays", 0, 23}, {"prays", 35, 46}, {"body", 24, 31}, {"compass", 27, 29}, {"rules", 32, 34},
        {"slot", 47, 54}, {"route", 55, 58}, {"arcs", 59, 61}, {"memory", 62, 63}, {"near", 64, 70}, {"whiskers", 64, 68},
        {"world", 35, 54}, {"nav", 55, 63}};
    for (auto& x : G) if (g == x.name) { lo = x.lo; hi = x.hi; return hi < NIN; }
    char* e = nullptr;
    lo = (int)strtol(g.c_str(), &e, 10);
    if (e == g.c_str()) return false;
    hi = (*e == '-') ? (int)strtol(e + 1, &e, 10) : lo;
    return *e == 0 && 0 <= lo && lo <= hi && hi < NIN;
}

static void census_set(const std::string& spec) {
    CSwitch sw[CMAX] = {};
    int n = 0, perm[RAYS];
    for (int r = 0; r < RAYS; r++) perm[r] = r;
    size_t at = 0;
    while (at <= spec.size() && !spec.empty()) {
        size_t e = spec.find('+', at);
        std::string item = spec.substr(at, e == std::string::npos ? std::string::npos : e - at);
        at = e == std::string::npos ? spec.size() + 1 : e + 1;
        if (item.empty()) continue;
        size_t c = item.find(':');
        std::string g = item.substr(0, c), op = c == std::string::npos ? "" : item.substr(c + 1), val;
        size_t q = op.find('=');
        if (q != std::string::npos) { val = op.substr(q + 1); op = op.substr(0, q); }
        float v = val.empty() ? 0.0f : (float)atof(val.c_str());
        CSwitch w = {0, 0, 0, v};
        if (n >= CMAX) { fprintf(stderr, "census: more than %d switches in %s\n", CMAX, spec.c_str()); exit(2); }
        if (g == "rays" && (op == "turn" || op == "shuffle")) {
            int p[RAYS];
            for (int r = 0; r < RAYS; r++) p[r] = perm[r];
            if (op == "turn") { int k = ((int)v % RAYS + RAYS) % RAYS; for (int r = 0; r < RAYS; r++) perm[r] = p[(r - k + RAYS) % RAYS]; }
            else { uint32_t h = (uint32_t)v + 1u; for (int r = RAYS - 1; r > 0; r--) { h = hash32(h); int j = (int)(h % (uint32_t)(r + 1)); int t = p[r]; p[r] = p[j]; p[j] = t; } for (int r = 0; r < RAYS; r++) perm[r] = p[r]; }
            w.op = C_PERM;
        } else if (g == "rays" && op == "mirror") w.op = C_MIRROR;
        else if (g == "compass" && op == "sight") w.op = C_SIGHT;
        else {
            if (!census_range(g, w.lo, w.hi)) { fprintf(stderr, "census: no such senses '%s' in %s\n", g.c_str(), spec.c_str()); exit(2); }
            if (op == "zero") w.op = C_ZERO;
            else if (op == "hold" && !val.empty()) w.op = C_HOLD;
            else if (op == "scale" && !val.empty()) w.op = C_SCALE;
            else if (op == "offset" && !val.empty()) w.op = C_OFFSET;
            else if (op == "noise" && !val.empty()) w.op = C_NOISE;
            else if (op == "stale" && !val.empty() && v >= 1 && v <= CSTALE - 1) w.op = C_STALE;
            else { fprintf(stderr, "census: no such switch '%s' in %s\n", item.c_str(), spec.c_str()); exit(2); }
        }
        sw[n++] = w;
    }
    CK(cudaMemcpyToSymbol(c_sw, sw, sizeof(sw)));
    CK(cudaMemcpyToSymbol(c_n, &n, sizeof(int)));
    CK(cudaMemcpyToSymbol(c_perm, perm, sizeof(perm)));
    if (n) printf("# census: %s, %d switch%s\n", spec.c_str(), n, n == 1 ? "" : "es");
}
#endif

static int run_gauntlet(const std::vector<GFile>& gs, const std::vector<std::pair<std::string, std::vector<float>>>& nets, int runs, uint32_t seed,
                        const std::string& out_path) {
    if (gs.empty()) { printf("# gauntlet: no file to play\n"); return 1; }
    int n = (int)gs.size();
    std::vector<Scen> sc;
    for (auto& g : gs) sc.push_back(g.sc);
    Scen* d_sc;
    float *d_net, *d_rt;
    unsigned int* d_pass;
    unsigned char* d_po;
    CK(cudaMalloc(&d_sc, n * sizeof(Scen)));
    CK(cudaMemcpy(d_sc, sc.data(), n * sizeof(Scen), cudaMemcpyHostToDevice));
    CK(cudaMalloc(&d_net, NW * sizeof(float)));
    CK(cudaMalloc(&d_rt, (size_t)n * runs * sizeof(float)));
    CK(cudaMalloc(&d_pass, n * sizeof(unsigned int)));
    CK(cudaMalloc(&d_po, (size_t)n * runs));
    FILE* f = out_path.empty() ? stdout : fopen(out_path.c_str(), "w");
    if (!f) { perror(out_path.c_str()); return 1; }
    fprintf(f, "item\tbrain\tpassed\truns\tshare\tse\treaction_median\treaction_n\tfloor\tholds\n");
    std::vector<std::vector<unsigned char>> po(nets.size(), std::vector<unsigned char>((size_t)n * runs));
    for (size_t k = 0; k < nets.size(); k++) {
        CK(cudaMemcpy(d_net, nets[k].second.data(), NW * sizeof(float), cudaMemcpyHostToDevice));
        CK(cudaMemset(d_pass, 0, n * sizeof(unsigned int)));
#if CENSUS
        census_set(k < census_specs.size() ? census_specs[k] : std::string());
#endif
        gauntlet_play<<<n, std::min(runs, 256), NW * sizeof(float)>>>(d_net, d_sc, runs, seed, d_pass, d_rt, d_po);
        CK(cudaGetLastError());
        CK(cudaDeviceSynchronize());
        std::vector<unsigned int> pass(n);
        std::vector<float> rt((size_t)n * runs);
        CK(cudaMemcpy(pass.data(), d_pass, n * sizeof(unsigned int), cudaMemcpyDeviceToHost));
        CK(cudaMemcpy(rt.data(), d_rt, rt.size() * sizeof(float), cudaMemcpyDeviceToHost));
        CK(cudaMemcpy(po[k].data(), d_po, po[k].size(), cudaMemcpyDeviceToHost));
        int held = 0;
        double total = 0;
        for (int i = 0; i < n; i++) {
            std::vector<float> rs;
            for (int r = 0; r < runs; r++)
                if (rt[(size_t)i * runs + r] >= 0.0f) rs.push_back(rt[(size_t)i * runs + r]);
            std::sort(rs.begin(), rs.end());
            double p = pass[i] / (double)runs, se = sqrt(p * (1 - p) / runs);
            bool holds = p >= gs[i].floor - 1e-9;
            held += holds;
            total += p;
            fprintf(f, "%s\t%s\t%u\t%d\t%.4f\t%.4f\t%s\t%zu\t%.2f\t%s\n", gs[i].name.c_str(), nets[k].first.c_str(), pass[i], runs, p, se,
                    rs.empty() ? "-" : (std::to_string(rs[rs.size() / 2]).substr(0, 5)).c_str(), rs.size(), gs[i].floor, holds ? "yes" : "no");
        }
        printf("# gauntlet %s: %d of %d files at their floors, mean share %.3f\n", nets[k].first.c_str(), held, n, total / n);
        if (k > 0) {
            long b = 0, c = 0, N = (long)n * runs;
            for (size_t r = 0; r < po[0].size(); r++) { b += po[0][r] && !po[k][r]; c += !po[0][r] && po[k][r]; }
            double diff = (double)(b - c) / N, se = sqrt(std::max(0.0, (double)(b + c) - (double)(b - c) * (b - c) / N)) / N;
            printf("# gauntlet paired: %s over %s %+.4f +/- %.4f (%ld runs: %ld only %s, %ld only %s)\n", nets[0].first.c_str(), nets[k].first.c_str(),
                   diff, se, N, b, nets[0].first.c_str(), c, nets[k].first.c_str());
            fprintf(f, "PAIRED\t%s|%s\t%ld\t%ld\t%.4f\t%.4f\t-\t%ld\t-\t-\n", nets[0].first.c_str(), nets[k].first.c_str(), b, c, diff, se, N);
            // Each file's own discordant pairs, so a reader can weigh the files (by how hard they are).
            for (int i = 0; i < n; i++) {
                long bi = 0, ci = 0;
                for (int r = 0; r < runs; r++) {
                    size_t x = (size_t)i * runs + r;
                    bi += po[0][x] && !po[k][x]; ci += !po[0][x] && po[k][x];
                }
                fprintf(f, "PAIRED-ITEM\t%s|%s\t%ld\t%ld\t-\t-\t-\t%d\t-\t%s\n", nets[0].first.c_str(), nets[k].first.c_str(), bi, ci, runs, gs[i].name.c_str());
            }
        }
    }
    if (f != stdout) fclose(f);
    cudaFree(d_sc); cudaFree(d_net); cudaFree(d_rt); cudaFree(d_pass); cudaFree(d_po);
    return 0;
}

static std::string base_of(const std::string& path) {
    size_t s = path.find_last_of('/');
    std::string b = s == std::string::npos ? path : path.substr(s + 1);
    return b.size() > 4 && b.substr(b.size() - 4) == ".bin" ? b.substr(0, b.size() - 4) : b;
}
#endif

// --trace: the file montage.py reads. A header of ints -- the mark 0x63747231
// ("ctr1"), the version, champions, duels, steps, TREC, PILLARS, PILLBOXES, NW
// -- then floats DT, ARENA, HP, PB_HEALTH, GUN_RANGE, PB_RANGE; the arena
// (pillars' x, y, r, pillboxes' x, y); each duel's opponent (-1 - style a
// sparring partner of that style, 0 the script to 4 Timid; else the --opponents index); then for each champion its duels'
// outcomes (1 won, -1 lost, 0 drawn), steps played and fitness, and every
// step of every duel, TREC floats. A duel that ends early stops there: its
// later steps are zero, and `steps played` says where. Version 2: after the
// floats, the net's NIN, H and NOUT as ints, and after each champion's steps
// its mind, TNET floats a step of every duel.
static int run_trace(const Opt& o) {
#ifndef WORLD
    fprintf(stderr, "--trace is for the WORLD build: make WORLD=1\n");
    return 2;
#else
    std::vector<std::string> cs = split(o.champs), os = split(o.opps);
    int nd = o.trace_duels;
    if (cs.empty() || nd < 1 || nd > 256) { fprintf(stderr, "--trace needs --champions, and 1 to 256 --trace-duels\n"); return 2; }
    std::vector<float> champs, opps;
    for (auto& path : cs) {
        std::vector<float> w; std::string note;
        if (!read_champion(path, w, &note)) { fprintf(stderr, "%s: not a champion of this net\n", path.c_str()); return 1; }
        champs.insert(champs.end(), w.begin(), w.end());
    }
    for (auto& path : os) {
        std::vector<float> w; std::string note;
        if (!read_champion(path, w, &note)) { fprintf(stderr, "%s: not a champion of this net\n", path.c_str()); return 1; }
        opps.insert(opps.end(), w.begin(), w.end());
    }
    size_t recn = (size_t)nd * o.steps * TREC, mindn = (size_t)nd * o.steps * TNET;
    // --trace-scen: the runs of one gauntlet file instead of duels.
    Scen* d_scen = nullptr;
    if (!o.trace_scen.empty()) {
        GFile g;
        std::string why;
        if (!gauntlet_file(o.trace_scen, g, &why)) { fprintf(stderr, "%s: %s\n", o.trace_scen.c_str(), why.c_str()); return 1; }
        CK(cudaMalloc(&d_scen, sizeof(Scen)));
        CK(cudaMemcpy(d_scen, &g.sc, sizeof(Scen), cudaMemcpyHostToDevice));
        printf("# trace of %s: %s\n", o.trace_scen.c_str(), g.name.c_str());
    }
    float *d_ch, *d_op = nullptr, *d_rec, *d_fit, *d_ar, *d_mind;
    int *d_out, *d_last, *d_opp;
    CK(cudaMalloc(&d_ch, champs.size() * sizeof(float)));
    CK(cudaMemcpy(d_ch, champs.data(), champs.size() * sizeof(float), cudaMemcpyHostToDevice));
    if (!opps.empty()) {
        CK(cudaMalloc(&d_op, opps.size() * sizeof(float)));
        CK(cudaMemcpy(d_op, opps.data(), opps.size() * sizeof(float), cudaMemcpyHostToDevice));
    }
    CK(cudaMalloc(&d_rec, recn * sizeof(float)));
    CK(cudaMalloc(&d_mind, mindn * sizeof(float)));
    CK(cudaMalloc(&d_fit, nd * sizeof(float)));
    CK(cudaMalloc(&d_ar, ARENA_REC * sizeof(float)));
    CK(cudaMalloc(&d_out, nd * sizeof(int)));
    CK(cudaMalloc(&d_last, nd * sizeof(int)));
    CK(cudaMalloc(&d_opp, nd * sizeof(int)));
    FILE* f = fopen(o.trace.c_str(), "wb");
    if (!f) { perror(o.trace.c_str()); return 1; }
    int hdr[9] = {0x63747231, TRACE_VERSION, (int)cs.size(), nd, o.steps, TREC, PILLARS, PILLBOXES, NW};
    float con[6] = {DT, ARENA, HP, PB_HEALTH, GUN_RANGE, PB_RANGE};
    int shape[3] = {NIN, H, NOUT};
    fwrite(hdr, sizeof(int), 9, f);
    fwrite(con, sizeof(float), 6, f);
    fwrite(shape, sizeof(int), 3, f);
#ifdef FOREST
    int more[2] = {GROVES, WALLS};
    fwrite(more, sizeof(int), 2, f);
#endif
    std::vector<float> rec(recn), mind(mindn), fit(nd), ar(ARENA_REC);
    std::vector<int> out(nd), last(nd), opp(nd);
    for (size_t c = 0; c < cs.size(); c++) {
        CK(cudaMemset(d_rec, 0, recn * sizeof(float)));
        CK(cudaMemset(d_mind, 0, mindn * sizeof(float)));
        if (d_scen) trace_scen_play<<<1, nd>>>(d_ch + c * NW, d_scen, o.steps, o.trace_seed, d_rec, d_out, d_last, d_fit, d_opp, d_ar, d_mind);
        else trace_play<<<1, nd>>>(d_ch + c * NW, d_op, o.trace_yard ? -1 : (int)os.size(), o.steps, o.trace_seed, o.draw, o.trace_spread, d_rec, d_out, d_last, d_fit, d_opp, d_ar, d_mind);
        CK(cudaGetLastError());
        CK(cudaDeviceSynchronize());
        CK(cudaMemcpy(rec.data(), d_rec, recn * sizeof(float), cudaMemcpyDeviceToHost));
        CK(cudaMemcpy(mind.data(), d_mind, mindn * sizeof(float), cudaMemcpyDeviceToHost));
        CK(cudaMemcpy(fit.data(), d_fit, nd * sizeof(float), cudaMemcpyDeviceToHost));
        CK(cudaMemcpy(out.data(), d_out, nd * sizeof(int), cudaMemcpyDeviceToHost));
        CK(cudaMemcpy(last.data(), d_last, nd * sizeof(int), cudaMemcpyDeviceToHost));
        if (c == 0) {
            CK(cudaMemcpy(ar.data(), d_ar, ar.size() * sizeof(float), cudaMemcpyDeviceToHost));
            CK(cudaMemcpy(opp.data(), d_opp, nd * sizeof(int), cudaMemcpyDeviceToHost));
            fwrite(ar.data(), sizeof(float), ar.size(), f);
            fwrite(opp.data(), sizeof(int), nd, f);
        }
        fwrite(out.data(), sizeof(int), nd, f);
        fwrite(last.data(), sizeof(int), nd, f);
        fwrite(fit.data(), sizeof(float), nd, f);
        fwrite(rec.data(), sizeof(float), recn, f);
        fwrite(mind.data(), sizeof(float), mindn, f);
        int w = 0, l = 0;
        for (int d = 0; d < nd; d++) { w += out[d] == 1; l += out[d] == -1; }
        printf("# trace %s: %d duels, %d won, %d lost, %d drawn\n", cs[c].c_str(), nd, w, l, nd - w - l);
    }
    fclose(f);
    return 0;
#endif
}


#ifdef WORLD
#endif

static double now() { return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count(); }

int main(int argc, char** argv) {
    Opt o;
    for (int i = 1; i < argc; i++) {
        std::string a = argv[i];
        auto val = [&]() -> const char* { if (i + 1 >= argc) usage(); return argv[++i]; };
        if (a == "--pop") o.pop = atoi(val());
        else if (a == "--eps") o.eps = atoi(val());
        else if (a == "--steps") o.steps = atoi(val());
        else if (a == "--gens") o.gens = atoi(val());
        else if (a == "--elite") o.elite = atoi(val());
        else if (a == "--every") o.every = atoi(val());
        else if (a == "--cap") o.cap = atoi(val());
        else if (a == "--sigma") o.sigma = atof(val());
        else if (a == "--spar") o.spar = atof(val());
        else if (a == "--seed") o.seed = (uint32_t)atol(val());
        else if (a == "--yard") o.yard = atoi(val());
        else if (a == "--out") o.out = val();
        else if (a == "--save") o.save = val();
        else if (a == "--load") o.load = val();
        else if (a == "--export") o.exp = val();
        else if (a == "--import") o.imp = val();
        else if (a == "--migrate") o.mig = val();
        else if (a == "--ladder") o.ladder = val();
        else if (a == "--lad") o.lad = atof(val());
        else if (a == "--draw") o.draw = atof(val());
        else if (a == "--exam") o.exam = val();
        else if (a == "--exam-eps") o.exam_eps = atoi(val());
        else if (a == "--bench") o.bench = true;
        else if (a == "--trace") o.trace = val();
        else if (a == "--champions") o.champs = val();
        else if (a == "--opponents") o.opps = val();
        else if (a == "--trace-duels") o.trace_duels = atoi(val());
        else if (a == "--trace-seed") o.trace_seed = (uint32_t)atol(val());
        else if (a == "--trace-yardstick") o.trace_yard = true;
        else if (a == "--trace-spread") o.trace_spread = (float)atof(val());
        else if (a == "--gauntlet") o.gauntlet = val();
        else if (a == "--gauntlet-out") o.gauntlet_out = val();
        else if (a == "--gauntlet-ref") o.gauntlet_ref = val();
        else if (a == "--gauntlet-runs") o.gauntlet_runs = atoi(val());
        else if (a == "--gauntlet-seed") o.gauntlet_seed = (uint32_t)atol(val());
        else if (a == "--tasks") o.tasks = val();
        else if (a == "--trace-scen") o.trace_scen = val();
        else if (a == "--parity-net") { o.parity_fx = val(); o.parity_out = val(); }
        else if (a == "--parity-attend") { o.parity_at = val(); o.parity_at_out = val(); }
        else if (a == "--parity-senses") { o.parity_sns = val(); o.parity_sns_out = val(); }
        else if (a == "--sense-log") o.sense_log = val();
        else if (a == "--windows") o.windows = val();
        else if (a == "--stall") o.stall = (float)atof(val());
        else if (a == "--crates") o.crates = atoi(val());
        else if (a == "--crate-pay") o.crate_pay = (float)atof(val());
        else if (a == "--falls") o.falls = atoi(val());
        else if (a == "--far") o.far = (float)atof(val());
        else if (a == "--task-p") o.task_p = (float)atof(val());
        else usage();
    }

    cudaDeviceProp dp;
    CK(cudaGetDeviceProperties(&dp, 0));
    cudaFuncAttributes fa;
    CK(cudaFuncGetAttributes(&fa, play));
    size_t shm = (ATTEND ? 1 : 2) * NW * sizeof(float);
    int per_sm = 0;
    CK(cudaOccupancyMaxActiveBlocksPerMultiprocessor(&per_sm, play, o.eps, shm));
    size_t free_b, total_b;
    CK(cudaMemGetInfo(&free_b, &total_b));
    // The clock as an attribute, not cudaDeviceProp::clockRate: CUDA 13
    // removed the field, and the attribute is in 12 and 13 alike, so one
    // source builds on the Pascal cards (12.9) and the Ada one (13).
    int khz = 0;
    CK(cudaDeviceGetAttribute(&khz, cudaDevAttrClockRate, 0));
    printf("# device %s, sm_%d%d, %d SMs, %.0f MHz, %.1f GB (%.1f free)\n", dp.name, dp.major, dp.minor, dp.multiProcessorCount,
           khz / 1000.0, total_b / 1e9, free_b / 1e9);
    printf("# net %s (%s): %d weights (%.1f KB); play: %d registers/thread, %zu B shared/block, %d blocks of %d per SM (occupancy %.0f%%)\n",
           shape(HERE).c_str(), KIND, NW, NW * 4 / 1024.0, fa.numRegs, shm, per_sm, o.eps, 100.0 * per_sm * o.eps / dp.maxThreadsPerMultiProcessor);
#ifdef WORLD
    printf("# world: treadcore's rules, %d pillboxes, %d steps a duel (%.0f s)\n", PILLBOXES, o.steps, o.steps * DT);
    printf("# rules: speed %g accel %g brake %g turn %g; armour %g, %g shells; gun %g tiles at %g/s for %g every %g s, hit radius %g; "
           "vision %g; pillboxes %g tiles for %g every %g s, health %g\n",
           VMAX, ACCEL, BRAKE, TURN, HP, SHELLS, GUN_RANGE, SSPEED, DAMAGE, RELOAD, HIT_R, VISION, PB_RANGE, PB_DAMAGE, PB_RELOAD, PB_HEALTH);
    printf("# the game's tank: hull %g; mortar %s (%g to %g tiles, reload %g s, CEP %g, splash %g for %g)\n", TANK_R, MORTAR ? "on" : "off",
           M_MIN, M_MAX, M_RELOAD, M_CEP, M_SPLASH, M_DAMAGE);
#endif
#ifdef FOREST
    // The game's ground under the duels (the parity's fixtures carry their own).
    if (o.parity_sns.empty() && load_windows(o.windows, argv[0]) > 0) {
        int st = (int)(o.stall / DT + 0.5f);
        CK(cudaMemcpyToSymbol(g_stall, &st, sizeof(st)));
        if (st > 0) printf("# stall: a duel on the ground where nothing changes for %g s ends, a draw\n", o.stall);
        int cn = std::max(0, std::min(o.crates, CRATES));
        CK(cudaMemcpyToSymbol(g_crates, &cn, sizeof(cn)));
        CK(cudaMemcpyToSymbol(g_crate_pay, &o.crate_pay, sizeof(o.crate_pay)));
        CK(cudaMemcpyToSymbol(g_falls, &o.falls, sizeof(o.falls)));
        printf("# crates: %d a duel of %g shells, %g a shell taken; walls %s the mortar\n", cn, CRATE_SHELLS, o.crate_pay, o.falls ? "fall to" : "stand against");
        float fp = std::max(0.0f, std::min(o.far, 1.0f));
        CK(cudaMemcpyToSymbol(g_far, &fp, sizeof(fp)));
        if (fp > 0.0f) printf("# far: %g of the duels begin with the enemy at the farthest of %d free places on the window\n", fp, FAR_TRIES);
    }
#endif
    if (!o.parity_fx.empty()) return run_parity(o.parity_fx, o.parity_out);
#if defined(NAV) && defined(HYBRID) && NEAR_IN && !ATTEND
    if (!o.parity_sns.empty()) return run_parity_senses(o.parity_sns, o.parity_sns_out);
    if (!o.sense_log.empty()) return run_sense_log(o.sense_log, o.champs, o.trace_duels, o.steps, o.spar, o.trace_seed);
#endif
#if ATTEND
    if (!o.parity_at.empty()) return run_parity_attend(o.parity_at, o.parity_at_out);
#endif
    if (!o.trace.empty()) return run_trace(o);
#ifdef WORLD
    if (!o.gauntlet.empty() && !o.champs.empty()) {
        std::vector<std::pair<std::string, std::vector<float>>> nets;
        for (auto& entry : split(o.champs)) {
            // A census build reads A.bin@SWITCHES: the same net, its senses altered (census_set).
            std::string path = entry, spec;
#if CENSUS
            size_t at = entry.find('@');
            if (at != std::string::npos) { path = entry.substr(0, at); spec = entry.substr(at + 1); }
            census_specs.push_back(spec);
#endif
            std::vector<float> w; std::string note;
            if (!read_champion(path, w, &note)) { fprintf(stderr, "%s: not a champion of this net\n", path.c_str()); return 1; }
            nets.push_back({base_of(path) + (spec.empty() && entry.find('@') == std::string::npos ? "" : "@" + spec), w});
        }
        return run_gauntlet(gauntlet_files(o.gauntlet), nets, o.gauntlet_runs, o.gauntlet_seed, o.gauntlet_out);
    }
#endif

    size_t pop_b = (size_t)o.pop * NW * sizeof(float), hall_b = (size_t)o.cap * NW * sizeof(float);
    printf("# memory: population %.1f MB x2, hall of fame %.1f MB (%d champions)\n", pop_b / 1e6, hall_b / 1e6, o.cap);
    float *pop, *next, *hall, *fit;
    int *rank, *parent;
    Totals* tot;
    CK(cudaMalloc(&pop, pop_b));
    CK(cudaMalloc(&next, pop_b));
    CK(cudaMalloc(&hall, hall_b));
    CK(cudaMalloc(&fit, o.pop * sizeof(float)));
    CK(cudaMalloc(&rank, o.pop * sizeof(int)));
    CK(cudaMalloc(&parent, o.pop * sizeof(int)));
    CK(cudaMallocManaged(&tot, sizeof(Totals)));

    int gen0 = 0, hall_n = 0, hall_next = 0;
    if (!o.load.empty()) {
        FILE* f = fopen(o.load.c_str(), "rb");
        if (!f) { perror(o.load.c_str()); return 1; }
        // The header: a mark, the net's size, --pop, --cap, the generation,
        // how many the hall holds and where its next one goes (imports move
        // that, so it is kept rather than worked out from the generation).
        // v3 (0x63727533) adds the shape, nin, h, nout, and whether it is a
        // world net; v2 (0x63727532) has only the size, and the shape is
        // worked out from it.
        int hdr[11] = {0};
        bool ok = fread(hdr, sizeof(int), 7, f) == 7;
        Dims s = {0, 0, 0};
        if (ok && hdr[0] == 0x63727533) {
            ok = fread(hdr + 7, sizeof(int), 4, f) == 4;
            s = Dims{hdr[7], hdr[8], hdr[9]};
            ok = ok && (nw_of(s) == hdr[1] || (ATTEND && hdr[10] == 3 && hdr[1] == NW && same(s, HERE)));
        } else if (ok && hdr[0] == 0x63727532) {
            ok = dims_of(hdr[1], &s);
        } else {
            ok = false;
        }
        if (!ok || hdr[2] != o.pop || hdr[3] != o.cap) {
            fprintf(stderr, "%s: not a crucible state for this --pop and --cap\n", o.load.c_str());
            return 1;
        }
        gen0 = hdr[4]; hall_n = hdr[5]; hall_next = hdr[6];
        // Read one block of nets (the population, then the hall) in the
        // file's shape, widened into this build's when it is smaller.
        const char* why = nullptr;
        auto block = [&](float* dev, size_t n) -> bool {
            std::vector<float> h(n * NW);
            if (same(s, HERE) && hdr[1] == NW) {
                if (fread(h.data(), 4, h.size(), f) != h.size()) return false;
            } else {
                std::vector<float> one(hdr[1]);
                for (size_t i = 0; i < n; i++) {
                    if (fread(one.data(), 4, one.size(), f) != one.size()) return false;
                    if ((why = widen(one.data(), s, h.data() + i * NW))) return false;
                }
            }
            CK(cudaMemcpy(dev, h.data(), h.size() * sizeof(float), cudaMemcpyHostToDevice));
            return true;
        };
        if (!block(pop, o.pop) || !block(hall, o.cap)) {
            fprintf(stderr, "%s: %s\n", o.load.c_str(), why ? why : "short: not a whole state");
            return 1;
        }
        fclose(f);
        if (!same(s, HERE) || hdr[1] != NW) printf("# widened from %s to %s%s: every new weight zero, the old net's answers unchanged\n", shape(s).c_str(), shape(HERE).c_str(), ATTEND ? ", as ATTEND-plus" : "");
        printf("# resumed %s at generation %d, %d in the hall of fame\n", o.load.c_str(), gen0, hall_n);
    } else {
        seed_pop<<<(unsigned)(((size_t)o.pop * NW + 255) / 256), 256>>>(pop, (size_t)o.pop * NW, o.seed);
        // The hall starts with one: a random net, the first thing to beat.
        CK(cudaMemcpy(hall, pop, NW * sizeof(float), cudaMemcpyDeviceToDevice));
        hall_n = 1; hall_next = 1;
    }

    // Islands (the fleet's cards, each its own population): the champions
    // other islands sent join this one's hall of fame, so each learns to
    // beat the others' best as well as its own past.
    if (!o.imp.empty()) {
        size_t a = 0;
        int n = 0;
        while (a <= o.imp.size()) {
            size_t b = o.imp.find(',', a);
            if (b == std::string::npos) b = o.imp.size();
            std::string path = o.imp.substr(a, b - a);
            a = b + 1;
            if (path.empty()) continue;
            std::vector<float> w;
            std::string note;
            if (!read_champion(path, w, &note)) {
                fprintf(stderr, "# import %s: not a champion of this net, skipped\n", path.c_str());
                continue;
            }
            if (!note.empty()) printf("# import %s: %s\n", path.c_str(), note.c_str());
            CK(cudaMemcpy(hall + (size_t)hall_next * NW, w.data(), NW * sizeof(float), cudaMemcpyHostToDevice));
            hall_next = (hall_next + 1) % o.cap;
            hall_n = std::min(hall_n + 1, o.cap);
            n++;
        }
        printf("# imported %d champion(s) into the hall of fame (%d there)\n", n, hall_n);
    }

    // MIGRANTS (Paul, 13 November: "all the cuda need to work together ... they grow the net"). An
    // import is an opponent: the islands met each other's best and never bred from it, so each card
    // grew a net of its own, and the game refused every milestone of one of them while crediting
    // another's. A migrant is put in the population, in its last places (the elite are first, so
    // what it displaces is a child not yet scored). It is scored with the rest in the next
    // generation and is a parent only if it ranks: an island keeps its own line where its own is
    // better, and takes the other's where it is not.
    if (!o.mig.empty()) {
        std::vector<std::string> paths = split(o.mig);
        int n = 0;
        for (const std::string& path : paths) {
            if (path.empty() || n >= o.pop - o.elite) continue;
            std::vector<float> w;
            std::string note;
            if (!read_champion(path, w, &note)) {
                fprintf(stderr, "# migrant %s: not a champion of this net, skipped\n", path.c_str());
                continue;
            }
            CK(cudaMemcpy(pop + (size_t)(o.pop - 1 - n) * NW, w.data(), NW * sizeof(float), cudaMemcpyHostToDevice));
            n++;
        }
        printf("# %d migrant(s) joined the population of %d\n", n, o.pop);
    }

    // The ladder: milestones, oldest first, kept on the card beside the hall.
    std::vector<std::string> rungs;
    for (size_t a = 0; !o.ladder.empty() && a <= o.ladder.size();) {
        size_t b = o.ladder.find(',', a);
        if (b == std::string::npos) b = o.ladder.size();
        if (b > a) rungs.push_back(o.ladder.substr(a, b - a));
        a = b + 1;
    }
    std::vector<float> lh;
    std::vector<std::string> names;
    for (auto& path : rungs) {
        std::vector<float> w;
        std::string note;
        if (!read_champion(path, w, &note)) {
            fprintf(stderr, "# ladder %s: not a champion of this net, skipped\n", path.c_str());
            continue;
        }
        if (!note.empty()) printf("# ladder %s: %s\n", path.c_str(), note.c_str());
        lh.insert(lh.end(), w.begin(), w.end());
        size_t s = path.find_last_of('/');
        names.push_back(s == std::string::npos ? path : path.substr(s + 1));
    }
    int ladder_n = (int)names.size();
    float* ladder = nullptr;
    CK(cudaMalloc(&ladder, std::max<size_t>(1, lh.size()) * sizeof(float)));
    if (ladder_n) CK(cudaMemcpy(ladder, lh.data(), lh.size() * sizeof(float), cudaMemcpyHostToDevice));
    if (ladder_n) printf("# ladder: %d milestone(s), opponents %.0f%% of the time\n", ladder_n, 100.0 * o.lad);
    const float lad = ladder_n ? o.lad : 0.0f;

    // One net against one opponent (the yardstick, mode 1, or a milestone,
    // mode 2), n duels: wins, draws and losses as fractions.
    float* yf;
    CK(cudaMalloc(&yf, sizeof(float)));
    auto match = [&](const float* net, int mode, int rung, int n, uint32_t s, int g, float* wdl) {
        int reps = std::max(1, n / o.eps);
        CK(cudaMemset(yf, 0, sizeof(float)));
        memset(tot, 0, sizeof(Totals));
        play<<<reps, o.eps, shm>>>(net, hall, hall_n, o.cap, hall_next, ladder, ladder_n, 0.0f, rung, 0.0f, reps, mode, 0.0f, o.steps, s, g, yf, tot, nullptr, 0, 0.0f);
        CK(cudaDeviceSynchronize());
        CK(cudaGetLastError());
        float m = (float)(tot->wins + tot->losses + tot->draws);
        wdl[0] = tot->wins / m; wdl[1] = tot->draws / m; wdl[2] = tot->losses / m;
    };

    FILE* out = o.out.empty() ? nullptr : fopen(o.out.c_str(), "a");
    if (out) fseek(out, 0, SEEK_END);
    // A header on a new file, whichever generation it starts at (an
    // island's segment starts where the last one stopped).
    // The ladder's two columns come after the old ten, so a reader of those
    // is not disturbed. A score is wins less losses, -1 to 1: wins plus half
    // the draws would give a net that never fights 0.5, since a duel it
    // hides from is a draw (a 20-generation net drew 87% and 100% of its
    // duels with two islands' champions).
    // Under WORLD four more, after the twelve, so no reader of those is moved:
    // the learner's pillbox damage taken a duel (in hits of DAMAGE), the
    // pillboxes it destroyed a duel, the shells it fired a duel, and the
    // share of those that struck a tank or a pillbox.
#ifdef WORLD
    const char* more = "\tpill_taken\tpill_killed\tshots\thit_rate";
    const char* more_c = "\tpill taken/killed\tshots\thit";
#else
    const char* more = "";
    const char* more_c = "";
#endif
    if (out && ftell(out) == 0) fprintf(out, "gen\tbest\tmean\tplay_s\tsteps_per_s\tnet_gflops\thall\tyard_win\tyard_draw\tyard_loss\tladder_score\tladder_top%s\n", more);
    printf("gen\tbest\tmean\tplay_s\tMsteps/s\tnet GFLOP/s\thall\tyardstick w/d/l\tladder all/top%s\n", more_c);

    Scen* d_tasks = nullptr;
    int n_tasks = 0;
#ifdef WORLD
    if (!o.tasks.empty()) {
        std::vector<GFile> tf = gauntlet_files(o.tasks);
        std::vector<Scen> ts;
        for (auto& g : tf) ts.push_back(g.sc);
        n_tasks = (int)ts.size();
        if (n_tasks) {
            CK(cudaMalloc(&d_tasks, n_tasks * sizeof(Scen)));
            CK(cudaMemcpy(d_tasks, ts.data(), n_tasks * sizeof(Scen), cudaMemcpyHostToDevice));
        }
        printf("# tasks: %d of the gauntlet's files, a training duel one of them with chance %.2f\n", n_tasks, o.task_p);
    }
#endif
    double flops_per_step = 2.0 * (NIN * H + H * H + H * NOUT); // one net, multiply-adds as two
    cudaEvent_t e0, e1;
    CK(cudaEventCreate(&e0));
    CK(cudaEventCreate(&e1));
    thrust::device_ptr<float> dfit(fit);
    thrust::device_ptr<int> drank(rank);
    double t_start = now();

    for (int g = gen0; g < gen0 + o.gens; g++) {
        CK(cudaMemset(fit, 0, o.pop * sizeof(float)));
        memset(tot, 0, sizeof(Totals));
        CK(cudaEventRecord(e0));
        play<<<o.pop, o.eps, shm>>>(pop, hall, hall_n, o.cap, hall_next, ladder, ladder_n, lad, 0, o.draw, 1, 0, o.spar, o.steps, o.seed, g, fit, tot, d_tasks, n_tasks, o.task_p);
        CK(cudaEventRecord(e1));
        CK(cudaEventSynchronize(e1));
        CK(cudaGetLastError());
        float ms;
        CK(cudaEventElapsedTime(&ms, e0, e1));
        double sps = tot->steps / (ms / 1000.0);
        // Every tank-step is a net's decision when both are nets.
        double gfl = sps * flops_per_step / 1e9;
#ifdef WORLD
        // Read now: the yardstick's matches below reset the totals.
        double duels = (double)tot->wins + tot->losses + tot->draws;
        if (duels < 1) duels = 1;
        double pill_taken = tot->pill_struck * (double)(PB_DAMAGE / DAMAGE) / duels, pill_killed = tot->pill_killed / duels;
        double shots = tot->shots / duels, hit_rate = tot->shots ? (double)tot->hits / tot->shots : 0.0;
#endif
        if (n_tasks && o.yard > 0 && (g + 1) % o.yard == 0)
            printf("# tasks gen %d: %u run, %u passed (%.1f%%)\n", g, tot->tasks, tot->tasks_passed, 100.0 * tot->tasks_passed / std::max(1u, tot->tasks));
        if (o.bench) {
            printf("%d\t-\t-\t%.3f\t%.1f\t%.0f\t-\t-\n", g, ms / 1000.0, sps / 1e6, gfl);
            continue;
        }

        thrust::sequence(drank, drank + o.pop);
        thrust::sort_by_key(dfit, dfit + o.pop, drank, thrust::greater<float>());
        float best, mean = thrust::reduce(dfit, dfit + o.pop) / o.pop;
        CK(cudaMemcpy(&best, fit, sizeof(float), cudaMemcpyDeviceToHost));
        int champ;
        CK(cudaMemcpy(&champ, rank, sizeof(int), cudaMemcpyDeviceToHost));

#ifdef HYBRID
        if (o.yard > 0 && (g + 1) % o.yard == 0)
            printf("#hybrid gen %d: the net overrode the rules on %.1f%% of steps\n", g, 100.0 * tot->opened / (tot->decided ? tot->decided : 1));
#endif
        char yard[64] = "-", ladc[32] = "-";
        float yw = -1, yd = -1, yl = -1, ls = -9, lt = -9; // -9: not measured (a score can be -1)
        if (o.yard > 0 && (g + 1) % o.yard == 0) {
            float wdl[3];
            match(pop + (size_t)champ * NW, 1, 0, o.yard_eps, o.seed ^ 0xa5a5u, g, wdl);
            yw = wdl[0]; yd = wdl[1]; yl = wdl[2];
            snprintf(yard, sizeof yard, "%.2f/%.2f/%.2f", yw, yd, yl);
            // The ladder: the yardstick's duels shared among the milestones.
            if (ladder_n) {
                ls = 0;
                for (int k = 0; k < ladder_n; k++) {
                    match(pop + (size_t)champ * NW, 2, k, std::max(o.eps, o.yard_eps / ladder_n), o.seed ^ 0x5a5au, g, wdl);
                    float sc = wdl[0] - wdl[2];
                    ls += sc / ladder_n;
                    if (k == ladder_n - 1) lt = sc;
                }
                snprintf(ladc, sizeof ladc, "%.2f/%.2f", ls, lt);
            }
        }
        if ((g + 1) % o.every == 0) {
            CK(cudaMemcpy(hall + (size_t)hall_next * NW, pop + (size_t)champ * NW, NW * sizeof(float), cudaMemcpyDeviceToDevice));
            hall_next = (hall_next + 1) % o.cap;
            hall_n = std::min(hall_n + 1, o.cap);
        }
        choose<<<(o.pop + 255) / 256, 256>>>(rank, o.pop, o.elite, o.seed, g, parent);
        breed<<<(unsigned)(((size_t)o.pop * NW + 255) / 256), 256>>>(pop, parent, o.pop, o.elite, o.sigma, o.seed, g, next);
        std::swap(pop, next);
        CK(cudaGetLastError());

#ifdef WORLD
        printf("%d\t%.3f\t%.3f\t%.3f\t%.1f\t%.0f\t%d\t%s\t%s\t%.3f/%.3f\t%.2f\t%.3f\n", g, best, mean, ms / 1000.0, sps / 1e6, gfl, hall_n, yard, ladc,
               pill_taken, pill_killed, shots, hit_rate);
#else
        printf("%d\t%.3f\t%.3f\t%.3f\t%.1f\t%.0f\t%d\t%s\t%s\n", g, best, mean, ms / 1000.0, sps / 1e6, gfl, hall_n, yard, ladc);
#endif
        fflush(stdout);
        if (out) {
#ifdef WORLD
            fprintf(out, "%d\t%.4f\t%.4f\t%.4f\t%.0f\t%.1f\t%d\t%.4f\t%.4f\t%.4f\t%.4f\t%.4f\t%.4f\t%.4f\t%.3f\t%.4f\n", g, best, mean, ms / 1000.0, sps, gfl, hall_n, yw, yd, yl, ls, lt,
                    pill_taken, pill_killed, shots, hit_rate);
#else
            fprintf(out, "%d\t%.4f\t%.4f\t%.4f\t%.0f\t%.1f\t%d\t%.4f\t%.4f\t%.4f\t%.4f\t%.4f\n", g, best, mean, ms / 1000.0, sps, gfl, hall_n, yw, yd, yl, ls, lt);
#endif
            fflush(out);
        }
    }
    CK(cudaDeviceSynchronize());
    printf("# %d generations in %.1f s\n", o.gens, now() - t_start);

    if (!o.exp.empty()) {
        // The elite keep their places, best first: after the last breed
        // the champion is individual 0.
        std::vector<float> w(NW);
        CK(cudaMemcpy(w.data(), pop, NW * sizeof(float), cudaMemcpyDeviceToHost));
        FILE* f = fopen(o.exp.c_str(), "wb");
        fwrite(w.data(), 4, NW, f);
        fclose(f);
        printf("# exported the champion to %s (%d weights)\n", o.exp.c_str(), NW);
    }
    if (!o.exam.empty()) {
        // The exam: the final champion (individual 0) against the yardstick
        // and each milestone, --exam-eps duels each, on seeds of its own.
        // A line a match: what, wins, draws, losses, duels.
        FILE* f = fopen(o.exam.c_str(), "w");
        fprintf(f, "opponent\twin\tdraw\tloss\tduels\n");
        float wdl[3];
        int n = std::max(1, o.exam_eps / o.eps) * o.eps;
        match(pop, 1, 0, o.exam_eps, o.seed ^ 0xe8a3u, gen0 + o.gens, wdl);
        fprintf(f, "yardstick\t%.4f\t%.4f\t%.4f\t%d\n", wdl[0], wdl[1], wdl[2], n);
        // The newest milestone against the yardstick on the same seeds, so a champion's step over it is a
        // difference of two reads of the same duels (yardstick@NAME; a reader of rungs leaves it out).
        if (ladder_n) {
            float nw[3];
            match(ladder + (size_t)(ladder_n - 1) * NW, 1, 0, o.exam_eps, o.seed ^ 0xe8a3u, gen0 + o.gens, nw);
            fprintf(f, "yardstick@%s\t%.4f\t%.4f\t%.4f\t%d\n", names[ladder_n - 1].c_str(), nw[0], nw[1], nw[2], n);
        }
        for (int k = 0; k < ladder_n; k++) {
            match(pop, 2, k, o.exam_eps, o.seed ^ 0xe8a3u, gen0 + o.gens, wdl);
            fprintf(f, "%s\t%.4f\t%.4f\t%.4f\t%d\n", names[k].c_str(), wdl[0], wdl[1], wdl[2], n);
            printf("# exam: %s %.3f/%.3f/%.3f\n", names[k].c_str(), wdl[0], wdl[1], wdl[2]);
        }
        fclose(f);
        printf("# exam written to %s (%d milestone(s))\n", o.exam.c_str(), ladder_n);
    }
#ifdef WORLD
    if (!o.gauntlet.empty()) {
        // The final champion through the gauntlet, and the reference (the newest milestone) on the same runs.
        std::vector<std::pair<std::string, std::vector<float>>> nets(1);
        nets[0].first = "champion";
        nets[0].second.resize(NW);
        CK(cudaMemcpy(nets[0].second.data(), pop, NW * sizeof(float), cudaMemcpyDeviceToHost));
        for (auto& path : split(o.gauntlet_ref)) {
            std::vector<float> w; std::string note;
            if (read_champion(path, w, &note)) nets.push_back({base_of(path), w});
            else printf("# gauntlet reference %s: not a champion of this net, left out\n", path.c_str());
        }
        run_gauntlet(gauntlet_files(o.gauntlet), nets, o.gauntlet_runs, o.gauntlet_seed, o.gauntlet_out);
    }
#endif
    if (!o.save.empty()) {
        // SAVED WHOLE OR NOT AT ALL (orrery's plan, Q5: the heat hold switches machines off, and a cut gives no
        // warning; a state written in place and cut short was an island's only copy, about 14 hours of a card's work):
        // the state goes to SAVE.part, is flushed to the disk, the state before is kept as SAVE.prev (a hard link, so
        // SAVE is never missing), and SAVE.part is renamed over SAVE in one step.
        const std::string part = o.save + ".part", prev = o.save + ".prev";
        FILE* f = fopen(part.c_str(), "wb");
        if (!f) { fprintf(stderr, "crucible: cannot write %s\n", part.c_str()); return 1; }
        size_t put = 0, want = 0;
        // A world net writes v3, with its shape. The others keep writing v2:
        // the fleet's islands are sent this source with every segment, and a
        // v2 state is one the program before this one could still load, so a
        // step back loses no island's generations. Their shape is still found
        // from the size alone.
#ifdef WORLD
        int hdr[11] = {0x63727533, NW, o.pop, o.cap, gen0 + o.gens, hall_n, hall_next, NIN, H, NOUT, ATTEND ? 3 : 1};
        put += fwrite(hdr, sizeof(int), 11, f) * sizeof(int); want += sizeof(hdr);
#else
        int hdr[7] = {0x63727532, NW, o.pop, o.cap, gen0 + o.gens, hall_n, hall_next};
        put += fwrite(hdr, sizeof(int), 7, f) * sizeof(int); want += sizeof(hdr);
#endif
        std::vector<float> h((size_t)o.pop * NW);
        CK(cudaMemcpy(h.data(), pop, pop_b, cudaMemcpyDeviceToHost));
        put += fwrite(h.data(), 4, h.size(), f) * 4; want += h.size() * 4;
        h.resize((size_t)o.cap * NW);
        CK(cudaMemcpy(h.data(), hall, hall_b, cudaMemcpyDeviceToHost));
        put += fwrite(h.data(), 4, h.size(), f) * 4; want += h.size() * 4;
        bool ok = put == want && fflush(f) == 0 && fsync(fileno(f)) == 0;
        ok = fclose(f) == 0 && ok;
        if (!ok) {
            fprintf(stderr, "crucible: %s was not written whole (%zu of %zu bytes); %s is as it was\n", part.c_str(), put, want, o.save.c_str());
            unlink(part.c_str());
            return 1;
        }
        unlink(prev.c_str());
        link(o.save.c_str(), prev.c_str());                 // none on the first save: nothing to keep
        if (rename(part.c_str(), o.save.c_str()) != 0) { fprintf(stderr, "crucible: cannot rename %s to %s\n", part.c_str(), o.save.c_str()); return 1; }
        std::string dir = o.save.find('/') == std::string::npos ? "." : o.save.substr(0, o.save.rfind('/'));
        int dfd = open(dir.empty() ? "/" : dir.c_str(), O_RDONLY);
        if (dfd >= 0) { fsync(dfd); close(dfd); }          // the rename itself on the disk
        printf("# saved %s: the population and the hall of fame, generation %d\n", o.save.c_str(), gen0 + o.gens);
    }
    if (out) fclose(out);
    return 0;
}
