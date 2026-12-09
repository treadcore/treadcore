# Lab report: packages for every platform, from a git hook to a release

*Paul Richeson · Lab Report — IEEE Format · 13 October 2026*

Paul Richeson, treadcore.org: producer, animator, writer, coder, implementer, developer, founder; Claude Code as the team pair (form and corrections of 8 December 2026 by Claude Opus 5.5). Copyright (c) 2026 Paul Richeson. MIT licensed, as treadcore.

*A Cargo and Rust tutorial, written from treadcore's own release
pipeline. 13 October 2026, versions 0.1.0-rc.2 and rc.3.* *[Correction, 8 December 2026: This line names two candidates, but Section XI reports five, all tagged on 13 October: rc.2 to rc.6, with the draft release made at rc.6.]*

<!-- form:g1 -->

!html(treadcore-packages/form/g1.html)

<!-- /form:g1 -->

## Abstract: TL;DR, Question, Summary

<!-- form:front -->

!html(treadcore-packages/form/seal.html)

**TL;DR.** treadcore builds each package on its own kind of system, installs it and plays a match where its users are, and drafts a release only when every test passes, publishing a day after the tag at the earliest. Five candidates, rc.2 to rc.6, each caught its failure before anything was public; rc.6 passed 21 of 21 jobs.

**Question.** How does a Rust game get from a git hook to a release, with a tested package for every platform and nothing broken made public?

**Summary.** On 13 October 2026, treadcore's release pipeline was built and run five times. A pre-push hook runs the release check before a version tag leaves the machine: the version agrees, the tests pass, the build prints no warnings, every picture in the guide is of this version and shown, and a dry run packages the first crate. A GitHub Actions workflow then builds each package on a native runner: a .deb for Debian, Ubuntu and Linux Mint on Ubuntu 22.04, whose glibc 2.35 lets one package serve Debian 12, Ubuntu 22.04 and 24.04 and Mint 21 and 22; an .rpm in a Fedora 41 container; an .msi and a zip for Windows; a macOS app; and a Nix flake. Each package is installed on fresh copies of its systems and plays a sixty-second bot match from the installed server, and the release job drafts a release only when all nine jobs it needs have passed. Nothing is published until a day, 86,400 seconds, after the tag, and the site asks the API at most three times, at publish time. rc.2's .rpm failed on Fedora 41 and 42, and no draft was made; RPM's own generator fixed it in rc.3, whose Windows build failed in the new MSI step; rc.4 was tagged on the wrong commit, after a version read that sometimes died of SIGPIPE with exit 141; rc.5 published WiX's own error, WIX0367; and rc.6 passed 21 of 21 jobs and made the draft release.

!html(treadcore-packages/form/films.html)

<!-- /form:front -->

<!-- form:update -->

**Update, 8 December 2026.** The pipeline was used again for the next version, unchanged: no commit since rc.6 has changed the workflow, the hook, or the release and publish scripts. The report *The brain: lab report and design*, Section 101 (27 October 2026), records release 0.2.0, tagged at 18:34 on 26 October: the packages workflow built its draft, and the next morning the draft still waited, as the one-day limit says it should (journals 0102 and 0103). CHANGELOG.md calls 0.2.0 the first release not marked a candidate, the next minor version after six candidates of 0.1.0; it speaks wire version 16 and does not play with 0.1.0-rc.6, which speaks 12. The same day as this report, `documentation/DEPLOY.md` set down the steps in order, from the tag on day 0 to publishing on day 1 or later, and points here for how the packages are made.

<!-- /form:update -->

**Abstract.** A Rust game built with Bevy should reach its players the way each of
their systems expects: a `.deb` for Debian, Ubuntu and Linux Mint, an
`.rpm` for Fedora, an `.msi` for Windows, an app for macOS, a flake for
Nix, `make install` where building from source is the custom, and
`cargo install` everywhere. This report builds that, step by step, as it
was built for treadcore, with the code that does each step. The chain
is: a **git hook** that refuses to push a release tag until the release
check passes; the **release check**, which holds the documentation to
the build (the pictures must be of this version, and every one must be
shown); a **GitHub Actions workflow** that builds every package on its
own platform, **installs each one on the systems it is for and plays a
match there**, and only then puts them on a draft release; a **one-day
limit** between the tag and anything public; and **API discipline**, so
that neither the pipeline nor the website spends rate limits that are
not ours. The first run found a broken `.rpm` before anyone downloaded
it; the gate held, and the next candidate fixed it.

<!-- form:passes -->

## Three Passes: for a Five-Year-Old, for Everyone, for the Engineer

**Like you are five.** A game has to come in a different box for each kind of computer, because each kind opens its boxes its own way. So for treadcore, a helper builds each box on its own kind of computer. Then a fresh computer of that kind opens the box, and the game plays a short match by itself, to show that it works there. If even one box is broken, no box goes out at all. A guard at the door checks everything before the work leaves home. And when the boxes are ready, everyone waits a whole day before giving them away, because a box that people have taken cannot be taken back. The first time, the tests caught a broken box before anyone got it, and the next try fixed it. (Figs. P1 and P2.)

!html(treadcore-packages/form/pass1.html)

