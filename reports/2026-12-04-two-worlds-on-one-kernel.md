# Two Worlds on One Kernel: CUDA 12.9 on Alpine Linux through an Ubuntu Shim of glibc, and What It Is For

*Paul Richeson · Lab Report — IEEE Format · 4 December 2026*

Paul Richeson, treadcore.org; Claude Code (Claude Opus 5.5) as the pair, on the Mac. Copyright (c) 2026 Paul Richeson. MIT licensed, as orrery and treadcore.

Companions:
- `tools/alpine-cuda.sh`, the install;
- `tools/report/shim_diagrams.py`, which draws this report's twelve pictures, five of them animated;
- *Alpine CUDA Mode* [1], the step-by-step record with every command;
- *Every Test, and What It Says About the Nets* [2], the tests one by one;
- *Where the Tank Looks* [3], attention and the census.

The logs are kept as an archive in `docs/alpine-cuda/logs/`.

**How to read it.** Every section is told three times:
- **Pass 1, like you're five:** what it is, in everyday words.
- **Pass 2, the working picture:** how it works, for someone who runs computers.
- **Pass 3, the exact mechanism:** the names, versions and numbers, for someone who will build it again.

The sections go outside in: from the goal and the fleet down to one multiply-add on the card.

## Abstract

On 4 December 2026, saskatchewan's RTX 4060 Ti, the fleet's fourth NVIDIA card and its newest, began computing for treadcore. It did so under Copal's Alpine Linux, which NVIDIA's CUDA does not support: Alpine is built on musl, and CUDA's programs need glibc.

The card was brought up in two halves:
- **The kernel's half is native.** NVIDIA's open kernel module, 595.45.04, was compiled on the machine for Alpine's own kernel, with its GSP firmware and device files.
- **The user's half is borrowed.** Ubuntu 24.04.5's glibc, CUDA 12.9 and the driver's libraries live in a folder. bubblewrap makes that folder the root for one program at a time, so a glibc program runs on a musl machine. This is the "Ubuntu shim of libc".

It took four install runs and two fixes, one boot and one test. Then:
- a CUDA program added a million pairs on the card without an error;
- a job filled 15.18 GiB of its 16 GB and checked 1.93 trillion words, none wrong;
- the census played the anchor net through all 24 gauntlet files exactly as a Pascal card under Ubuntu does;
- a generation of training, 2,048 nets of 256 duels each, took 21.9 s against 37.7 to 63.2 s on the fleet's other three cards.

The sandbox costs 2.6 ms to start a program and nothing after. By the evening, saskatchewan's CPU threads were back in the queue, and its card was the lab for M6, a test of common random numbers in selection.

**The goal all this serves** is a trained net: a tank's brain that the fleet's islands evolve and an election makes a champion. Today that brain is a 71-48-48-6 MLP, 6,000 multiply-adds a step. On trial since the same evening is attention, ATTEND-plus, which lets the tank choose which senses to read.

This report explains each layer three times, lists the equipment, and draws it all, five pictures in motion.

!html(cuda-shim/d-001.html)

*Picture 1 (animated). Outside in: the fleet, saskatchewan, its two worlds on one kernel, the card, one SM, one thread, one step of the net, one multiply-add, each lit in turn. Under reduced motion it holds still.*

## I. What Was Asked

Paul, 4 December 2026, as saskatchewan's card and CPUs both took the fleet's work:

> "ok. i see it. now saskatchewan has GPU and CPU . great jobb. document. create visualizations. describe the importantance. Write IEEE of this amazing feat of getting Cuda starting from 12.9 converted on Alpine Linux using an Ubuntu Shim of libc . Describe in a outside in. eli5, tripple pass explanation IEEE style. List the equipment and the goal of getting a trained net, adding new features of attention and matrix math of nets. Be very visual. draw conceptual, and animate."

And, while it was being written: "publish this and all the write ups to documentation link from orreryq.com treadcore.org. also I see GPU does not sway pegged, is it compiling programs then running them. is this normal. what is this turn around." Section IX answers the second; Section XIII says where the reports are posted.

The request that began it, the same afternoon:

> "you do have my permission to use glibc or any nice to have for rendering and desktop environments. We want a minimal setup, would similear to that on Ubuntu with Cuda. But this will be newer, and different, but we want to have a fleet orchestrated Orrery Process."

