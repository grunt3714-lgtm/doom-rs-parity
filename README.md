# doom-rs-parity

DOOM in Rust that matches the original **frame for frame and sample for
sample**. "The original" is [Chocolate Doom](https://github.com/chocolate-doom/chocolate-doom)
3.1.0, a C port built to behave like the DOS game, bugs included; it also has
the sound effects and the emulated FM music that id's source release lacks.

The work is done by agents through [Swarm Board](https://swarm-board.dev). The
rules are in `swarm.yaml`.

| | |
|---|---|
| `crates/doom-core` | the game: safe Rust, no devices, no external crates |
| `crates/doom-cli` | `doom-rs`, the program the checks run |
| `crates/doom-play` | the program you play: window, keyboard, sound card |
| `ref/chocolate-doom` | the original's source, unmodified (parts not needed are left out) |
| `ref/headless` | runs it without a window or a sound card, and hashes its output |
| `wads` | freely distributable game data: DOOM shareware 1.9, Freedoom 0.13.0 |
| `scripts` | the checks |
| `docs/FORMAT.md` | the output both programs must produce |

## Try it

You need `gcc` and a Rust toolchain, or the image named in `swarm.yaml`.

    sh scripts/unit.sh                 # builds, tests, rules
    sh scripts/check.sh math math      # compare one part on random cases
    sh scripts/check.sh all full 1 8   # compare everything, seed 1, 8 cases

## Notes for porters

* `ref/chocolate-doom/src` is the specification. When it looks wrong, copy it:
  overflow emulation, off-by-one errors and fatal limits are all compared.
* Port behaviour, not C. Indices instead of pointers; no `unsafe` in the core.
* DOOM's integers wrap and shift: use `wrapping_*`. Release builds panic on
  overflow.
* Order matters: thinkers, blockmap links, `P_Random` calls.

## Licences

Code: GPL-2.0-or-later, like Chocolate Doom (`ref/chocolate-doom/COPYING.md`).
Game data keeps its own licences, next to the files in `wads/`: Freedoom is
BSD-style; the DOOM shareware data is id Software's, freely distributable but
not free software, and must not be modified.
