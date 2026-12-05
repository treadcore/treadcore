# Alpine CUDA Mode: an RTX 4060 Ti under Copal's Alpine, NVIDIA's Open Module Compiled on the Machine, CUDA 12.9 in a glibc Sandbox

*Paul Richeson (@Micro) · Lab Report — IEEE Format · 4 December 2026 · fourth edition (the card answers)*

Paul Richeson, treadcore.org; Claude Code (Claude Opus 5.5) as the pair, on the Mac. Copyright (c) 2026 Paul Richeson. MIT licensed, as orrery.

Companions: `tools/alpine-cuda.sh`, the script this report records. `tools/machines.py` and `src/machines.rs` (the Machines screen's three Alpine CUDA recipes) and `tools/fleet-queue.py` (a host's `wrap`). `docs/cuda-node-lab-report.md` (the Ubuntu way, for the Pascal cards) and `docs/cuda-hybrid-lab-report.md` (one crucible source, CUDA 12 and 13) come before this one. Every command run as root also writes to `/var/log/alpine-cuda.log` on the machine.

---

## Abstract

saskatchewan has the fleet's fourth NVIDIA card: an RTX 4060 Ti 16 GB (AD106, Ada, compute 8.9). It had no driver, because the machine runs Copal, which is Alpine Linux, and NVIDIA's user-space driver is built for glibc while Alpine is musl. The fleet's other three cards are Pascal cards on Ubuntu 24.04. Paul asked for an honest effort to compile what is needed on Alpine, with Ubuntu as the fallback:

> "add this to orrery. an install upgrade to cuda script. and all the steps we use to deploy it. orrery whould have a fleet mangement screen where we can install the things to make this cuda. i just logged in, and am watching saskatchewan. tell me the commands. create a lab report about upgrading alpine with 4060 ti. Commands shown, summary of output snippts."

> "its ok. but provide a clear warning that the video display will be text only when Alpline Cuda mode manual compiles is on. you do have my permission to use glibc or any nice to have for rendering and desktop environments. We want a minimal setup, would similear to that on Ubuntu with Cuda. But this will be newer, and different, but we want to have a fleet orchestrated Orrery Process. Please document this. write lab reports. And Impliment all coding to change RTX 4060 TI on saskatchewan. Although if we fail, we might go to ubuntu, for now we make an honest effoect of compiling the needed items and enablilng the software to allow us to compile nvidia."

The approach splits the work in two. The kernel's half is NVIDIA's open kernel module [1], packaged by Alpine as `nvidia-src` in edge's testing repository [2]. It is compiled on the machine by akms [3] with Alpine's own gcc 15.2, for Alpine's linux-lts. The user's half is everything glibc: libcuda, nvidia-smi and nvcc. It lives in a sandbox at `/opt/cuda-root`, made from Ubuntu 24.04.5's base image [5] with CUDA 12.9 from NVIDIA's repository [6] and the driver's libraries from NVIDIA's own package [7]. bubblewrap [4] runs a command there, as the user who runs it, with the machine's `/home`, `/tmp` and `/dev` bound in.

**While the mode is on, saskatchewan's screen is text only** (Section IV). Everything else keeps working: ssh, the queue's lanes and the services.

By the time of writing, the module is built, 595.45.04 for 6.18.66-0-lts. It came after two failures that this report explains: a masked package, and a build aimed at the wrong kernel. The script that does the rest is written and staged on the machine. It is also a recipe on Orrery's Machines screen, with the warning shown before Apply. Its read-only check found the card, the kernel, the headers and the built module, and named what is missing: the firmware, the sandbox and the wrapper. Section IX lists what has not run yet: the boot into CUDA mode, the test, a census against the Pascal cards, and the queue lane, which is Paul's to add.

**The install (second and third editions).** Paul ran the install at 18:55. The kernel's half finished: NVIDIA's 420 MB package was downloaded and its sha256 checked, the archive was unpacked (110 files), and the GSP firmware was put in place. The user's half stopped at its first `apt-get update`, with every Ubuntu repository reported as "not signed". The cause was not missing certificates. It was the sandbox's `/tmp`. bubblewrap makes a fresh `/tmp` that only root can write to, while apt checks each repository's signature as its own user, `_apt`, through a temporary file in `/tmp`. One flag fixes it, proved on the machine's own bubblewrap (Step 5). The third run went through apt: 68 new packages and 5 upgraded, CUDA 12.9 among them, into the sandbox. It stopped on a second bug of the same kind: a link apt made, tested from Alpine's side, where it points at nothing (Step 6). The fourth run, at 19:01, installed CUDA mode (Step 7). Section III explains how Debian's apt comes to run on Alpine at all, and why the sandbox is encapsulation, not emulation (Table I). **At 19:06 saskatchewan booted into CUDA mode, and the card answers** (Step 8): NVIDIA's open module took it, a CUDA program compiled in the sandbox ran on it without an error, and crucible's island build compiled for sm_89 in 175 s. tty1 starts copal-tm, the task manager, in place of the desktop, and it was on the screen after the next boot (Step 9). A job the size of the card filled 15.18 GiB of it, 96% of its 16 GB, and checked nearly two trillion words in a minute with none wrong, at 245 GB/s written and 269 GB/s read (Step 10). **And it answers as a Pascal card does** (Step 11): census-anchor-1, run on it by hand, gives the anchor's 24 gauntlet files exactly as boburner's GTX 1070 Ti did, and its census within the noise.

## I. Why a Fourth Card, and Why Alpine First

The fleet trains crucible on three Pascal cards: calber's 1080 Ti, whitewolf's 1080 and boburner's 1070 Ti. All three are sm_61, on Ubuntu 24.04 with CUDA 12.9 and NVIDIA's 580 driver, which is the last series that serves Pascal. saskatchewan's 4060 Ti is a generation the open modules serve. With 16 GB, it has more memory than any of the three.

Ubuntu was the known road: `tools/cuda-node.sh` already names 26.04 and the 595 branch for a Turing-or-later card. It would mean reinstalling a machine that is a working Copal desktop and a fleet CPU node: 24 threads that run the queue's censuses. The Alpine road keeps the machine as it is and adds CUDA beside it. If it fails, nothing is lost but the attempt. `alpine-cuda.sh revert --all` takes it all away, and Ubuntu is still there to install.

## II. The Machine