**For everyone.** treadcore is a Rust game, and its players use Debian, Ubuntu, Linux Mint, Fedora, Windows, macOS and Nix, each with its own kind of package. When the maintainer pushes a release tag, a git hook on his machine first runs the release check: the version agrees everywhere, the tests pass, the build prints no warnings, and the guide's pictures are of this version and all shown. On GitHub, a workflow builds each package on that system's own kind of machine, installs it on a fresh copy of each system it is for, with that system's package manager, and plays a sixty-second bot match from the installed server. Only if every test passes does it put the packages on a draft release, and nothing is published until a day after the tag. Five candidates were tagged that day; each failure was found before anything was public, and rc.6 passed 21 of 21 jobs. (Figs. P3 and P4.)

!html(treadcore-packages/form/pass2.html)

**For the engineer.** Each package is built natively: a binary linked on Ubuntu 22.04 needs g ≥ 2.35, where g is the target's glibc version, so one .deb serves five systems. dpkg-shlibdeps and RPM's own generator read the binary's NEEDED list; what winit and wgpu load with dlopen is named by hand. The release job needs nine jobs: R = 1 only if pᵢ = 1 for all of them, where R is whether a draft is made and pᵢ is 1 when job i passed. publish.sh refuses unless a = t − t₀ ≥ 86,400 s, where a is the tag's age, t is now and t₀ is the tag's time. Polling every s seconds spends r = 3600 ÷ s requests an hour, against 60 without a token. And the version read, sed piped to head, raced: head exits after the first match, sed dies of SIGPIPE writing the second, and the script exits 141. (Figs. P5 and P6.)

!html(treadcore-packages/form/pass3.html)

<!-- /form:passes -->

## I. What you need

<!-- form:map1 -->

!html(treadcore-packages/form/map1.html)

<!-- /form:map1 -->

| piece | what it is | where in treadcore |
| --- | --- | --- |
| a Cargo workspace | the game's crates, one version | `Cargo.toml` |
| a Bevy dependency block | the engine, with only the features used | `Cargo.toml`, `[workspace.dependencies.bevy]` |
| package metadata | what cargo-deb and cargo-generate-rpm need | `source/treadcore-client/Cargo.toml` |
| a WiX source | the Windows installer | `packaging/windows/treadcore.wxs` |
| a desktop entry and icon | shared by every Linux route | `packaging/` |
| a release check | the procedure as a script | `scripts/release.sh`, `make release` |
| a git hook | runs the check before a tag leaves | `.githooks/pre-push`, `make hooks` |
| a workflow | builds, tests, drafts | `.github/workflows/packages.yml` |
| a publish script | crates.io, a day after the tag | `scripts/publish.sh`, `make publish` |
| a build table | what is published, for the site | `scripts/builds.sh`, `make builds` |

<!-- form:s1 -->

!html(treadcore-packages/form/s1.html)

<!-- /form:s1 -->

Rust from rustup or the distribution, either: nothing here pins a
toolchain beyond `rust-version` in the workspace.

<!-- form:g2 -->

!html(treadcore-packages/form/g2.html)

<!-- /form:g2 -->

## II. The Bevy template

<!-- form:map2 -->

!html(treadcore-packages/form/map2.html)

<!-- /form:map2 -->

Bevy's default features pull in a 3D renderer, audio, glTF, animation
and more. A 2D game that turns them off builds faster, links smaller
and has fewer system dependencies to package. Define Bevy **once**, in
the workspace, so every crate that uses it resolves to the same
features and the same artifacts:

```toml
# Cargo.toml (workspace root)
[workspace]
resolver = "2"
members = ["source/treadcore-sim", "source/treadcore-client", "..."]

[workspace.package]
version = "0.1.0-rc.3"          # the one version: crates, packages, tags
edition = "2021"
rust-version = "1.85"           # what the code needs; any newer toolchain builds it
license = "MIT"
repository = "https://github.com/treadcore/treadcore"
homepage = "https://treadcore.org"

[workspace.dependencies]
# Internal crates with a version as well as a path: crates.io refuses a
# package whose dependency has only a path.
treadcore-sim = { path = "source/treadcore-sim", version = "0.1.0-rc.3" }

[workspace.dependencies.bevy]
version = "0.17"
default-features = false
features = [
    "std", "multi_threaded", "bevy_log", "bevy_asset", "bevy_color", "bevy_state",
    "bevy_window", "bevy_winit", "wayland", "x11", "bevy_input_focus",
    "bevy_render", "bevy_core_pipeline", "bevy_sprite", "bevy_sprite_render",
    "bevy_text", "default_font", "bevy_ui", "bevy_ui_render", "bevy_gizmos",
]
```

<!-- form:s2 -->

!html(treadcore-packages/form/s2.html)

<!-- /form:s2 -->

A crate takes it with `bevy = { workspace = true }`. Two things about
this list matter for packaging:

- **`wayland` and `x11` are both on.** The window runs native on
  Wayland and under X11 alike. On Windows and macOS these two features
  compile to nothing, so the same list builds everywhere: the Windows
  and macOS jobs of the workflow use it unchanged.
- **No `bevy_audio`.** So no ALSA library is linked into the window,
  and no package has to require one. (The build still wants ALSA's
  headers on Linux, through a dependency's build script; the packages
  do not.)

<!-- form:g3 -->

!html(treadcore-packages/form/g3.html)

<!-- /form:g3 -->

<!-- form:b1 -->

!html(treadcore-packages/form/b1.html)

<!-- /form:b1 -->

A profile sized for the machine the game is developed on, and one for
release binaries:

```toml
[profile.release]
opt-level = 3
lto = false
codegen-units = 16      # the link stays under a gigabyte on a 6 GB machine

[profile.dist]          # for a binary to hand to someone, when time allows
inherits = "release"
lto = "thin"
codegen-units = 1
```

<!-- form:g4 -->

!html(treadcore-packages/form/g4.html)

<!-- /form:g4 -->

The window's `name` is the Wayland app id and the X11 window class. It
must match the desktop entry's file name, or launchers and taskbars
cannot give the window its name and icon:

```rust
// source/treadcore-client/src/main.rs
let mut window = Window {
    title: "treadcore".into(),
    name: Some("org.treadcore.treadcore".into()),   // = org.treadcore.treadcore.desktop
    present_mode: PresentMode::AutoVsync,
    ..default()
};
```

<!-- form:s3 -->

!html(treadcore-packages/form/s3.html)

<!-- /form:s3 -->

## III. The multi-target build

<!-- form:map3 -->

!html(treadcore-packages/form/map3.html)

<!-- /form:map3 -->

**Native runners, not cross-compilation.** A Bevy window links system
libraries (Wayland, xkbcommon, the GPU stack) whose headers and
`.so` files must be the target's. Cross-compiling that is possible and
fragile; GitHub gives free native runners for x86-64 and ARM64 Linux,
Windows and Apple-silicon macOS, so each package is built where it
runs:

<!-- form:g5 -->

!html(treadcore-packages/form/g5.html)

<!-- /form:g5 -->

| target triple | runner | packages |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `.deb` amd64 |
| `aarch64-unknown-linux-gnu` | `ubuntu-22.04-arm` | `.deb` arm64 |
| `x86_64-unknown-linux-gnu` | `fedora:41` container | `.rpm` x86_64 |
| `aarch64-unknown-linux-gnu` | `fedora:41` on `ubuntu-22.04-arm` | `.rpm` aarch64 |
| `x86_64-pc-windows-msvc` | `windows-latest` | `.msi`, zip |
| `aarch64-apple-darwin` | `macos-14` | zip of `Treadcore.app` |
| `x86_64-linux`, `aarch64-linux` (Nix) | `ubuntu-latest` + Nix | the flake |
| `aarch64-unknown-linux-musl` | Copal (by hand) | `make install` |

<!-- form:s4 -->

!html(treadcore-packages/form/s4.html)

<!-- /form:s4 -->

**Build where the glibc is the oldest you want to support.** A binary
linked on Ubuntu 22.04 needs glibc 2.35 or newer, so one `.deb` serves
Debian 12, Ubuntu 22.04 and 24.04 and Mint 21 and 22. Built on 24.04 it
would refuse Debian 12. The `.rpm` is built in a Fedora container for
the same reason, the other way round: Fedora's own libraries and its own
dependency generator.

<!-- form:s5 -->

!html(treadcore-packages/form/s5.html)

<!-- /form:s5 -->

<!-- form:b2 -->

!html(treadcore-packages/form/b2.html)

<!-- /form:b2 -->

The build job, for one row of the table:

```yaml
deb:
  strategy:
    matrix:
      include:
        - { runner: ubuntu-22.04, arch: amd64 }
        - { runner: ubuntu-22.04-arm, arch: arm64 }
  runs-on: ${{ matrix.runner }}
  steps:
    - uses: actions/checkout@v4
    - name: system packages (scripts/deps.sh, Debian line)
      run: sudo apt-get update && sudo apt-get install -y build-essential pkg-config
           libwayland-dev libxkbcommon-dev libasound2-dev libudev-dev libvulkan1 mesa-vulkan-drivers
    - uses: dtolnay/rust-toolchain@stable
    - run: cargo build --release --locked -p treadcore-client -p treadcore-server
    - run: cargo install --locked cargo-deb
    - run: cargo deb -p treadcore-client --no-build -o "treadcore-$VERSION-linux-${{ matrix.arch }}.deb"
```

<!-- form:g6 -->

!html(treadcore-packages/form/g6.html)

<!-- /form:g6 -->

`--locked` builds what `Cargo.lock` says, so the package is the code
that was tested. The system packages are the same list `make deps`
prints for a user on that distribution, from `scripts/deps.sh`: one
source for "what does this need", used by people and by CI alike.

<!-- form:g7 -->

!html(treadcore-packages/form/g7.html)

<!-- /form:g7 -->

## IV. Packages that bring what they need

<!-- form:map4 -->

!html(treadcore-packages/form/map4.html)

<!-- /form:map4 -->

A package must install everything the program needs at run time, and
nothing it does not. Rust itself is **never** a dependency of a binary
package; users who build from source bring their own toolchain, from
rustup or their distribution.

<!-- form:g8 -->

!html(treadcore-packages/form/g8.html)

<!-- /form:g8 -->

Two kinds of runtime dependency, handled two ways:

- **Linked** libraries appear in the binary's `NEEDED` list. Let the
  tools read them: cargo-deb's `$auto` runs `dpkg-shlibdeps`, and
  cargo-generate-rpm's `auto-req` runs RPM's own generator.
- **Loaded at run time** (`dlopen`) libraries are invisible to those
  tools. winit loads Wayland and xkbcommon this way, and wgpu loads the
  Vulkan loader, which loads a driver. Name them by hand.

<!-- form:s6 -->

!html(treadcore-packages/form/s6.html)