## II. The Goal: a Trained Net

!html(cuda-shim/d-011.html)

*Picture 2. The goal: from the game, through the fleet and the election, to a trained net. The MLP now, attention on trial, and this card's part.*

**Pass 1, like you're five.** We are teaching toy tanks to play a game. Nobody writes down the moves. Instead, thousands of tank brains play each other, and the best become the parents of the next ones. Every so often a judge tests the best brain on a set of hard puzzles, and if it passes them all and plays better than the champion, it becomes the new champion. A trained net is a brain that has won that way. A graphics card makes the games go fast, and a faster card means more games, so better brains sooner.

**Pass 2, the working picture.**
- **The game** is treadcore, a tank game. Its fast twin on the graphics card is crucible, which plays treadcore's rules as duels and small scenarios.
- **The fleet's GPU islands** each keep a population of 2,048 nets. Each generation, every net plays 256 duels, and the top quarter are kept and copied with small random changes. That is evolution, not backpropagation.
- **orrery's planner** reads each island's milestones and elects one to the world ladder only if it holds every one of 24 gauntlet floors and steps forward on a yardstick.
- **The net is a matrix machine:** each step it multiplies 71 senses through two layers of 48 units to 6 answers (Section X).
- **The new feature on trial is attention**, which lets the net choose which senses to read each step (Section XI).
- **This card's part:** it is the fastest of the four and gives the same answers, so it can run tests beside the training line, and later train in it.

**Pass 3, the exact mechanism.**
- **The champion:** M0083, the world ladder's since 30 November. It is the anchor every change is read against (Paul's D1).
- **The training line:** three Pascal islands (boburner, whitewolf, calber), each segment 100 generations.
- **On trial:** ATTEND-plus on boburner since 19:54 on 4 December (segment 2337, pinned source `attend-1`).
- **The new card's first work:** M6 on saskatchewan, two training runs from the same copy of the NEAR home (whitewolf's state at generation 276,000). One draws dice as training does today; the other uses common random numbers. 200 generations each, from 20:12.

## III. Outside In

**Pass 1, like you're five.** Picture a city (the fleet), a house in it (saskatchewan), two families living in the house who share one front door (the two worlds and their one kernel), a workshop in the basement (the graphics card), and in the workshop thousands of tiny workers (threads). Each worker plays one game of tanks. In each game, the tank's brain does one small sum over and over, a number times a number plus another. Picture 1 zooms from the city to that one sum.

**Pass 2, the working picture.**

| Level | What it is | What happens at this level |
|---|---|---|
| the fleet | nine Linux machines and the Mac that directs them | the queue hands out jobs; the planner elects champions |
| saskatchewan | one machine, Copal's Alpine Linux | 24 CPU threads in the queue; the card in the lab |
| two worlds, one kernel | Alpine (musl) outside, Ubuntu (glibc) in a folder | a CUDA program runs in the folder, on Alpine's kernel |
| the card | RTX 4060 Ti, 16 GB | 524,288 duels a generation at once |
| one SM | one of the card's 34 multiprocessors | two blocks of 256 threads, sharing 48 KB of memory for the nets |
| one thread | one duel | two tanks, up to 1,200 steps of 0.1 s |
| one step of the net | the tank decides | 71 senses in, 6 answers out |
| one multiply-add | the smallest unit of the work | a weight times a sense, added on: 6,000 of them a step |

*Table I. Picture 1's levels.*