Read on 4 December over ssh, as the user (`alpine-cuda.sh check` and orrery's probe):

| | |
| --- | --- |
| System | Alpine Linux 3.24.4 (Copal), x86_64; edge's testing repository tagged `@testing` |
| Processor | 13th Gen Intel Core i7-13700F, 24 threads; 63 GB memory |
| Card | `0000:01:00.0`, PCI id 10de:2805: NVIDIA AD106 [GeForce RTX 4060 Ti 16GB]. Ada, so the open modules serve it (they start at Turing, 0x1e00) |
| Kernel | linux-lts 6.18.66-0-lts since the boot at 15:28:29; headers there (`linux-lts-dev`) |
| Compiler | gcc (Alpine 15.2.0) |
| Display before | nouveau, with Hyprland and Xwayland on it; Copal starts the desktop on tty1 at login when `/etc/copal/autostart-desktop` exists |
| Firmware framebuffer | the kernel has `CONFIG_DRM_SIMPLEDRM=y`, `CONFIG_SYSFB_SIMPLEFB=y` and `CONFIG_FB_EFI=y`: the console has somewhere to go when nouveau does not load |
| Initramfs | `features="ata base ide scsi usb virtio ext4 nvme"`, no `kms`: nouveau is not loaded before the root file system, so a modprobe.d block is enough |
| bubblewrap | 0.12.0, not setuid; unprivileged user namespaces work (`bwrap --ro-bind / / --dev /dev --proc /proc true` succeeded as the user) |

## III. The Design: Two Halves

!html(alpine-cuda/d-001.html)

The split follows what each half needs. Diagram 1 shows it.

**The kernel's half has no glibc in it.** NVIDIA's open kernel modules are GPL/MIT C compiled against the kernel's headers. Alpine's `nvidia-src` ships the source, and akms builds it the way DKMS would, inside its own bubblewrap sandbox as an unprivileged user. Beside the module goes **GSP firmware**. The open module starts the card by loading `gsp_ga10x.bin` from `/lib/firmware/nvidia/VERSION/` [1]. Alpine's `linux-firmware-nvidia` carries nouveau's firmware (`ad106/` and the rest) but not the proprietary-driver GSP image for 595.45.04, which only NVIDIA's `.run` contains. The script cuts that out of the `.run` (sha256 checked). The module makes no device files itself, because on glibc systems a setuid helper does that. A small boot service makes them with `mknod`: `nvidiactl` is 195,255, `nvidia0` is 195,0, and `nvidia-uvm` takes the major `/proc/devices` gives it.

**The user's half is all glibc.** libcuda talks to the module through ioctls on those device files, and nvcc and its host compiler are ordinary Linux programs. Rather than port them, they run in a distribution they were built for. Ubuntu 24.04.5's base image (sha256 pinned from cdimage's SHA256SUMS) becomes `/opt/cuda-root`. In it, apt installs `g++`, `make` and two packages by name from NVIDIA's repository, `cuda-nvcc-12-9` and `cuda-cudart-dev-12-9`. The repository is reached by its keyring package, with the same sha256 pin as `cuda-node.sh`. **CUDA 12.9, not 13**, because that is what the three Pascal cards compile crucible with. The same toolkit on all four cards keeps one source compiling one way, and a census can then compare an Ada answer with a Pascal one.

**The halves must agree in one place, and exactly.** libcuda must be the version of the module loaded. A 595.45.04 module with any other libcuda refuses with "Driver/library version mismatch". The script therefore keeps each version's libraries in their own folder, `/opt/cuda-root/opt/nvidia/VERSION/`, and `cuda-run` picks the folder that matches `/sys/module/nvidia/version`. An upgraded driver waiting for its boot then breaks nothing: the old folder serves until the new module loads.

**`cuda-run COMMAND`** is a short shell script. It runs `bwrap` with the sandbox read-only as `/`. It binds in the machine's `/home`, `/tmp`, `/mnt`, `/var/tmp`, `/dev`, `/proc` and `/sys`, plus its `resolv.conf`, `hosts`, `passwd` and `group`. It sets `PATH` and `LD_LIBRARY_PATH` to the toolkit and the driver folder, and uses `--die-with-parent`. It makes no new session and no PID namespace, so the queue's process-group kill still reaches every process in a job. A `nvidia-smi` on the machine's own PATH calls it, so orrery's probe, copal-tm and the login banner read the card as they do on Ubuntu.

### Debian's apt on Alpine: two distributions, one kernel

Paul, watching the second install: "yes we get apt with massive install nice. its magic. so is this alpine with debian apt-get strange. explain this setup in the write up."

**It is not as strange as it looks.**
- **A distribution is mostly files and the tool that keeps them.** Alpine's are musl, BusyBox and `apk`. Ubuntu's are glibc, GNU's tools, and Debian's `dpkg` and `apt`; Ubuntu is built from Debian, which is why its package tool is `apt-get`.
- **The kernel is shared, not part of either.** Linux runs whatever programs it is given, whichever distribution's files they came from. saskatchewan has one kernel, linux-lts 6.18.66, and it is Alpine's.
- **`/opt/cuda-root` is a whole Ubuntu userland kept in one directory.** It is not a virtual machine: there is no second kernel and no emulation, so programs in it run on the same CPU and reach the same card at full speed. Nor is it a container system: there is no daemon, no image store, and no network of its own.
- **bubblewrap [4] makes that directory `/` for one process.** It uses the kernel's mount namespaces. apt, run that way (the script's `inside()`), installs into `/opt/cuda-root` and believes it is keeping a whole Ubuntu machine. Ubuntu's `update-alternatives`, `ldconfig` and the packages' own scripts all run there too.
- **Neither package manager can see the other's files.** apk keeps Alpine's root, including the kernel and NVIDIA's module. apt keeps `/opt/cuda-root`, with glibc, g++ 13 and CUDA 12.9.
- **Only a few things cross the edge:**
  - the kernel itself;
  - the device files `/dev/nvidia*`, through which Ubuntu's libcuda talks to Alpine's module;
  - and, for `cuda-run`, the machine's `/home`, `/tmp`, `/mnt` and network, so a job reads and writes where it would on Ubuntu.

The same arrangement is common elsewhere:
- **Flatpak** runs every desktop application this way, through bubblewrap, on a runtime that brings its own libc.
- **Steam's Linux runtime** runs games through bubblewrap the same way.
- **distrobox** puts one distribution's userland on another's machine.

What is unusual here is only which half lives where. The kernel's half is native, compiled on the machine for the kernel it runs, and the user's half is borrowed from the distribution NVIDIA builds for.

!html(alpine-cuda/d-002.html)

**The same file, from each side.** Before the reboot, the user's half was checked without root:

```
$ /opt/cuda-root/usr/local/cuda-12.9/bin/nvcc --version
bash: /opt/cuda-root/usr/local/cuda-12.9/bin/nvcc: cannot execute: required file not found
$ readelf -l /opt/cuda-root/usr/local/cuda-12.9/bin/nvcc | grep interpreter
      [Requesting program interpreter: /lib64/ld-linux-x86-64.so.2]
$ ls /lib64/ld-linux-x86-64.so.2
ls: cannot access '/lib64/ld-linux-x86-64.so.2': No such file or directory
$ bwrap --ro-bind /opt/cuda-root / --proc /proc --dev /dev --perms 1777 --tmpfs /tmp /usr/local/cuda/bin/nvcc --version
Cuda compilation tools, release 12.9, V12.9.86
$ bwrap --ro-bind /opt/cuda-root / --proc /proc --dev /dev sh -c 'ldd --version | head -1; readlink -f /usr/local/cuda'
ldd (Ubuntu GLIBC 2.39-0ubuntu8.12) 2.39
/usr/local/cuda-12.9
```

From Alpine, the file cannot start. It asks for glibc's loader, and Alpine has musl's. Through the sandbox, it runs, finds Ubuntu's glibc 2.39, and `/usr/local/cuda` resolves to CUDA 12.9.

**The two install failures were both of this kind:** something right on one side of the edge and wrong across it.
1. The sandbox's fresh `/tmp` is bubblewrap's, not the image's, and was root's (Step 5).
2. A link apt made absolute is right inside and points at nothing from Alpine's side (Step 6, Diagram 2).

**What it costs:**
- **Disk:** `/opt/cuda-root` is 1.5 GB, of which CUDA 12.9 is 344 MB. `/var/cache/alpine-cuda` keeps 2.0 GB (NVIDIA's `.run` and what was unpacked from it, and Ubuntu's base) so a later run need not download them again.
- **Two sets of updates:** apk's for the machine, and apt's inside the sandbox. `alpine-cuda.sh upgrade` runs both (Section VIII).

### Does the sandbox slow anything? Encapsulation, not emulation

Paul, once the card answered: "this process that we are using for cuda. what stages would it slow down. is this emulation / enumeration. encapsulization".

**It is encapsulation.**
- **Nothing is emulated.** Every instruction in the sandbox is the machine's own x86-64, run by the same CPU (an i7-13700F) under the same kernel. Every kernel that crucible launches runs on the card itself.
- **Nothing is enumerated by the sandbox.** The kernel finds the card on the PCI bus at boot, as it finds any device. NVIDIA's module takes it, and the boot service makes its device files.
- **What the sandbox changes is only what a program sees as `/`.** That is a table in the kernel, read when a path is opened, not a layer that every operation passes through.

The stages, and what each costs:

| Stage | Where it runs | What the sandbox adds | Measured |
|---|---|---|---|
| A queue job starting (`cuda-run bash -c JOB`) | bubblewrap makes the namespaces and the bind mounts, then runs the job | once, at the start | 3.4 ms a start, against 0.8 ms for a plain program: 2.6 ms more, once a job |
| The job's CPU work: bash, make, crucible's host side | the CPU, natively; glibc 2.39 in place of musl | nothing | — |
| Its files: the build, the nets, the results | the machine's own `/home` and `/tmp`, bind-mounted: the same disk and page cache, no copy | nothing | — |
| Compiling crucible (nvcc, g++ 13) | the CPU, natively | nothing | the islands' build in 175 s (Step 8) |
| The card: crucible's generations | libcuda → an ioctl on `/dev/nvidia0` → NVIDIA's module → the card, the same path as on Ubuntu | nothing | not measured yet (SK2) |
| `nvidia-smi` (orrery's probe, copal-tm) | a short program through `cuda-run` | the same 2.6 ms | 18 ms for `nvidia-smi -L` in all |
| The boot | the service loads the module and makes the device files | about a second (19:06:29) | — |
| A kernel upgrade | akms builds the module for the new kernel at the first boot on it | once, minutes | not yet seen |

*Table I. Each stage of a CUDA job on saskatchewan, and what the sandbox adds to it. Measured on 4 December, after the boot.*

**What it does cost:**
- The glibc libraries are loaded beside the machine's musl ones, a few megabytes a job.
- The 3.5 GB on disk listed above.
- The second set of updates.

**What could make the card slower than a Pascal card's crucible is not the sandbox.** It would be the card itself (Ada, 34 SMs), the open kernel module (NVIDIA's recommended one for Turing and later; the Pascal cards run the proprietary 580), or a different compiler target (sm_89). SK2's census and a timed generation will say, and Table I's last unmeasured rows will be filled from them.

## IV. The Warning: a Text-Only Screen

Paul asked for it to be clear, so it is printed by the script, written into the modprobe file, shown in red on the Machines screen and in the confirmation (Figs. 1 and 2), and here:

```
  +-----------------------------------------------------------------------------+
  |  WARNING: ALPINE CUDA MODE MAKES THIS MACHINE'S SCREEN TEXT ONLY.            |
  |                                                                             |
  |  From the next boot nouveau is blocked and NVIDIA's own module drives the   |
  |  card. NVIDIA's graphics libraries are glibc programs and Alpine is musl:   |
  |  no desktop (Hyprland, X) can use the card. The screen shows the kernel's   |
  |  text console, and Copal's desktop autostart is set aside, so tty1 is a     |
  |  plain login. ssh, the queue's lanes and every service keep working.        |
  |                                                                             |
  |  To have the desktop back:  sudo sh alpine-cuda.sh revert   and boot.       |
  +-----------------------------------------------------------------------------+
```

The reason is the same split as Section III, now on the graphics side. A Wayland compositor needs the card's GBM and EGL libraries, and NVIDIA's are glibc libraries loaded into the compositor's own process. A compositor sandboxed beside them was considered and not built: Paul's permission covers it, but the fleet asks saskatchewan for computation, not pictures. The console stays on the framebuffer the firmware set up (`simpledrm`), and `nvidia-drm` is not loaded. `/etc/alpine-cuda.conf` has a second choice, `CONSOLE=nvidia`. It loads `nvidia-drm modeset=1 fbdev=1`, which gives a text console at the card's full resolution and is still text only. Copal's autostart is moved to `/etc/copal/autostart-desktop.before-cuda`, so a login on tty1 is a shell, not a desktop failing to start. `revert` puts it back.

## V. The Steps, the Commands and What They Said

Every run of the script as root writes to `/var/log/alpine-cuda.log` on the machine. A copy, taken after the fourth run and before the boot, is kept with this report: `docs/alpine-cuda/logs/alpine-cuda.log` (826 lines, all four runs, with the full apt output). **It is the only copy.** Copal holds `/var/log` in memory, so the boot emptied it (Step 8). The script now logs to `/var/lib/alpine-cuda/`, which a boot keeps. The runs, in order:

| Run | Began (UTC; local) | What it did | Where it stopped | Fixed by |
|---|---|---|---|---|
| 1 | 02:55:12; 18:55 | the module checked; NVIDIA's `.run` (about 420 MB) and Ubuntu's base downloaded and checked by sha256; the GSP firmware put in place | `apt-get update`: every repository "not signed" | the sandbox's `/tmp` made 1777 (2c11b45) |
| 2 | 02:58:32 | the same checks; `apt-get update` began | cut off after 5 s, during the update | — |
| 3 | 02:58:37 | `apt-get update`, 33.9 MB; 47 packages new and 4 upgraded (77.8 MB); NVIDIA's keyring and repository; CUDA 12.9's nvcc and runtime (22 packages, 96.1 MB) | `ln`: `/usr/local/cuda` "File exists" | a link seen as a link (`-L`), this edition |
| 4 | 03:01:35 | nvcc 12.9.86; driver 595.45.04's libraries; `cuda-run`; CUDA mode on | finished: "Boot to take it up" | — |
| boot | 03:06:29; 19:06 | the alpine-cuda service: "nvidia 595.45.04 loaded on 6.18.66-0-lts, 1 card(s)"; tty1 a text login | finished | — |
| test | 03:07:51 | over ssh, as the user (`docs/alpine-cuda/logs/test-1.txt`): nvidia-smi, a CUDA program on the card, `make which` | crucible's plain `make`: `PILLBOXES is undefined` | the test builds as the islands do |
| build | 03:09 | crucible as the islands build it, through `cuda-run` (`docs/alpine-cuda/logs/build-1.txt`) | finished, 175 s | — |
| switch, test | 03:25 | Paul, as root: the boot record, the copal-tm hook; the test logged to `/var/lib/alpine-cuda/` | the reboot at 03:27, mid-build (Paul's) | — |
| boot | 03:27:55 | `boot.log`'s first line; copal-tm on tty1 | finished | — |
| test | 03:28:20 | the test again, as the user (`test-2.txt`) | finished: "The card answers through cuda-run" | — |
| census | 03:16:59 | census-anchor-1's own commands, by hand (SK2; `sk2-census-anchor-1.txt`) | finished, 321 s: the anchor 24 of 24 files identical to boburner's | — |
| memfill | 03:15:01 | 15.18 GiB filled and checked for a minute (`memfill-1.txt`, `memfill-1-smi.csv`) | finished: 0 words wrong | — |

*Table II. The install's runs on saskatchewan, 4 December. Each run resumed where the one before stopped: what was downloaded or installed is checked, not done again.*


**Step 1, the package is masked.** Paul ran:

```
$ sudo apk add linux-lts-dev nvidia-src
ERROR: unable to select packages:
  nvidia-src-595.45.04-r0:
    masked in: @testing
    satisfies: world[nvidia-src]
```

saskatchewan's `/etc/apk/repositories` has edge's testing repository with a tag (`@testing http://dl-cdn.alpinelinux.org/alpine/edge/testing`). apk takes a package from a tagged repository only when it is asked for with the tag. That keeps the rest of the system on 3.24's stable packages, which is how it should be.

**Step 2, the module built for the wrong kernel.**

```
$ sudo apk add linux-lts-dev nvidia-src@testing
...   (linux-lts 6.18.65 -> 6.18.66, linux-lts-dev 6.18.66, akms 0.3.0, nvidia-src 595.45.04)
akms: building nvidia/595.45.04-r0 for 6.18.66-0-lts
... /lib/modules/6.18.65-0-lts/build: No such file or directory
akms: ERROR: Failed to build module nvidia/595.45.04-r0 for 6.18.66-0-lts
...   (the same again from the second trigger)
OK: 17.0 GiB in 2967 packages
```

The packages went in. Asking for `linux-lts-dev` upgraded the kernel to 6.18.66 too, because the headers must match the kernel package. akms then built for the kernel just installed, as it is meant to: its `current_installed_kernel` reads `/usr/share/kernel/lts/kernel.release`, not `uname -r`. It passed `kernel_srcdir=/usr/src/linux-headers-6.18.66-0-lts` to the build. **The build did not use it.** Alpine's `AKMBUILD` for nvidia-src has `build() { make modules $MAKEFLAGS }` and no `SYSSRC`. NVIDIA's makefile, given no `SYSSRC`, finds the kernel by `uname -r`, and that was still 6.18.65, whose headers were not there. So the failure is in packaging, not in the source or the compiler. Passing `SYSSRC="$kernel_srcdir"` in the AKMBUILD would fix it. Two ways around it work today: build after the boot, when `uname -r` is the new kernel, or have a boot service build when the running kernel has no module. The script does both.

**Step 3, the boot and the build.** saskatchewan booted at 15:28:29 into 6.18.66. Then:

```
$ uname -r
6.18.66-0-lts
$ sudo akms install all
$ sudo akms status
6.18.66-0-lts   nvidia  595.45.04-r0    installed
$ modinfo -k 6.18.66-0-lts -F version nvidia
595.45.04
```

The five modules were written at 15:31:55, three and a half minutes after the boot, login included: `nvidia.ko.gz` (15.4 MB), `nvidia-uvm.ko.gz` (16.0 MB), `nvidia-drm`, `nvidia-modeset` and `nvidia-peermem`. They are in `/lib/modules/6.18.66-0-lts/kernel/extra/akms/`. nouveau still drove the screen, with 26 users of it, so nothing had changed for the desktop.

**Step 4, the script's check.** `tools/alpine-cuda.sh` was copied to `~/orrery-recipes/` on the machine, which is what the Machines screen's Apply does, and run as the user:

```
$ sh alpine-cuda.sh check
==> alpine-cuda.sh check, 2026-12-05T00:02:27Z, on saskatchewan
    system      Alpine Linux v3.24 (3.24.4), x86_64
    card        0000:01:00.0 10de:2805 (Ada) NVIDIA Corporation AD106 [GeForce RTX 4060 Ti 16GB] (rev a1)
    kernel      6.18.66-0-lts, headers there
    source      nvidia-src 595.45.04
    module      built for 6.18.66-0-lts: 595.45.04; loaded: no (nouveau is)
    firmware    /lib/firmware/nvidia/595.45.04: missing
    sandbox     /opt/cuda-root: missing
    user space
    cuda-run    missing
    CUDA mode   off: nouveau drives the screen
    boot        no alpine-cuda service
```

Everything the kernel's half needs is there except the firmware, and none of the user's half exists yet. This is the state Step 5 starts from.

**Step 5, the first install: the kernel's half done, apt stopped.** Paul ran it at 18:55 (02:55 UTC):

```
$ cd ~/orrery-recipes
$ sudo sh alpine-cuda.sh
doas (user@saskatchewan) password:
==> The kernel's half: NVIDIA's open module, built for 6.18.66-0-lts
    $ apk add linux-lts-dev akms nvidia-src@testing
OK: 17.0 GiB in 2967 packages
    nvidia 595.45.04 is built for 6.18.66-0-lts
    downloading NVIDIA's driver package, about 420 MB
    NVIDIA-Linux-x86_64-595.45.04.run: sha256 cd496549…8f5e, checked
    the .run's archive starts at line 1019
    unpacked: 110 files in /var/cache/alpine-cuda/nvidia-595.45.04
    firmware /lib/firmware/nvidia/595.45.04: gsp_ga10x.bin gsp_tu10x.bin
==> The user's half: /opt/cuda-root (Ubuntu 24.04.5 base, CUDA 12.9)
    ubuntu-base-24.04.5-base-amd64.tar.gz: sha256 e77b6f10…0c86, checked
    Ubuntu 24.04.5 LTS in /opt/cuda-root
    [sandbox] $ apt-get update -q
Get:2 http://archive.ubuntu.com/ubuntu noble InRelease [256 kB]
Err:2 http://archive.ubuntu.com/ubuntu noble InRelease
  Couldn't create temporary file /tmp/apt.conf.rdTfGN for passing config to apt-key
E: The repository 'http://archive.ubuntu.com/ubuntu noble InRelease' is not signed.
```

The same two lines came for all four repositories: noble, noble-updates, noble-backports and noble-security. `sudo` on Copal is `doas`, which asked for the password.

1. **Everything before apt worked as designed.** The package and the base image matched their pinned sha256s. The `.run` was cut at line 1019, as found by hand in Step 3. The firmware for the GSP (the card's own processor, which the open module needs) is in place.
2. **The downloads worked too.** Every `Get:` line fetched its file. What failed was the step after it, the signature check.
3. **The cause.** apt does not check a signature as root: it hands the work to its own unprivileged user, `_apt`, and passes the check its settings in a temporary file in `/tmp`. The script's sandbox (`inside()`) mounts a fresh `/tmp` with `bwrap --tmpfs /tmp`, and bubblewrap makes that mode 0755, root's. `_apt` cannot write there, so the check never ran, and a repository whose signature was never checked is reported as "not signed". Paul's first reading was missing CA certificates. Those are not involved yet: Ubuntu's repositories are read over plain http and trusted by their GPG signatures. `ca-certificates` comes in with the first install, before NVIDIA's https repository is added.
4. **The fix.** `--perms 1777 --tmpfs /tmp`: the sandbox's `/tmp` gets the mode every `/tmp` has, writable by all and sticky. Proved on the machine's own bubblewrap (0.12.0), as the user:

```
$ bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /tmp stat -c "%a %U" /tmp
755 user
$ bwrap --ro-bind / / --dev /dev --proc /proc --perms 1777 --tmpfs /tmp stat -c "%a %U" /tmp
1777 user
```

The base image's own `/tmp` is 1777 too, so the sandbox now matches the image it was made from. orrery 2c11b45; the staged copy was replaced and its sha256 checked against orrery's (9ec21b8d…).
5. **A second run picks up where the first stopped.**
   - The package, the base image and the firmware are kept, and checked rather than downloaded again.
   - The base is not unpacked again (`/opt/cuda-root/etc/os-release` is there).
   - The first thing it runs is the same `apt-get update`.

   Nothing of CUDA mode was switched on: nouveau, the desktop and the boot are as they were.

**Step 6, the second and third runs: apt works, CUDA 12.9 in, a link read from the wrong side.** With the fixed `/tmp`, Paul ran it again. A run at 02:58:32 was cut off five seconds in, during `apt-get update`. The one at 02:58:37 went through apt (snippets; the full output is in the kept log):

```
    [sandbox] $ apt-get update -q
Fetched 33.9 MB in 6s (6092 kB/s)
    [sandbox] $ apt-get install -y -q --no-install-recommends ca-certificates g++ make xz-utils zstd
4 upgraded, 47 newly installed, 0 to remove and 16 not upgraded.
Need to get 77.8 MB of archives.
After this operation, 252 MB of additional disk space will be used.
Setting up ca-certificates (20261130ubuntu0.24.04.1) ...
112 added, 0 removed; done.
Setting up g++ (4:13.2.0-7ubuntu1) ...
    $ curl -fsSL -o /var/cache/alpine-cuda/cuda-keyring_1.1-1_all.deb https://developer.download.nvidia.com/compute/cuda/repos/ubuntu2404/x86_64/cuda-keyring_1.1-1_all.deb
    [sandbox] $ dpkg -i /var/cache/alpine-cuda/cuda-keyring_1.1-1_all.deb
Setting up cuda-keyring (1.1-1) ...
    [sandbox] $ apt-get update -q
Get:1 https://developer.download.nvidia.com/compute/cuda/repos/ubuntu2404/x86_64  InRelease [1578 B]
    [sandbox] $ apt-get install -y -q --no-install-recommends cuda-nvcc-12-9 cuda-cudart-dev-12-9
1 upgraded, 21 newly installed, 0 to remove and 15 not upgraded.
Need to get 96.1 MB of archives.
After this operation, 412 MB of additional disk space will be used.
update-alternatives: using /usr/local/cuda-12.9 to provide /usr/local/cuda (cuda) in auto mode
Setting up cuda-nvcc-12-9 (12.9.86-1) ...
ln: failed to create symbolic link '/opt/cuda-root/usr/local/cuda': File exists
```

1. **apt worked, and quickly.**
   - The indexes downloaded in 6 s.
   - The compiler came as 47 new packages and 4 upgraded ones from Ubuntu's own updates, including glibc itself (`libc6` 2.39-0ubuntu8.8 to 8.12): the sandbox's glibc is kept current by apt, as any Ubuntu machine's is.
   - CUDA 12.9 came as 10 packages from NVIDIA's repository. The two named, `cuda-nvcc-12-9` 12.9.86 and `cuda-cudart-dev-12-9` 12.9.79, brought in the rest themselves: the CUDA C++ library, the runtime and NVVM.
   - 11 of Ubuntu's came with them, perl, `build-essential` and `dpkg-dev` among them, because NVIDIA's packages depend on them. Packages that are only recommended were left out (`--no-install-recommends`).
2. **The certificates came here, where they were needed.** `ca-certificates` (112 certificates) was installed with the compiler, and the next thing fetched was NVIDIA's repository over https. That is the first time the sandbox needed them. Paul's guess at the first stop was right in kind, one step early.
3. **The stop was the script's, not apt's.** NVIDIA's packages make `/usr/local/cuda` through `update-alternatives`: a link to `/etc/alternatives/cuda`, which is absolute. The script then tested the link from Alpine's side (`[ -e /opt/cuda-root/usr/local/cuda ]`). From there `/etc/alternatives/cuda` is Alpine's, which does not exist, so the test said no. `ln` then refused, because the link it was told to make was already there. **The fix:** a link of either kind counts (`-e` or `-L`), and is left as it is. Tested on the machine against the real link before Paul ran it again. The other places where the script tests a path in the sandbox from outside were read for the same trap: each names a real file, or a link whose target is relative and resolves from either side.
4. **The next step was read before it ran.** The script copies eight of the driver's libraries by name. NVIDIA's 595.45.04 package has seven of them; `libnvidia-nvvm70` is not in it. The copy skips a missing library, but with `[ -f ] && cp` under `set -e`, it skipped safely only because the last name happened to be present. It is an `if` now, which does not depend on the order.

**Step 7, the fourth run: CUDA mode installed.** At 03:01:35 (19:01 local), the run resumed at `/usr/local/cuda`, as Table II says:

```
==> The user's half: /opt/cuda-root (Ubuntu 24.04.5 base, CUDA 12.9)
    Ubuntu 24.04.5 LTS in /opt/cuda-root
    Cuda compilation tools, release 12.9, V12.9.86
    driver 595.45.04's user space: libcuda.so libcuda.so.1 libcuda.so.595.45.04 libnvidia-cfg.so.1 … libnvidia-ptxjitcompiler.so.595.45.04
==> cuda-run: a command in the sandbox, as the user who runs it
    /usr/local/bin/cuda-run
    /usr/local/bin/nvidia-smi (through cuda-run)
==> CUDA mode ON, from the next boot
    /etc/modprobe.d/alpine-cuda.conf: nouveau blocked
    $ mv /etc/copal/autostart-desktop /etc/copal/autostart-desktop.before-cuda
    Copal's desktop autostart set aside: tty1 is a text login
    $ rc-update add alpine-cuda default
 * service alpine-cuda added to runlevel default
  |  WARNING: ALPINE CUDA MODE MAKES THIS MACHINE'S SCREEN TEXT ONLY.            |
    Boot to take it up:  sudo reboot
```

Read afterwards over ssh, as the user:
- the modprobe file holds its three lines (blacklist, `modeset=0`, `install nouveau /bin/false`);
- `alpine-cuda` is in the default runlevel;
- `/etc/init.d/alpine-cuda`, `/usr/local/sbin/alpine-cuda-boot`, `cuda-run` and the `nvidia-smi` shim are in place;
- the desktop's autostart is set aside;
- `/opt/cuda-root/opt/nvidia/` holds one folder, `595.45.04`.

Nothing of CUDA mode runs until the boot.

The queue had already let saskatchewan go: Paul pressed Finish, then out, and it left at 18:54:40, after its last job ended (w31591). So no job ran while the machine changed, and none is lost at the reboot.

**Step 8, the boot and the test: the card answers.** Paul rebooted at about 19:06 (Paul: "rebooted. test done. check it. also it booted in text mode. yay. it sits there at a prompt, already logged in."). Read over ssh, as the user:

```
$ uptime
 19:07:20 up 1 min,  0 users,  load average: 0.23, 0.11, 0.04
$ lsmod | grep -E '^(nvidia|nouveau)'
nvidia_uvm           1961984  0
nvidia_drm            143360  0
nvidia_modeset       2166784  1 nvidia_drm
nvidia              16252928  2 nvidia_uvm,nvidia_modeset
$ cat /sys/module/nvidia/version
595.45.04
$ ls -l /dev/nvidia*
crw-rw-rw- 1 root root 234,   0 Dec  4 19:06 /dev/nvidia-uvm
crw-rw-rw- 1 root root 234,   1 Dec  4 19:06 /dev/nvidia-uvm-tools
crw-rw-rw- 1 root root 195,   0 Dec  4 19:06 /dev/nvidia0
crw-rw-rw- 1 root root 195, 255 Dec  4 19:06 /dev/nvidiactl
$ grep alpine-cuda /var/log/messages
Dec  4 19:06:29 saskatchewan user.notice alpine-cuda: nvidia 595.45.04 loaded on 6.18.66-0-lts, 1 card(s)
```

1. **The open module took the card.**
   - nouveau never loaded.
   - NVIDIA's four modules are in.
   - The GSP firmware was found: the module would have refused the card without it.
   - The boot service made the four device files.
   - tty1 came up as a text login, already logged in, as Section IV warned.
2. **The install's log was gone.** `/var/log/alpine-cuda.log` did not exist after the boot, because Copal mounts `/var/log` as a 32 MB tmpfs (`tmpfs on /var/log type tmpfs (rw,noatime,size=32768k)`). The copy taken before the boot (Table II) is therefore the only record of the four runs. Paul's test run left no log either: nothing records a run except that file. **Fixed:**
   - the script logs to `/var/lib/alpine-cuda/alpine-cuda.log`;
   - the boot service keeps each boot's lines in `/var/lib/alpine-cuda/boot.log`;
   - both survive a boot.
3. **The test, run again by the pair** over ssh, as the user (it needs no root; `docs/alpine-cuda/logs/test-1.txt`):

```
==> The test: the card through cuda-run
    $ /usr/local/bin/cuda-run nvidia-smi
| NVIDIA-SMI 595.45.04              Driver Version: 595.45.04      CUDA Version: 13.2     |
|   0  NVIDIA GeForce RTX 4060 Ti     Off |   00000000:01:00.0  On |                  N/A |
|  0%   46C    P8              4W /  165W |      22MiB /  16380MiB |      0%      Default |
    the card's compute capability: sm_89
    $ /usr/local/bin/cuda-run nvcc -O2 -arch=sm_89 -o hello hello.cu
    $ /usr/local/bin/cuda-run ./hello
NVIDIA GeForce RTX 4060 Ti, sm_89, 34 SMs, 15.6 GiB; driver CUDA 13.2, runtime 12.9
0 of 1048576 sums wrong
    $ /usr/local/bin/cuda-run make -s which
card sm_89, CUDA 12 (/usr/local/cuda/bin/nvcc), H=32, MINB=2
    $ /usr/local/bin/cuda-run make -s
src/crucible.cu(1797): error: identifier "PILLBOXES" is undefined
```

   **The card answers through CUDA.**
   - A program compiled in the sandbox for sm_89 ran on the card and added a million pairs without an error.
   - The driver speaks CUDA 13.2 and the runtime is 12.9, the same toolkit as the Pascal cards.
   - The card has 15.6 GiB usable of its 16.
4. **The plain `make` was the test's mistake, not Alpine's.** crucible at treadcore f45bf75 uses `PILLBOXES` outside the `WORLD` build, so a plain `make` fails on every card. No island ever builds one. The planner builds every segment with the NEAR home's flags. Built that way, through `cuda-run`, as the user (`docs/alpine-cuda/logs/build-1.txt`):

```
$ cuda-run make -s HYBRID=1 WORLD=1 FOREST=1 NAV=1 R_NEAR=1 H=48
ptxas info    : Used 128 registers, used 1 barriers, 33856 bytes smem, 401 bytes cmem[0]
built in 175 s
-rwxr-xr-x 1 user user 6354552 Dec  4 19:11 crucible
crucible [--pop N] [--eps N] [--steps N] [--gens N] [--elite N] [--every K] [--cap N]
```

   The play kernel holds 128 registers, as on the Pascal cards, and the binary runs. The test now builds this way. The plain build's failure is a treadcore item (the plan's Q9).
5. **The screen has something to show: copal-tm.** Paul: "perhaps we can start copal-tm". copal-tm is Copal's terminal task manager, already built on the machine. It reads the card through `nvidia-smi`, which is now `cuda-run nvidia-smi`, so it sees the card with no change to copal-tm. One frame of it, rendered over ssh (`copal-tm --frame 150x44 --charset ascii`), shows the GPU tile:

```
 |◉ GPU                         0.0%|
 |0.0/16 GB · 5 W · 45°             |
```

   **tty1 now starts it.** A login hook, `/etc/profile.d/Z99-alpine-cuda-tm.sh`, is written by the script's `switch` step, or by its new `console` step alone. On tty1, in CUDA mode, it shows a three-second countdown and then runs copal-tm. Ctrl-C during the countdown keeps the shell, and quitting copal-tm gives the shell. Ssh logins and other ttys are untouched. `revert` removes the hook with the rest. It goes in `/etc/profile.d`, not `~/.profile`, because Copal rewrites its own block there. Before it reached the machine, it was tested:
   - under bash on the Mac and under BusyBox `sh` on saskatchewan;
   - left alone, it runs copal-tm;
   - a second login shell does not start it again;
   - a Ctrl-C ends the countdown, and the login files go on.

**Step 9, the console and the test's record.** Paul ran both as root at 19:25:
- **`switch`** left the service as it was ("the alpine-cuda service is in default already"). It rewrote the boot script with its own record, and wrote `/etc/profile.d/Z99-alpine-cuda-tm.sh`.
- **`test`** logged to the new `/var/lib/alpine-cuda/alpine-cuda.log`, and passed nvidia-smi, the CUDA program and `make which` again.
- **The reboot.** Paul rebooted during the crucible build to see the console (Paul: "i rebooted saskatchewan. copal-tm is up on the screen. it works."). Read afterwards:

```
$ cat /var/lib/alpine-cuda/boot.log
2026-12-05T03:27:55Z nvidia 595.45.04 loaded on 6.18.66-0-lts, 1 card(s)
$ ps -eo pid,tty,etime,args | grep tty1
 4603 tty1           00:13 /bin/login -f user
 4610 tty1           00:13 -bash
 4630 tty1           00:10 /home/user/.local/bin/copal-tm
$ cuda-run nvidia-smi --query-gpu=pstate,power.draw,utilization.gpu,memory.used --format=csv,noheader
P8, 5.02 W, 0 %, 22 MiB
```

1. **Each boot is on record now, and kept.** The first line in `boot.log` is this boot's.
2. **The screen shows the machine.** tty1 logged itself in at 19:27:55, the hook counted three seconds, and copal-tm started. It is the screen's view now, the card's load and memory with the rest.
3. **copal-tm costs the idle card nothing.** It asks nvidia-smi once a second through `cuda-run`, and the card stays in P8, its lowest power state, at 5 W, as it did before copal-tm ran.
4. **The test's record is whole.** The reboot cut Paul's test off in the middle of the build, so the pair ran it again as the user (`docs/alpine-cuda/logs/test-2.txt`): every step passed, the island build included, ending "The card answers through cuda-run", exit 0.

**Step 10, a job the size of the card.** Paul: "can we see some example output from cuda. can we have a large job to fill its full memory. maybe even 16GB?" `tools/cuda/memfill.cu` (new, about 120 lines):
- asks the card what is free and keeps 256 MiB back for the driver;
- takes the rest in 1 GiB pieces;
- then, pass after pass for a minute, writes every 32-bit word with a pattern made from its address and the pass, reads every word back, and counts the words that differ.

It was compiled in the sandbox in 1 s and run as the user through `cuda-run`. A second ssh session sampled `nvidia-smi` every 5 s (`docs/alpine-cuda/logs/memfill-1.txt`, `memfill-1-smi.csv`):

```
$ cuda-run nvcc -O3 -arch=sm_89 -o memfill memfill.cu && cuda-run ./memfill 60
NVIDIA GeForce RTX 4060 Ti, sm_89, 34 SMs, memory bus 128 bits; driver CUDA 13.2, runtime 12.9
the card: 15.57 GiB in all, 15.43 GiB free; 256 MiB kept back for the driver
  piece  1: 1.00 GiB,   1.00 GiB taken
  ...
  piece 16: 0.18 GiB,  15.18 GiB taken
taken: 15.18 GiB in 16 pieces, 4074127360 words; the card has 256 MiB left
pass    1: wrote 15.18 GiB in 0.067 s (245 GB/s), read and checked in 0.061 s (269 GB/s): 0 words wrong
pass  450: wrote 15.18 GiB in 0.066 s (245 GB/s), read and checked in 0.061 s (269 GB/s): 0 words wrong
done: 473 passes in 60.0 s; 15.4 TB moved; 1927062241280 words checked, 0 wrong; best write 247 GB/s, best read 269 GB/s
```

| Sampled (UTC) | Memory used | GPU, memory controller | Power | Temperature | Fan |
|---|---|---|---|---|---|
| 03:15:03 | 15,694 of 16,380 MiB | 100%, 100% | 109 W | 55 °C | 0% |
| 03:15:33 | 15,694 MiB | 100%, 100% | 115 W | 63 °C | 33% |
| 03:15:58 | 15,694 MiB | 100%, 100% | 117 W | 66 °C | 36% |
| 03:16:08 (after) | 22 MiB | 0%, 1% | 12 W | 54 °C | 37% |

*Table III. The card under memfill: every word of 15.18 GiB written and checked 473 times in a minute.*

1. **The card's memory is all usable, and all sound.**
   - 15,694 of the card's 16,380 MiB were in use for the whole minute: 96%.
   - The rest is the driver's and the GSP firmware's, taken before any program asks.
   - Nearly two trillion words were checked, and not one was wrong.
2. **Its bandwidth is near what NVIDIA rates.** It wrote at 245 GB/s and read at 269 GB/s, against the 288 GB/s rated for the 4060 Ti's 128-bit GDDR6. That is 85% and 93%, from inside the sandbox. Encapsulation costs the card nothing (Table I).
3. **It ran warm, not hot.** 117 W of its 165 W limit, 66 °C, with the fan at 36% after a minute and the SM clock at 2,760 to 2,775 MHz throughout.

**Step 11, the same answers as a Pascal card (SK2).** The first test of the card for treadcore's own work. Paul chose how it is used ("Tests by hand (Recommended)"): saskatchewan stays out of the queue, and tests run on it directly. Its first is the bench boburner ran at 13:27: **census-anchor-1**.
- **Its own commands and its own files:** census-switches' `crucible.cu`, the Makefile, the 24 gauntlet files, and the anchor M0083 (sha256 c13855600bba, the vault's).
- **Built and run on saskatchewan through `cuda-run`** (`docs/alpine-cuda/logs/sk2-census-anchor-1.txt`, and its tables in `sk2-census-anchor-1-out/`).
- **Compared row by row** with boburner's tables of the same bench:

| Table | Rows (net × file) | Identical in every column | Different |
|---|---|---|---|
| `plain.tsv`: the anchor by the training build | 24 | **24** | 0 |
| `census.tsv`: the anchor and 13 variants by the census build, and the paired rows | 336 | 324 | 12, each by 1 or 2 runs of 256 |

*Table IV. census-anchor-1 on the RTX 4060 Ti (sm_89, Alpine CUDA mode) against the GTX 1070 Ti (sm_61, Ubuntu), the same seed (20261204) and 256 runs a file.*

1. **The anchor plays every gauntlet file exactly as it does on a Pascal card.** That holds on all 24 files: the same passes and the same median reactions.
2. **The census reads the same within its noise.** The 12 rows that differ are variants with a sense taken away, and each differs by a run or two. The paired losses agree to a tenth of their standard error:
   - the body 0.3374 against boburner's 0.3372;
   - the memory 0.1831 against 0.1833;
   - the rules 0.1003 against 0.0999;
   - each ± about 0.004.

   A different architecture rounds some steps differently, and an altered net that is near a decision takes the other branch now and then. The bar for D10 was "the same within the noise", and it is met.
3. **The job took 321 s against boburner's 629 s.** Almost all of that is the two builds: the census build at 19:19:25, the plain one at 19:22:19. Both gauntlets, 86,016 duels, took about a second. The card's speed at training is still Table I's last row.

## VI. The Script: tools/alpine-cuda.sh

One POSIX shell script that busybox's `sh` runs. Every step checks before it acts, so a second run is safe. A run after `apk upgrade` is the upgrade. With no step named, it runs check, module, sandbox, wrap and switch, then test if the module is already loaded.

| Step | Root | What it does |
| --- | --- | --- |
| `check` | no | the card and its generation from the PCI id, the kernel and headers, the module built and loaded, the firmware, the sandbox, cuda-run, the mode, the boot service |
| `module` | yes | `apk add linux-lts-dev akms nvidia-src@testing` (adds the tagged testing line if missing); refuses a pre-Turing card and a non-lts kernel; builds with `akms install all` only when the installed kernel is the running one (else says to boot); fetches NVIDIA's `.run` for the module's version (sha256 pinned for 595.45.04, NVIDIA's own `.sha256sum` for a version it does not know) and copies its `gsp_*.bin` into `/lib/firmware/nvidia/VERSION/` |
| `sandbox` | yes | Ubuntu 24.04.5's base into `/opt/cuda-root` (sha256 pinned); inside, as root through bubblewrap: `apt-get install g++ make ca-certificates xz-utils zstd`, the cuda-keyring (sha256 pinned), `cuda-nvcc-12-9 cuda-cudart-dev-12-9`; the driver's CUDA libraries and nvidia-smi into `/opt/nvidia/VERSION`, their soname links by Ubuntu's `ldconfig -n` |
| `wrap` | yes | `/usr/local/bin/cuda-run`, and `/usr/local/bin/nvidia-smi` through it |
| `switch` | yes | `/etc/modprobe.d/alpine-cuda.conf` (blacklist, `modeset=0`, `install nouveau /bin/false`); the desktop autostart set aside; `/usr/local/sbin/alpine-cuda-boot` and the OpenRC service `alpine-cuda` in the default runlevel; the warning |
| `test` | no | nvidia-smi through cuda-run; a CUDA program compiled for the card's compute capability (read from nvidia-smi) and run: the card's properties and a million sums checked on the host; crucible built from `~/code/treadcore/crucible` with its own Makefile, which reads `sm_89` from nvidia-smi |
| `upgrade` | yes | `apt-get upgrade` inside the sandbox, then module and sandbox again |
| `revert` | yes | the mode off from the next boot: modprobe file removed, autostart back, service out of the runlevel; `--all` also removes the sandbox, the cache, the firmware, the wrapper and the packages |

The `.run` is unpacked without running it. makeself's header says where the archive starts (`skip=1019` in 595.45.04), and the archive is zstd-compressed tar. Reading the 40 KB header over HTTP showed both before anything was downloaded. Two things on saskatchewan changed the script before it ran there. `sha256sum` is GNU coreutils, which has no `-s`, so every check uses `-c` with its output discarded. The boot service builds in the foreground after `sshd`, so the machine can be reached over ssh during a rebuild after a kernel upgrade.

## VII. Orrery: the Machines Screen and the Queue

The Machines screen lists a machine's recipes, and each says whether it is for this machine, whether it is applied, and what it will do. Three were added for Alpine CUDA mode (Fig. 1):

- **Alpine CUDA mode** (`alpine-cuda`): for Alpine, and only for a card the open modules serve. A recipe marked `needs: nvidia-open` reads the card's PCI id from a new probe key, `nvidia_dev`, so a Pascal card on a Copal machine is "not for it". It is "applied" when the mode is on, the sandbox has CUDA, and cuda-run is there (the new probe keys `cuda_mode`, `cuda_root` and `cuda_run`). Under it, in red, the first clause of its warning.
- **Test Alpine CUDA** (`alpine-cuda-test`) and **Alpine CUDA mode off** (`alpine-cuda-off`): errands, run when wanted.

![Fig. 1. saskatchewan on the Machines screen: the three Alpine CUDA recipes among its others, the mode "not applied", its warning in red under it, and the Ubuntu-only recipes "not for it".](alpine-cuda/machines-recipes.png)

A recipe now carries a `warning`. The confirmation shows it in full, in red, above everything else, before the machine's name is typed to confirm (Fig. 2). Its long lines now wrap, where before they ran off the pane, which Fig. 2 also shows.

![Fig. 2. The confirmation for Alpine CUDA mode: the text-only warning first, then what it will do, the file and its sha256, and the command typed into saskatchewan's Sessions tile, where Paul types the password.](alpine-cuda/machines-confirm.png)

**The queue.** A lane in `config.json` can now carry `"wrap"`. `fleet-queue.py` runs that lane's jobs as `WRAP bash -c 'JOB'` inside the usual wrapper: the renice, the CPU limiter, the pid file and the process group. `machines.py cuda-lanes add saskatchewan` gives the saskatchewan-cuda lane `"wrap": "/usr/local/bin/cuda-run"` when the probe found cuda-run and no host CUDA. A job run through a stand-in wrapper on the Mac kept its quoting, its `$BASHPID` and its exit status. No lane has a wrap yet, so every current job runs exactly as before. The keeper took the change at its handover restart at 16:14:37. A lane on the machine can only see what is in the sandbox. crucible's segment and bench commands use bash, make, flock, tee, coreutils and `hostname`, and Ubuntu's base has all of them.

## VIII. Upgrades: a New Kernel, a New Driver, Ubuntu's Updates

**A new kernel** (`apk upgrade` brings linux-lts and linux-lts-dev together). akms's trigger tries to build for it and fails as in Step 2, because the running kernel is the old one. At the next boot the `alpine-cuda` service finds no module for the running kernel. It runs `akms install all` (Step 3's build was done within three and a half minutes of the boot, login included), then loads the module and makes the device files. It logs to `/var/log/alpine-cuda.log` and to syslog as `alpine-cuda`.

**A new driver** (`nvidia-src` moves on in testing). The module is rebuilt as above. Then `alpine-cuda.sh` (or `upgrade`) fetches that version's `.run`, installs its firmware beside the old, and adds `/opt/nvidia/NEW`. Until the boot, cuda-run keeps using the old folder, because the old module is the one loaded.

**Ubuntu's updates in the sandbox**: `alpine-cuda.sh upgrade` runs apt's upgrade there. Nothing upgrades the sandbox by itself, so it changes only when someone runs it. The machine's daily `fleet-update.sh --auto` upgrades apk's packages and so may bring a new nvidia-src. Its boot run then rebuilds the module. The sandbox's user space waits for the next run of the script, and until then `cuda-run` says so in one line: "the module loaded is X and /opt/cuda-root has no user space for it".

## IX. What Is Not Done Yet

- **The kernel's own lines about the card** (`dmesg | grep NVRM`) need root and are not yet read. Nothing has pointed at a problem.
- **The memory's small noise, asked again here by hand** for *Where the Tank Looks* (`memnoise-1.txt`), is that report's to read.
- **How fast the card trains is not measured.** A generation on the 4060 Ti against the Pascal cards' times is Table I's last unmeasured row.
- **A census against the Pascal cards** has not been asked. The same net on the same seed through the gauntlet on saskatchewan and on calber, `census-anchor-1`'s switches at seed 20261204 with 256 runs, would show whether sm_89 answers what sm_61 answers. Different hardware can round differently and so take a different path. Nobody knows yet whether crucible's answers are bit-for-bit across architectures, and the census is how to find out.
- **The lane is not added.** `cuda-lanes add saskatchewan` is Paul's decision. The trial stays on boburner, and calber and boburner keep their places. How the planner starts a fourth island's first segment is to be read in `tools/plans/treadcore.py` before the lane is added, not assumed.
- **The desktop in CUDA mode** (a compositor in the sandbox, or software rendering on simpledrm) was considered and not built.
- **The AKMBUILD fix** (`SYSSRC="$kernel_srcdir"`) has not been sent to Alpine's aports. The boot service makes it unnecessary here.
- **If it fails**, the fallback is Ubuntu 26.04 from Copal's boot menu with `tools/cuda-node.sh`, the 595 server branch and CUDA 13.4 [6], as that script already describes for a Turing-or-later card.

## Changes in this edition

- **Fourth edition (4 December, 19:30):**
  - Step 8, the boot and the test: the card answers.
  - Step 10, a job the size of the card (`tools/cuda/memfill.cu`, Table III).
  - Step 11, the same answers as a Pascal card (Table IV).
  - Copal's `/var/log` is in memory, so the log moved to `/var/lib/alpine-cuda/`.
  - The test builds crucible as the islands do.
  - copal-tm on tty1, and Step 9: on the screen after the next boot, and the card idle at 5 W under it.
  - Section III's encapsulation, not emulation, with Table I, each stage and what the sandbox adds, measured.
  - Table II gains the boot, the test and the build; the logs `test-1.txt` and `build-1.txt` are kept beside the install's.
- **Third edition (4 December, 19:20):**
  - Section III's "Debian's apt on Alpine": two distributions on one kernel, the same `nvcc` failing from Alpine's side and running through the sandbox, and Diagram 2.
  - Section V's Table II, every run with what it did and where it stopped, and the full log kept beside the report (`docs/alpine-cuda/logs/alpine-cuda.log`).
  - Step 6, the third run (apt through, then the `/usr/local/cuda` link); Step 7, the fourth run, with CUDA mode installed; Step 8, the boot and the test.
  - The script's two fixes in this edition: a link seen as a link, and the libraries' copy made independent of their order.
- **Second edition (4 December, 19:10):** Step 5 is the first install. The kernel's half finished; apt stopped at its signature check, because the sandbox's `/tmp` was root's. Its cause, the one-flag fix proved on the machine, and why a second run resumes. The install to run is now Step 6. The abstract and Section IX are changed to match.

## References

[1] NVIDIA, "NVIDIA Linux open GPU kernel module source," GitHub, release 595.45.04. https://github.com/NVIDIA/open-gpu-kernel-modules

[2] Alpine Linux, aports, `testing/nvidia-src`. https://gitlab.alpinelinux.org/alpine/aports/-/tree/master/testing/nvidia-src

[3] J. Jirutka, "akms: Alpine Kernel Module Support," version 0.3.0. https://github.com/jirutka/akms

[4] "bubblewrap: low-level unprivileged sandboxing tool," version 0.12.0. https://github.com/containers/bubblewrap

[5] Canonical, "Ubuntu Base 24.04.5," and its SHA256SUMS. https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/

[6] NVIDIA, "CUDA Installation Guide for Linux," CUDA 12.9 and 13. https://docs.nvidia.com/cuda/cuda-installation-guide-linux/

[7] NVIDIA, "Linux x64 (AMD64/EM64T) Display Driver 595.45.04," `NVIDIA-Linux-x86_64-595.45.04.run` and its `.sha256sum`. https://us.download.nvidia.com/XFree86/Linux-x86_64/595.45.04/