<!-- /form:s6 -->

```toml
# source/treadcore-client/Cargo.toml
[package.metadata.deb]
name = "treadcore"
section = "games"
depends = "$auto, libwayland-client0, libwayland-cursor0, libxkbcommon0, libvulkan1, mesa-vulkan-drivers"
recommends = "libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libxkbcommon-x11-0"
assets = [
    ["target/release/treadcore", "usr/bin/", "755"],
    ["target/release/treadcore-server", "usr/bin/", "755"],
    ["../../packaging/org.treadcore.treadcore.desktop", "usr/share/applications/", "644"],
    ["../../packaging/treadcore.svg", "usr/share/icons/hicolor/scalable/apps/", "644"],
]

[package.metadata.generate-rpm]
name = "treadcore"
auto-req = "auto"     # RPM's own generator where rpm-build is installed
assets = [
    { source = "target/release/treadcore", dest = "/usr/bin/treadcore", mode = "755" },
    # ...
]
[package.metadata.generate-rpm.requires]
libwayland-client = "*"
libxkbcommon = "*"
vulkan-loader = "*"
mesa-vulkan-drivers = "*"
```

`mesa-vulkan-drivers` carries **lavapipe**, Vulkan on the CPU, so a
machine with no GPU still opens the window. X11 libraries are
*recommended*, not required: they matter only in an X11 session.

<!-- form:g9 -->

!html(treadcore-packages/form/g9.html)

<!-- /form:g9 -->

<!-- form:b3 -->

!html(treadcore-packages/form/b3.html)

<!-- /form:b3 -->

**Version strings differ by format.** Cargo's `0.1.0-rc.3` is a
pre-release; Debian spells that `0.1.0~rc.3` (cargo-deb converts it),
and RPM refuses a `-` in a version outright:

```sh
cargo generate-rpm -p source/treadcore-client \
    --set-metadata 'version = "0.1.0~rc.3"'      # ~ sorts before the release
```

<!-- form:s7 -->

!html(treadcore-packages/form/s7.html)

<!-- /form:s7 -->

An MSI version is three numbers, so a candidate installs as its
release's number and `AllowSameVersionUpgrades` lets the next candidate
replace it:

```xml
<!-- packaging/windows/treadcore.wxs, built with WiX 5 -->
<Package Name="Treadcore" Manufacturer="Paul Richeson" Version="$(var.Version)"
         UpgradeCode="e85be08f-f494-5999-bac3-8b89ec9ef3cb" Scope="perMachine">
  <MajorUpgrade AllowSameVersionUpgrades="yes" DowngradeErrorMessage="A newer Treadcore is already installed." />
  <StandardDirectory Id="ProgramFiles64Folder"><Directory Id="INSTALLFOLDER" Name="Treadcore" /></StandardDirectory>
  <StandardDirectory Id="ProgramMenuFolder" />
  <Feature Id="Main">
    <Component Directory="INSTALLFOLDER">
      <File Id="treadcore.exe" Source="$(var.BinDir)\treadcore.exe" KeyPath="yes" />
      <Shortcut Id="StartMenuShortcut" Directory="ProgramMenuFolder" Name="Treadcore"
                Target="[#treadcore.exe]" Arguments="--solo" WorkingDirectory="INSTALLFOLDER" />
      <Environment Id="PathEntry" Name="PATH" Value="[INSTALLFOLDER]" Part="last" Action="set" System="yes" />
    </Component>
  </Feature>
</Package>
```

```powershell
dotnet tool install --global wix --version 5.0.2
wix build packaging/windows/treadcore.wxs -arch x64 -d Version=0.1.0 -d BinDir=target/release -o treadcore.msi
```

<!-- form:g10 -->

!html(treadcore-packages/form/g10.html)

<!-- /form:g10 -->

The `UpgradeCode` never changes; it is how Windows knows a newer
treadcore replaces an older one. treadcore's is a UUID derived from the
project's domain, so it can be regenerated and checked:
`uuid.uuid5(uuid.NAMESPACE_DNS, "upgrade.treadcore.org")`.

<!-- form:g11 -->

!html(treadcore-packages/form/g11.html)

<!-- /form:g11 -->

<!-- form:b4 -->

!html(treadcore-packages/form/b4.html)

<!-- /form:b4 -->

**Nix** builds from `Cargo.lock` with no extra hashes, because there
are no git dependencies, and wraps the window with the libraries it
loads at run time, since NixOS has no global library path:

```nix
default = pkgs.rustPlatform.buildRustPackage {
  pname = "treadcore";
  version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
  src = ./.;
  cargoLock.lockFile = ./Cargo.lock;
  cargoBuildFlags = [ "-p" "treadcore-client" "-p" "treadcore-server" ];
  nativeBuildInputs = with pkgs; [ pkg-config makeWrapper ];
  buildInputs = with pkgs; [ alsa-lib udev wayland libxkbcommon vulkan-loader ];
  postFixup = ''
    wrapProgram $out/bin/treadcore --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath (runtimeLibs pkgs)}
  '';
};
```

<!-- form:g12 -->

!html(treadcore-packages/form/g12.html)

<!-- /form:g12 -->

## V. Test every package where its users are

<!-- form:map5 -->

!html(treadcore-packages/form/map5.html)

<!-- /form:map5 -->

A package that builds is not a package that installs. Each one is
installed on a fresh copy of the system it is for, with that system's
own package manager resolving the dependencies, and then run:

```yaml
test-deb:
  needs: [version, deb]
  strategy:
    fail-fast: false
    matrix:
      include:
        - { image: "debian:12", arch: amd64, runner: ubuntu-latest }
        - { image: "linuxmintd/mint22-amd64", arch: amd64, runner: ubuntu-latest }
        - { image: "debian:12", arch: arm64, runner: ubuntu-22.04-arm }
        # ...
  runs-on: ${{ matrix.runner }}
  container: ${{ matrix.image }}
  steps:
    - uses: actions/download-artifact@v4
      with: { name: "deb-${{ matrix.arch }}" }
    - shell: bash
      run: |
        check() {   # run a test; if it fails, its output becomes a public annotation
          if "$@" > out.log 2>&1; then rc=0; else rc=$?; fi; tail -5 out.log
          if [ $rc -ne 0 ]; then echo "::error title=$1 failed (exit $rc)::$(tail -c 1500 out.log | tr '\n\r' '  ')"; exit 1; fi
        }
        check apt-get update
        check env DEBIAN_FRONTEND=noninteractive apt-get install -y ./treadcore-*-linux-${{ matrix.arch }}.deb
        check treadcore --help
        check sh -c '! ldd /usr/bin/treadcore | grep "not found"'
        check test -f /usr/share/applications/org.treadcore.treadcore.desktop
        check sh -c 'treadcore-server --local --seconds 60 --swarm 0 2>&1 | grep "match over"'
```

<!-- form:s8 -->

!html(treadcore-packages/form/s8.html)

<!-- /form:s8 -->

The window cannot open without a display on a runner, so three things
stand in for it: `--help` proves the binary loads, `ldd` proves every
linked library was brought by the package, and a sixty-second bot
match from the installed server proves the game itself runs.

<!-- form:g13 -->

!html(treadcore-packages/form/g13.html)

<!-- /form:g13 -->

<!-- form:b5 -->

!html(treadcore-packages/form/b5.html)

<!-- /form:b5 -->

Two details are earned, not obvious:

- **`if "$@"; then ... else rc=$?`.** GitHub runs bash with `-e`, which
  exits on the first failed command, before a plain `"$@"; rc=$?` could
  record anything.
- **The failure as an annotation.** A job's log needs a login to read,
  even on a public repository; its annotations do not. The first run's
  Fedora failure said only "exit code 1" in public. Now it says why.

<!-- form:g14 -->

!html(treadcore-packages/form/g14.html)

<!-- /form:g14 -->

**The gate.** The release job needs every test:

```yaml
release:
  needs: [version, deb, rpm, windows, macos, test-deb, test-rpm, test-windows, test-macos]
  steps:
    - uses: actions/download-artifact@v4
      with: { path: out, merge-multiple: true }
    - run: cd out && sha256sum * > SHA256SUMS
    - uses: softprops/action-gh-release@v2
      with:
        draft: true
        prerelease: ${{ contains(needs.version.outputs.version, '-') }}
        files: out/*
```

If one package fails anywhere, there is no draft at all. The Nix build
runs beside them but is not in `needs`: it is the newest route, and a
failure there should not hold the others back.

<!-- form:s9 -->

!html(treadcore-packages/form/s9.html)

<!-- /form:s9 -->

## VI. The git hook

<!-- form:map6 -->

!html(treadcore-packages/form/map6.html)

<!-- /form:map6 -->

Nothing above runs unless a tag reaches GitHub, so the last check
belongs before the tag leaves the machine. A `pre-push` hook reads the
refs being pushed on standard input:

```bash
#!/usr/bin/env bash
# .githooks/pre-push
ROOT="$(git rev-parse --show-toplevel)"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
status=0
while read -r local_ref local_sha remote_ref remote_sha; do
    case "$remote_ref" in refs/tags/v*) ;; *) continue ;; esac   # branches pass
    tag="${remote_ref#refs/tags/}"
    if [ "$tag" != "v$VERSION" ]; then
        echo "pre-push: tag $tag is not v$VERSION, the version in Cargo.toml" >&2
        status=1; continue
    fi
    if [ "$(git rev-parse "$local_sha^{commit}")" != "$(git rev-parse HEAD)" ]; then
        echo "pre-push: check out $tag first, so the check runs on what it names" >&2
        status=1; continue
    fi
    "$ROOT/scripts/release.sh" >&2 || { echo "pre-push: release check failed" >&2; status=1; }
done
exit "$status"
```

<!-- form:s10 -->

!html(treadcore-packages/form/s10.html)

<!-- /form:s10 -->

The hook must also refuse a working tree with uncommitted changes. The
check runs on the files on disk, and the tag names a commit: the first
tag for rc.4 was pushed from a tree whose release commit had silently
not been made, the check passed the tree, and the tag named rc.3's
code. The workflow's version job refused it, but the hook should have:

```bash
if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
    echo "pre-push: the working tree has uncommitted changes; commit them so the check runs on what $tag names" >&2
    status=1; continue
fi
```

<!-- form:g15 -->

!html(treadcore-packages/form/g15.html)

<!-- /form:g15 -->

Why had the release commit not been made? Every script read the
version as `sed -n 's/^version = .../p' Cargo.toml | head -1`.
`Cargo.toml` has two lines that match, the workspace's version and
Bevy's `version = "0.17"`; `head` exits after the first, and when `sed`
writes the second after that, `sed` dies of SIGPIPE. Under `set -o
pipefail` the script then exits 141 with no message, sometimes: a race.
Read the first match and stop, so nothing writes into a closed pipe:

```bash
VERSION="$(awk -F'"' '/^version *= /{print $2; exit}' Cargo.toml)"
```

<!-- form:s11 -->

!html(treadcore-packages/form/s11.html)

<!-- /form:s11 -->

Hooks are not cloned with a repository; each checkout turns them on:

```make
hooks:
	@git config core.hooksPath .githooks
```

<!-- form:g16 -->

!html(treadcore-packages/form/g16.html)

<!-- /form:g16 -->

`git push --no-verify` skips a hook, which is the point: skipping it is
deliberate and visible, not an accident.

<!-- form:g17 -->

!html(treadcore-packages/form/g17.html)

<!-- /form:g17 -->

## VII. The release check: documentation is part of the build

<!-- form:map7 -->

!html(treadcore-packages/form/map7.html)

<!-- /form:map7 -->

`scripts/release.sh` (`make release`) is the procedure as code. It
changes nothing but build output, and stops at the first failure:

1. the version agrees in `Cargo.toml`, the path dependencies and a
   `CHANGELOG.md` heading;
2. `make test` passes and `make build` prints **no warnings**;
3. **the pictures are of this version**: `make shoot` drives the window
   through a fixed match and writes `reports/images/MANIFEST-<version>.txt`;
   every listed frame must exist, be non-empty, be newer than the
   window's newest source file, and be shown by the player's guide or
   the site;
4. the documents name the guide, and every image they show is a file;
5. `cargo publish --dry-run` packages the first crate.

<!-- form:s12 -->

!html(treadcore-packages/form/s12.html)

<!-- /form:s12 -->

The picture rule is the one that pays. The first candidate's gallery
held three zero-byte frames for half a day; a frame older than the code
shows a window that no longer exists. Both now stop a release:

```bash
since="$(stat -c %Y "$ROOT"/source/treadcore-client/src/*.rs | sort -n | tail -1)"
while read -r f; do
    [ -s "$IMG/$f" ] || { bad "$f missing or empty"; continue; }
    [ "$(stat -c %Y "$IMG/$f")" -ge "$since" ] || { bad "$f is older than the window: shoot again"; continue; }
    grep -q "$f" "$GUIDE" "$ROOT/index.html" || bad "$f is taken but no document shows it"
done < "$MAN"
```

<!-- form:g18 -->

!html(treadcore-packages/form/g18.html)

<!-- /form:g18 -->

**Capture the window, not the screen.** The first frames for rc.3 were
taken as a region of the screen where the game window stood, and a
terminal the author was typing in sat over it: the pictures showed the
terminal, and every check above passed, because the files were there,
fresh and shown. The shoot now captures the game window by its
compositor id, whatever is on screen, and refuses any frame that is not
the window's size or lacks the bezel's gray down its left edge:

```bash
sid_of() { hyprctl clients -j | python3 -c "import json,sys; c=[c for c in json.load(sys.stdin) if c['pid']==$1]; print(c[0]['stableId'] if c else '')"; }
frame() { grim -T "$(sid_of "$PID")" "$S/$1.png"; }    # the toplevel, not a region
```

<!-- form:s13 -->

!html(treadcore-packages/form/s13.html)

<!-- /form:s13 -->

A check that a file exists is not a check of what it shows; a check of
what it shows can be cheap: one column of pixels.

<!-- form:g19 -->

!html(treadcore-packages/form/g19.html)

<!-- /form:g19 -->

<!-- form:b6 -->

!html(treadcore-packages/form/b6.html)

<!-- /form:b6 -->

A feature is not done until the guide shows it: its frame is added to
`scripts/shoot.sh`, the guide's section is written against the frame,
and from then on the check holds the two together.

<!-- form:g20 -->

!html(treadcore-packages/form/g20.html)

<!-- /form:g20 -->

## VIII. The publishing limit

<!-- form:map8 -->

!html(treadcore-packages/form/map8.html)

<!-- /form:map8 -->

Two things cannot be undone: a version on crates.io (it can be yanked,
never removed) and a published GitHub release that people have
downloaded. Both wait **at least a day after the tag**. The tagged
build is lived with for a day; anything found in it makes a new
candidate, not a published version. The script enforces it:

```bash
# scripts/publish.sh (make publish)
tagged="$(git for-each-ref --format='%(taggerdate:unix)%(committerdate:unix)' "refs/tags/v$VERSION" | cut -c1-10)"
age=$(( $(date +%s) - tagged ))
if [ "$age" -lt 86400 ]; then
    die "v$VERSION was tagged $((age / 3600)) h ago; publish no sooner than $(date -d "@$((tagged + 86400))")"
fi
for c in treadcore-sim treadcore-proto treadcore-net treadcore-brain treadcore-client; do
    cargo publish -p "$c"      # in dependency order; cargo waits for each to reach the index
done
```

<!-- form:s14 -->

!html(treadcore-packages/form/s14.html)

<!-- /form:s14 -->

The crates go in dependency order because crates.io will not accept a
crate whose dependency is not yet in its index. `make token` stores the
crates.io token through `cargo login`, in `~/.cargo/credentials.toml`,
never in the repository.

<!-- form:s15 -->

!html(treadcore-packages/form/s15.html)