**Pass 3, the exact mechanism.** The card runs crucible's play kernel as 2,048 blocks of 256 threads, one block per member and one thread per duel. Two blocks fit on each SM: 128 registers a thread, so 2 × 256 × 128 = 65,536, an SM's whole register file. Each thread keeps its arena in registers and local memory. The member's net and its opponent's sit in the block's shared memory: 6,102 floats each, both within 48 KB. On the 4060 Ti, the kernel computed 23.2 million net steps a second, 278 GFLOP/s of the net's arithmetic (the pilot's first generation, `gens.tsv`).

## IV. The Equipment

**Pass 1, like you're five.** These are the computers and the parts inside them. One has the newest graphics card. The others have older ones, or only processors.

**Pass 2, the working picture.** Four NVIDIA cards do the GPU training. Nine CPU machines run treadcore's CPU training and tests, and the Mac directs it all. saskatchewan is the only machine with both a modern card and many threads, and the only CUDA machine running Alpine.

| Machine | Processor | Threads | Memory | Card | System | Its part |
|---|---|---|---|---|---|---|
| **saskatchewan** | Intel Core i7-13700F | 24 | 63 GB | **RTX 4060 Ti 16 GB** (AD106, Ada, sm_89, 34 SMs) | Copal's Alpine 3.24.4, linux-lts 6.18.66 | CPU lanes; the card: the lab, M6 |
| boburner | AMD Ryzen 7 3700X | 16 | 31 GB | GTX 1070 Ti 8 GB (GP104, Pascal, sm_61, 19 SMs) | Ubuntu 24.04, driver 580 | GPU island: the ATTEND trial; CPU lanes |
| whitewolf | Intel Core i7-6700K | 8 | 63 GB | GTX 1080 8 GB (GP104, sm_61, 20 SMs) | Ubuntu 24.04, driver 580 | GPU island: NEAR home; CPU lane |
| calber | Intel Core i7-9700F | 8 | 63 GB | GTX 1080 Ti 11 GB (GP102, sm_61, 28 SMs) | Ubuntu 24.04, driver 580 | GPU island: NEAR home; CPU lane |
| bosporus | Intel Xeon E5645 | 24 | 47 GB | — | Alpine 3.24.4 | CPU lane (woken by its packet) |
| jaguaribe | Intel Xeon X5670 | 24 | 47 GB | — | Alpine 3.24.4 | CPU lane |
| columbia | Intel Core i3-N300 | 8 | 31 GB | — | Alpine 3.24.4 | CPU lane |
| nasser | Intel Core i3-2310M | 4 | 8 GB | — | Alpine 3.24.4 | CPU lane |
| the Mac | — | — | — | — | macOS | Orrery, the queue's keeper and planner |

*Table II. The fleet, from each machine's own probe (`machines.json`), 4 December 2026. The Mac mini and xinanjiang also take CPU jobs.*

**Pass 3, the exact mechanism.** The software that makes saskatchewan's card work:

| Layer | Component | Version |
|---|---|---|
| kernel | linux-lts (Alpine) | 6.18.66 |
| kernel module | NVIDIA open GPU kernel modules, Alpine's `nvidia-src` (testing) [4], [5] | 595.45.04 |
| module builder | akms [6], with Alpine's gcc | 0.3.0, gcc 15.2 |
| firmware | GSP firmware, `gsp_ga10x.bin`, cut from NVIDIA's `.run` (sha256 checked) | 595.45.04 |
| sandbox | bubblewrap [7], not setuid; Linux namespaces [8] | 0.12.0 |
| the shim's root | Ubuntu Base [9], sha256 pinned | 24.04.5, glibc 2.39 |
| compilers | CUDA toolkit [10] (nvcc, cicc, ptxas) and Ubuntu's g++ | 12.9 (nvcc 12.9.86), g++ 13.3 |
| driver user space | libcuda, nvidia-smi, from NVIDIA's `.run` | 595.45.04 (driver CUDA 13.2) |
| the program | crucible, built for sm_89, 6.4 MB | treadcore main |

*Table III. Alpine CUDA mode's parts. The card's memory: 16,380 MiB GDDR6 on a 128-bit bus, rated 288 GB/s; its power limit 165 W.*

## V. Two Worlds on One Kernel

!html(cuda-shim/d-002.html)

*Picture 3. Two worlds on one kernel: Alpine's musl world and Ubuntu's glibc world in a folder, joined by bubblewrap and sharing linux-lts 6.18.66. The card is reached from both through `/dev/nvidia0`.*

**Pass 1, like you're five.** Two families live in one house. One speaks Alpine and one speaks Ubuntu. They have different furniture and different rules. The Ubuntu family's tools, which include the ones that talk to the graphics card, only work in their own rooms. So we gave the Ubuntu family a room of their own inside the house, a folder. When an Ubuntu tool needs to work, it steps into that room. Both families share the same front door and the same basement: the kernel, and the card behind it.

**Pass 2, the working picture.**
- **A Linux system is a kernel plus a userland:** the C library, the shell, the tools and the package manager.
- **Alpine's userland is built on musl.** CUDA's programs, NVIDIA's libcuda and nvcc, are built for glibc. They ask for glibc's loader, `/lib64/ld-linux-x86-64.so.2`, which Alpine does not have. On Alpine they cannot even start: "cannot execute: required file not found".
- **Rather than port them, they run in Ubuntu's own userland,** unpacked into `/opt/cuda-root` and kept by Ubuntu's own `apt`.
- **bubblewrap makes that folder `/` for one program.** It uses the kernel's mount namespaces, so the program sees Ubuntu's files and runs with Ubuntu's glibc, while the kernel underneath is still Alpine's.
- **Neither package manager sees the other's files.**
- **This is encapsulation, not emulation.** Nothing is translated, and every instruction runs on the CPU as it is. Flatpak runs its applications the same way [11].

**Pass 3, the exact mechanism.** `cuda-run COMMAND` is a short shell script:
- **Its root:** `bwrap --ro-bind /opt/cuda-root /` for the sandbox, read-only.
- **What it binds in from the machine:** `/dev` (the card's device files among it), `/proc`, `/sys`, `/home`, `/tmp`, `/mnt`, the user's home, `resolv.conf`, `hosts`, `passwd` and `group`.
- **Its environment:**
  - `PATH` begins with `/opt/nvidia/595.45.04/bin` and `/usr/local/cuda/bin`;
  - `LD_LIBRARY_PATH` is the driver folder that matches `/sys/module/nvidia/version`;
  - `--die-with-parent` is set.
- **What it leaves alone:** it makes no PID namespace, so the queue's process-group kill still reaches every process of a job.

From the outside, the same `nvcc` fails, because Alpine has no `/lib64/ld-linux-x86-64.so.2`. Through `bwrap --ro-bind /opt/cuda-root /` it prints "Cuda compilation tools, release 12.9, V12.9.86" and finds "GLIBC 2.39".

The costs:
- **Starting a program:** 3.4 ms through `cuda-run` against 0.8 ms plain, measured over 50 starts.
- **Disk:** `/opt/cuda-root` 1.5 GB, of which CUDA 12.9 is 344 MB, and 2.0 GB of cached downloads.

## VI. The Kernel's Half

!html(cuda-shim/d-003.html)

*Picture 4. The kernel's half: NVIDIA's open module compiled on the machine, its firmware, and the device files made at boot.*

**Pass 1, like you're five.** The house's front door needs a special lock that fits the graphics card. NVIDIA gives out the plans for that lock, and we built it ourselves, in the house, with the house's own tools. The card also has a little brain of its own that needs its own instructions to wake up. We took those from NVIDIA's package and put them where the card looks for them.

**Pass 2, the working picture.**
- **The driver has two parts.** The kernel module lives inside the kernel. The user libraries live in the shim.
- **The module is NVIDIA's open-source one** (Turing and later only, so the 4060 Ti qualifies), packaged by Alpine and compiled on the machine for Alpine's exact kernel.
- **The card's GSP, its own small processor, needs firmware** that Alpine does not ship. It came out of NVIDIA's installer.
- **A boot service loads the module and makes the device files** that programs open to reach the card. It blocks nouveau, the open driver that would otherwise take the card. It also rebuilds the module after a kernel upgrade.
- **The price of nouveau being blocked:** the screen is text only. Copal's desktop autostart is set aside, and tty1 now starts copal-tm, the task manager.

**Pass 3, the exact mechanism.**
- **The module:** `apk add linux-lts-dev akms nvidia-src@testing`, the `@testing` tag being needed because the package sits in edge's testing repository. akms 0.3.0 builds `nvidia.ko`, `nvidia-uvm.ko`, `nvidia-modeset.ko` and `nvidia-drm.ko` for 6.18.66-0-lts.
- **A trap in Alpine's build recipe:** it passes no `SYSSRC`, so NVIDIA's Makefile builds for `uname -r`. Build after the boot into the new kernel; the boot service rebuilds when the running kernel has no module.
- **The firmware:** `NVIDIA-Linux-x86_64-595.45.04.run` (sha256 cd496549…8f5e) is a makeself archive whose payload starts at line 1019, zstd-compressed. `gsp_ga10x.bin` and `gsp_tu10x.bin` go to `/lib/firmware/nvidia/595.45.04/`.
- **The service:** OpenRC's `alpine-cuda` runs `alpine-cuda-boot`. It loads `nvidia` and `nvidia-uvm` and makes the device files with `mknod -m 666`:
  - `/dev/nvidiactl`, 195,255;
  - `/dev/nvidia0`, 195,0;
  - `/dev/nvidia-uvm` and `-tools`, the major taken from `/proc/devices`.

  It logs each boot to `/var/lib/alpine-cuda/boot.log`. That log cannot go in `/var/log`, because Copal keeps `/var/log` in memory and a boot empties it.
- **Blocking nouveau:** `/etc/modprobe.d/alpine-cuda.conf` has `blacklist nouveau`, `options nouveau modeset=0` and `install nouveau /bin/false`.
- **At the first boot:** "nvidia 595.45.04 loaded on 6.18.66-0-lts, 1 card(s)", at 03:06:29 UTC.

## VII. The Shim: How a Call Crosses

!html(cuda-shim/d-004.html)

*Picture 5 (animated). A call travelling down: from crucible in the glibc world, through libcuda, across the one door, an ioctl, into Alpine's kernel and onto the card.*

**Pass 1, like you're five.** When the tank program wants the card to do some work, it writes a note. The note goes to the card's helper in the Ubuntu room (libcuda). The helper slips it under the one door both families share (the kernel). On the other side, Alpine's lock (the module) reads it, and the card's little brain (the GSP) hands the work to its thousands of workers.

**Pass 2, the working picture.**
- **Only two things must agree across the border:** the driver's user library (libcuda) and the kernel module must be exactly the same version. That pair is the whole contract.
- **The script keeps one folder of libraries for each driver version** and picks the one that matches the module loaded. So an upgraded driver waiting for its boot breaks nothing.
- **Everything else crosses by a system call,** an ioctl on `/dev/nvidia0`. The kernel does not care which userland made it.

**Pass 3, the exact mechanism.**
- **The path:** crucible calls the CUDA runtime (`cudart` 12.9, linked in). The runtime calls the driver API in `libcuda.so.595.45.04`, loaded from `/opt/nvidia/595.45.04/lib` through `LD_LIBRARY_PATH`. The driver API issues ioctls on `/dev/nvidiactl` and `/dev/nvidia0`, and the module services them. The GSP firmware runs the card's resource manager. The play kernel then runs on 34 SMs: 4,352 CUDA cores.
- **Two versions meet here.** The driver reports CUDA 13.2. The runtime is 12.9, the same toolkit as the Pascal islands, so one source builds one way everywhere.
- **A mismatched pair fails loudly.** A libcuda of another version would refuse with "driver/library version mismatch". `cuda-run` checks first, and says "the module loaded is X and /opt/cuda-root has no user space for it".

## VIII. Getting There: Four Runs, Two Bugs, One Boot

!html(cuda-shim/d-005.html)

*Picture 6. The evening as a timeline: four install runs and their two bugs, the boot, the test, the full card, two cards agreeing, and full tilt.*

**Pass 1, like you're five.** We tried four times. The first time, the Ubuntu room's checker could not write its notes, because the room's scrap paper belonged to someone else. We fixed that. The third time, a signpost in the Ubuntu room pointed somewhere that only makes sense inside the room, and we read it from outside. We fixed that too. The fourth time it all went in. Then the house restarted, and the card answered.

**Pass 2, the working picture.**
- **Bug 1, the sandbox's `/tmp`.** apt checks a repository's signature as its own unprivileged user. The sandbox's fresh `/tmp` belonged to root, so every repository read as "not signed". The fix gives that `/tmp` the mode every `/tmp` has, 1777.
- **Bug 2, a link read from the wrong side.** NVIDIA's packages make `/usr/local/cuda` a link to `/etc/alternatives/cuda`, an absolute path. Seen from Alpine, it points at nothing. The script asked "is it there?", got no, and tried to make a link that already existed. The fix counts a link as there.
- **Both bugs were the same kind:** right inside the sandbox, and wrong across its edge.

**Pass 3, the exact mechanism.** The runs, from the log (`docs/alpine-cuda/logs/alpine-cuda.log`, 679 lines; *Alpine CUDA Mode*'s Table II):

| Run | What happened | Fix |
|---|---|---|
| run 1 (02:55 UTC) | the GSP firmware placed; `apt-get update`: "Couldn't create temporary file /tmp/apt.conf.…" | `--perms 1777 --tmpfs /tmp` (2c11b45) |
| run 2 (02:58:32) | cut off five seconds in | — |
| run 3 (02:58:37) | 68 packages new and 5 upgraded (glibc to 2.39-0ubuntu8.12, g++ 13.3, ca-certificates, CUDA 12.9); then `ln: failed to create symbolic link '/opt/cuda-root/usr/local/cuda': File exists` | `[ -e ] \|\| [ -L ]` (cc07095) |
| run 4 (03:01:35) | libcuda and friends, `cuda-run`, the modprobe file, the boot service: "Boot to take it up" | — |

*Table IV. The install's runs. Each run resumed where the last stopped: the downloads and installs were checked, not redone.*

## IX. What the Card Does, and Why It Is Not Always at 100%

!html(cuda-shim/d-006.html)

*Picture 7 (its bars pulse). A generation's play on each of the fleet's four cards: the 4060 Ti at 21.9 seconds.*

!html(cuda-shim/d-007.html)

*Picture 8. The card's memory as memfill held it, and the minute's numbers.*

!html(cuda-shim/d-010.html)

*Picture 9 (animated, a sketch). A generation's members: the top quarter pulse as the parents.*

**Pass 1, like you're five.** The new card is the fastest worker in the workshop: it finishes a round of games in a third of the time the slowest card takes. We filled its whole memory and checked every bit, and nothing was wrong. And when it played the same games as an old card, it got the same results.

Paul asked why it is not busy all the time. The card does its work in rounds. Between rounds, the computer's processor has to pick the winners and make the next tanks, and before the very first round someone has to write the card's instructions. That writer is the compiler you saw, cicc. While those things happen, the card waits.

**Pass 2, the working picture.**
- **Speed.** The same population (whitewolf's, at generation 276,000) played a generation in a median of 21.9 s on the 4060 Ti, against 52.6 s on whitewolf's GTX 1080. That is 2.4 times the pace, and 2.9 times the GTX 1070 Ti's.
- **The memory.** 15,694 of 16,380 MiB were in use, 96%, written and read 473 times in a minute: 245 GB/s written, 269 read.
- **The answers.** The census on the 4060 Ti matched boburner's GTX 1070 Ti on all 24 files for the anchor, and within a tenth of the error for the variants.
- **The duty cycle.** A training block on this card has three phases:
  1. **The build:** cicc and ptxas compile crucible on the CPU, alone, with the card idle.
  2. **The generations:** about 22 s of the card at 100%, then a few seconds of CPU work (breeding the next population, the yardstick every tenth generation).
  3. **The end:** the gauntlet, then saving the 150 MB state.
- **The cost of a shared CPU.** At about 20:18 the card sat at 0% for a whole minute. cicc was compiling run A2's crucible on one CPU thread, while the queue's CPU jobs had saskatchewan at a load of 47 on its 24 threads. The compile, about 3 minutes on a quiet machine, took 7 minutes 14 seconds (20:12:16 to 20:19:30). Once training began, the generations played in 21.8 and 25.6 s, as on a quiet machine: the load stretches the CPU's phases, not the card's. It is normal, and it is the price of using the machine's CPUs and its card at once.

**Pass 3, the exact mechanism.**
- **The pilot's run A:** 10 generations, the build included, in 407 s on an unloaded machine.
  - Generation play times: 25.5, 21.7, 21.1, 20.7, 23.3, 20.4, 22.1, 23.6, 23.0 and 21.3 s; median 21.9.
  - The rest, about 35 s, is the yardstick exam, the gauntlet, and loading and saving the state.
  - The build is cicc 136.8 s and ptxas 32.2 s of 173 s (`nvtime-1.txt`). cicc is single-threaded.
- **Two remedies, neither yet applied to the queue:**
  1. **Build once per machine.** B2 was given A2's compiled program at 20:19:59, as soon as A2 started training, so it skips its compile.
  2. **Let the lab's CPU work win over the queue's.** A `nice -n 10` wrap on saskatchewan's two CPU lanes would do it; the queue already supports a host's `wrap` (Paul's to decide).

  The Pascal islands have the same three phases. A segment is 100 generations, so its build and save are a smaller share.

## X. The Matrix Math of the Net

!html(cuda-shim/d-008.html)

*Picture 10 (animated). The matrix times the vector: one row of weights meets the senses, a unit lights, and the band moves down. Drawn 8 × 12 of the real 48 × 71.*

**Pass 1, like you're five.** The tank's brain is a big table of numbers. Each step, the tank reads 71 numbers about the world: how far the walls are, where the enemy is, its own speed. For each of 48 "thinking cells", it multiplies each of those 71 numbers by the cell's own number from the table, adds them all up, and squashes the total to between −1 and +1. That makes 48 new numbers. It does the same again with another table, and then once more to get 6 answers: turn, speed, fire, and so on. Learning means changing the numbers in the tables.

**Pass 2, the working picture.** One layer is y = tanh(W·x + b):
- **x** is the 71 senses;
- **W** is a 48 × 71 matrix of weights;
- **b** is 48 biases;
- **tanh** squashes each sum to between −1 and 1.

The net is three such layers: 71 → 48 → 48 → 6.
- **No gradients.** Training does not use them. A child net is its parent's matrices with small Gaussian noise added, σ 0.03, and selection keeps what plays better.
- **The net works as switches.** In M0083, 97.5% of the hidden units sit at ±1, so a small change in a sense either flips a unit or does nothing. That is why a sense measured 50% off costs the anchor: E2 in [2].

**Pass 3, the exact mechanism.**
- **Per step:** 71×48 + 48×48 + 48×6 = 3,408 + 2,304 + 288 = **6,000 multiply-adds**, plus 102 biases. That is 6,102 weights, about 12,000 floating-point operations.
- **Per generation:** 2,048 members × 256 duels = 524,288 duels, each up to 1,200 steps, and both tanks may think.
- **On the 4060 Ti:** 23.2 million net steps a second, 278 GFLOP/s of the net's own arithmetic, out of the card's far larger peak. The rest of each step is the world: senses, the route, the rules, shells, pillboxes. That is why the play kernel is large and its compile is long.
- **Where the weights sit:** one member's weights and its opponent's in shared memory, 2 × 6,102 floats in 48 KB. The weights of one member are read by all 256 of its threads.

## XI. Attention: the New Feature

!html(cuda-shim/d-009.html)

*Picture 11 (animated, a sketch). Four heads each weigh the tank's sense tokens differently. The numbers are ATTEND-plus's.*

**Pass 1, like you're five.** Today's brain looks at everything the same way every time, and each of its feelers is wired to its own place. With attention, the tank first asks "what matters right now?" and gives more of its thinking to that: the enemy when it is close, the wall when it is about to hit one. It has four ways of asking at once, like four eyes that each look for something different.

**Pass 2, the working picture.**
- **Senses become tokens.** The senses are grouped into 23 tokens, each carrying its bearing, plus 8 remembered moments.
- **Each head asks.** For each of 4 heads, the net makes a query from its state and scores every token against it.
- **Softmax turns the scores into shares** that add to one.
- **The read is a mix.** The head reads a weighted mix of the tokens' values.

Because a token carries its bearing, a ray read in a different slot means the same thing. That is the failure E3 found in the MLP, turned around.

**Pass 3, the exact mechanism.** ATTEND-plus [3], [12]:
- **Size:** latent dimension 8, absorbed queries, QK-normalisation with a temperature gene in Paul's range of 1 to 16, starting at 4. 8,298 genes against the MLP's 6,102, and about 8,244 multiply-adds a step.
- **Arithmetic:** the online softmax [13] and bearings by recurrence.
- **Its start:** generation 0 is M0083 itself, its matrix expanded with the heads' columns at zero. On the card it played all 24 gauntlet files exactly as M0083 (A5), matched the reference `attend.py` within 1.92e-6 (A4), and costs 1.36 times a generation (A6).
- **The trial (T1):** running on boburner since 19:54 on 4 December. T2 compares it with NEAR at equal generations.

## XII. Why It Matters

!html(cuda-shim/d-012.html)

*Picture 12. Why it matters, in six parts.*

**Pass 1, like you're five.** We got the fastest worker to join the team without rebuilding its house, and it does the same work the same way as the others. It can help with the training, and it can also try new ideas on the side without getting in anyone's way.

**Pass 2, the working picture.**
1. **A fourth card, and the fastest:** 21.9 s a generation against 37.7 to 63.2 s.
2. **Nothing reinstalled.** saskatchewan stays Copal's Alpine, with its CPU lanes, its radiation counters and its services. `alpine-cuda.sh revert` and a boot give the desktop back.
3. **The same answers.** The anchor plays the gauntlet identically on Ada under Alpine and on Pascal under Ubuntu, so results from either stand beside each other.
4. **A lab beside the line.** Tests like M6 run on it by hand without touching the queue or the islands.
5. **CPU and GPU together.** Its 24 threads are back in the queue while the card works.
6. **A pattern for the fleet.** Any glibc program can run on any musl machine this way: one folder, one script, the kernel shared.

**Pass 3, the exact mechanism.** Without the shim, the choice was Ubuntu on saskatchewan (`cuda-node.sh`, the fallback), giving up Copal there. With it:
- the module is Alpine's, built by akms and rebuilt at each new kernel by the boot service;
- the user space is Ubuntu's, upgraded by `alpine-cuda.sh upgrade`;
- the queue can use the card when Paul adds the lane: `machines.py cuda-lanes add saskatchewan` sets the host's `wrap` to `cuda-run`, so a job runs as `cuda-run bash -c JOB`.

## XIII. What Is Not Done, and Where This Is Posted

**What is not done:**
- **M6's result.** The long run is under way: 200 generations each, A2 and B2 alternating in blocks of 50.
- **ATTEND's result.** T1 began at 19:54; T2 reads it.
- **saskatchewan as a fourth island.** It waits on Paul's word (D10), after reading what the planner would do with a fourth card.
- **The kernel's own lines about the card** (`dmesg | grep NVRM`) are unread; they need root.
- **The `nice` wrap for saskatchewan's CPU lanes** (Section IX) is Paul's decision.

**Where it is posted.** This report and the evening's others are posted to orreryq.com (orrery's site, from `docs/`) and to treadcore.org (treadcore's `reports/`), as Paul asked:
- *Alpine CUDA Mode*;
- *Every Test, and What It Says About the Nets*;
- *Where the Tank Looks*;
- this report.

## Changes in this edition

- **First edition (4 December, 20:40).**

## References

[1] orrery, *Alpine CUDA Mode: an RTX 4060 Ti under Copal's Alpine*, lab report, 4 December 2026, fourth edition.

[2] orrery, *Every Test, and What It Says About the Nets*, lab report, 4 December 2026.

[3] orrery, *Where the Tank Looks: Attention, a Locked Generation, and a World for Every Tank*, lab report, 4 December 2026, fourth edition.

[4] NVIDIA, "NVIDIA Linux open GPU kernel module source," GitHub, release 595.45.04. https://github.com/NVIDIA/open-gpu-kernel-modules

[5] Alpine Linux, aports, `testing/nvidia-src`. https://gitlab.alpinelinux.org/alpine/aports/-/tree/master/testing/nvidia-src

[6] J. Jirutka, "akms: Alpine Kernel Module Support," version 0.3.0. https://github.com/jirutka/akms

[7] "bubblewrap: low-level unprivileged sandboxing tool," version 0.12.0. https://github.com/containers/bubblewrap

[8] M. Kerrisk, "namespaces(7)," Linux manual pages. https://man7.org/linux/man-pages/man7/namespaces.7.html

[9] Canonical, "Ubuntu Base 24.04.5," and its SHA256SUMS. https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/

[10] NVIDIA, "CUDA Installation Guide for Linux," CUDA 12.9. https://docs.nvidia.com/cuda/cuda-installation-guide-linux/

[11] Flatpak, "Flatpak: the future of application distribution," and its sandbox through bubblewrap. https://flatpak.org/

[12] A. Vaswani, N. Shazeer, N. Parmar, J. Uszkoreit, L. Jones, A. N. Gomez, Ł. Kaiser, and I. Polosukhin, "Attention is all you need," in *Proc. NeurIPS*, 2017, arXiv:1706.03762.

[13] M. Milakov and N. Gimelshein, "Online normalizer calculation for softmax," arXiv:1805.02867, 2018.
