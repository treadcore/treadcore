# Four Reports from orrery on treadcore.org

**Check-in report CI-118.** Paul Richeson, treadcore.org; Claude Code
(Claude Opus 5.5) as the pair, in a Claude Code session on the Mac
driving orrery. 4 December 2026.
Companion records: journal 0146; CHANGELOG.md; documentation/INDEX.md.

---

## Abstract

Four of orrery's lab reports of 4 December are posted on treadcore.org,
each its page and its Markdown in `reports/`, a card on the reports page,
and a row in the index. The newest, *Two Worlds on One Kernel*, tells how
saskatchewan's RTX 4060 Ti began training under Alpine Linux through an
Ubuntu shim of glibc. The others are *Every Test, and What It Says About
the Nets*, *Alpine CUDA Mode* and *Where the Tank Looks*. Nothing in the
game or its brains changes.

## I. Intent

Paul, 4 December 2026, as saskatchewan's card and CPUs both took the
fleet's work:

> "ok. i see it. now saskatchewan has GPU and CPU . great jobb. document. create visualizations. describe the importantance. Write IEEE of this amazing feat of getting Cuda starting from 12.9 converted on Alpine Linux using an Ubuntu Shim of libc . Describe in a outside in. eli5, tripple pass explanation IEEE style. List the equipment and the goal of getting a trained net, adding new features of attention and matrix math of nets. Be very visual. draw conceptual, and animate. publish this and all the write ups to documentation link from orreryq.com treadcore.org. also I see GPU does not sway pegged, is it compiling programs then running them. is this normal. what is this turn around. i see saskatchewan is working hard. but gpu is not pegged 100% of timne."

## II. What Is Posted

| Page | What it is |
|---|---|
| `reports/2026-12-04-two-worlds-on-one-kernel.html` | CUDA 12.9 on Alpine through an Ubuntu shim of glibc: outside in, every section told three times, the equipment, the goal of a trained net, its matrix math and attention; twelve pictures, five animated |
| `reports/2026-12-04-every-test.html` | the compilers timed (cicc 136.8 s, ptxas 32.2 s of a 173 s build), the net described, twelve tests each drawn, the improvements to the nets |
| `reports/2026-12-04-alpine-cuda-mode.html` | every command of the install and its output, four runs and two fixes, the boot, the test, the full memory, the same answers as a Pascal card |
| `reports/2026-12-04-where-the-tank-looks.html` | attention for the tank's senses, the anchor locked, the census, E2's errors, selection's reliability, ATTEND proved on the card and its trial begun |

## III. Verification

Each page is orrery's own build of its Markdown, checked there by
`tools/report/check.py report NAME` (sections, references, figures) and
looked at rendered. The Markdown beside each page is the source, copied
as it is.

## IV. What Is Not Done

The films of these reports are on orreryq.com (`docs/NAME-film.html`
there), not copied here. The earlier orrery reports since 5 November are
listed on orreryq.com's reports page and are not posted here one by one.