<!-- /form:s15 -->

## IX. API usage

<!-- form:map9 -->

!html(treadcore-packages/form/map9.html)

<!-- /form:map9 -->

Two rate limits shape the pipeline:

- **GitHub's REST API allows 60 unauthenticated requests an hour per IP
  address** (5,000 with a token). Watching a workflow from a script by
  polling every few seconds would spend that in minutes; the polling in
  this work was once a minute, against one endpoint, and stopped when
  the run finished. When one endpoint returned 502 for a while, the
  same results were read from another (`/commits/<tag>/check-runs`)
  rather than retried in a loop.
- **A web page that calls the API spends the visitor's quota**, and
  every visitor behind one office NAT shares it. treadcore's download
  page first did exactly that. It no longer calls any API.

<!-- form:g21 -->

!html(treadcore-packages/form/g21.html)

<!-- /form:g21 -->

<!-- form:b7 -->

!html(treadcore-packages/form/b7.html)

<!-- /form:b7 -->

Instead, the maintainer asks once, at publish time:

```bash
make builds      # scripts/builds.sh: at most three requests
```

<!-- form:s16 -->

!html(treadcore-packages/form/s16.html)

<!-- /form:s16 -->

It reads the newest published release and its assets, the check runs
of the release commit (which package passed its test where), and the
crate's version from crates.io, then writes `builds.json` and embeds
the same data in `index.html` and `download.html`:

```html
<script type="application/json" id="builds"><!-- BUILDS: written by make builds -->{...}</script>
```

<!-- form:s17 -->

!html(treadcore-packages/form/s17.html)

<!-- /form:s17 -->

The pages render their links and the build grid from that block. A
visitor costs no API request; the data is as fresh as the last release,
which is exactly as fresh as it can usefully be. The script prints the
remaining quota after each call, and honors `GITHUB_TOKEN` if set.

<!-- form:g22 -->

!html(treadcore-packages/form/g22.html)

<!-- /form:g22 -->

## X. The build grid

<!-- form:map10 -->

!html(treadcore-packages/form/map10.html)

<!-- /form:map10 -->

`index.html`, under "Where it is built, and for what", shows one row
per target: the system, the architecture, the form (`.deb`, `.rpm`,
`.msi`, zip, flake, `make install`, `cargo install`), checkboxes for
**built**, **tested there** and **published**, and the runtime
dependencies, with the release, its build date and the crate's version
underneath. Each box is read from the data `make builds` wrote: built
if the release has the file, tested if that system's job in the
workflow passed, published if the release is public. Source routes show
"by hand" where the author tests them on his own machine (Copal, Alpine) and a
dash where nobody has yet.

<!-- form:s18 -->

!html(treadcore-packages/form/s18.html)

<!-- /form:s18 -->

## XI. Results

<!-- form:map11 -->

!html(treadcore-packages/form/map11.html)

<!-- /form:map11 -->

**0.1.0-rc.2**, the first run of the workflow:

| job | result |
| --- | --- |
| build: .deb amd64, .deb arm64, .rpm x86_64, .rpm aarch64, Windows, macOS | all passed |
| .deb installed and played: Debian 12, Debian 13, Ubuntu 22.04, Ubuntu 24.04, Linux Mint 22 | all passed |
| .rpm installed and played: Fedora 41, Fedora 42 | **both failed** |
| Windows zip run, macOS app verified and run | passed |
| Nix flake built and run | passed |
| draft release | **not made**: the gate held |

<!-- form:s19 -->

!html(treadcore-packages/form/s19.html)

<!-- /form:s19 -->

The `.rpm` failed on both Fedoras, so the package, not one release of
Fedora, was at fault. Its logs needed a login; its annotations said
only "exit code 1". Inspecting a locally built `.rpm` with `rpm -qp
--requires` showed the builtin dependency reader's output, faithful to
that (musl) binary but not something to trust blind. rc.3 makes the
`.rpm` with RPM's own generator inside the Fedora build container, and
every test now publishes its failing output.

<!-- form:g23 -->

!html(treadcore-packages/form/g23.html)

<!-- /form:g23 -->

<!-- form:b8 -->

!html(treadcore-packages/form/b8.html)

<!-- /form:b8 -->

**0.1.0-rc.3**:

| job | result |
| --- | --- |
| build: .deb amd64 and arm64, .rpm x86_64 and aarch64, macOS | all passed |
| .deb installed and played: Debian 12 (amd64, arm64), Debian 13, Ubuntu 22.04, Ubuntu 24.04 (amd64, arm64), Linux Mint 22 | all seven passed |
| .rpm installed and played: Fedora 41, Fedora 42 (x86_64, aarch64) | **all three passed**: RPM's own generator fixed it |
| macOS app verified and run; Nix flake built and run | passed |
| Windows: build | **failed**, in the new MSI step |
| draft release | not made: the gate held again |

The Windows failure is the lesson of rc.2 again, one step over: the
tests now published their errors, the build steps did not, so the
public record said "exit code 1". The likely cause is that `dotnet tool
install --global` puts `wix` in a folder that joins PATH only in the
next step. rc.4 calls WiX by its path and publishes any build error as
an annotation. WiX itself cannot be tried off Windows: on Linux it
warns that it supports only Windows and then misreads every backslash.

<!-- form:g24 -->

!html(treadcore-packages/form/g24.html)

<!-- /form:g24 -->

**0.1.0-rc.4** was tagged on the wrong commit (section VI) and refused by the workflow's version job. **0.1.0-rc.5** carries its changes. Every .deb, .rpm, macOS and Nix job
passed again; the Windows build failed, and this time the public record
said exactly why, because the MSI step now publishes WiX's own error:

```
treadcore.wxs(44) : error WIX0367: The Component/@Guid attribute's value '*' is not
valid for this component ... Components with more than one file cannot use an
automatically generated guid unless a versioned file is the keypath ...
```

<!-- form:g25 -->

!html(treadcore-packages/form/g25.html)

<!-- /form:g25 -->

The guide and the license had shared a component. A Rust `.exe` carries
no version resource, so nothing in that component was "versioned", and
WiX could not derive its id. One file a component fixes it. The PATH
fix of rc.4 was right: WiX ran.

<!-- form:g26 -->

!html(treadcore-packages/form/g26.html)

<!-- /form:g26 -->

<!-- form:b9 -->

!html(treadcore-packages/form/b9.html)

<!-- /form:b9 -->

**0.1.0-rc.6**: every job passed, 21 of 21, and the draft release was
made.

<!-- form:g27 -->

!html(treadcore-packages/form/g27.html)

<!-- /form:g27 -->

| job | result |
| --- | --- |
| builds: .deb amd64 and arm64, .rpm x86_64 and aarch64, Windows (.msi and zip), macOS | passed |
| .deb installed and played: Debian 12 (amd64, arm64), Debian 13, Ubuntu 22.04, Ubuntu 24.04 (amd64, arm64), Linux Mint 22 | passed |
| .rpm installed and played: Fedora 41, Fedora 42 (x86_64, aarch64) | passed |
| Windows: the .msi installed silently, Start Menu and PATH checked, a match from Program Files, uninstalled; the zip run | passed |
| macOS: signature verified, a match played; Nix: built, a match played | passed |
| draft release with SHA256SUMS | **made** |

Five candidates to get there, and each failure was found before
anything was public: the `.rpm` (rc.2), the Windows PATH (rc.3), a tag
on the wrong commit (rc.4), the MSI's components (rc.5). The draft is
published, and `make publish` run, no sooner than a day after the tag.

<!-- form:s20 -->

!html(treadcore-packages/form/s20.html)

<!-- /form:s20 -->

## XII. What to take from this

<!-- form:map12 -->

!html(treadcore-packages/form/map12.html)

<!-- /form:map12 -->

1. Build each target natively, on the oldest system you support.
2. Let the tools read linked libraries; name what is loaded at run time.
3. Test the package, not the binary: install it where its users are,
   with their package manager, and run it.
4. Gate the release on those tests, and make failures readable in
   public.
5. Put the check before the tag leaves the machine: a hook.
6. Treat the documentation as part of the build: pictures of this
   version, every one shown.
7. Wait a day before anything that cannot be undone.
8. Spend API calls once, at release time, never per page view.

<!-- form:s21 -->

!html(treadcore-packages/form/s21.html)

<!-- /form:s21 -->

<!-- form:data -->

## Test Data and Simulations

The measurements are the packages workflow's own runs on GitHub, one for each candidate tag pushed on 13 October 2026, rc.2 to rc.6. Each run builds every package on its native runner; installs each .deb and .rpm on fresh copies of the systems it is for, with their own package managers, then runs treadcore --help, looks for a library ldd cannot find, checks for the desktop file and plays a sixty-second bot match from the installed server; verifies and runs the macOS app and the Windows zip, and in rc.6 installs the .msi silently and plays a match from Program Files; and builds the Nix flake and plays a match from it. The release job makes a draft only when every job it needs has passed. rc.4 was refused by the workflow's version job, so the report gives no results for it.

| Candidate | Builds | Debian family: installed and played | Fedora: installed and played | Windows | Draft release |
|---|---|---|---|---|---|
| 0.1.0-rc.2 | all passed | 5 systems: all passed | Fedora 41, 42: both failed | zip run: passed | not made: the gate held |
| 0.1.0-rc.3 | Linux and macOS: passed | all seven passed | all three passed | build failed, in the new MSI step | not made: the gate held again |
| 0.1.0-rc.4 | tagged on the wrong commit | none | none | none | refused by the version job |
| 0.1.0-rc.5 | Linux, macOS and Nix: passed | passed | passed | build failed: WIX0367, in public | not made |
| 0.1.0-rc.6 | all passed, the .msi and zip too | passed | passed | the .msi installed silently; the zip run | made: 21 of 21 jobs passed |

!html(treadcore-packages/form/data.html)

Neither chart is a simulation. Fig. T1 is a replay of the install tests in the table above, from Section XI's three tables, and Fig. T2 a replay of Section IX's figures: 60 requests an hour without a token, at most three for make builds, and none for a visitor. The report runs no model forward; the workflow's runs are its experiments.

<!-- /form:data -->

## References

1. cargo-deb, https://github.com/kornelski/cargo-deb
2. cargo-generate-rpm, https://github.com/cat-in-136/cargo-generate-rpm
3. WiX Toolset, https://wixtoolset.org
4. GitHub REST API rate limits, https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api
5. GitHub Actions workflow commands (annotations), https://docs.github.com/en/actions/reference/workflow-commands-for-github-actions
6. treadcore, `documentation/RELEASE.md` sections 4 and 6; journals 0018 to 0021.
