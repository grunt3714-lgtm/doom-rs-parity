# Cases and output

Both programs are run the same way:

    refdoom MODE CASE OUT      the original (ref/)
    doom-rs MODE CASE OUT      the port

and must write the same text. The authority is `ref/headless/main.c`; this page
is a guide to it. All hashes are 64-bit FNV-1a, printed as 16 hex digits.

## What is compared

Time is virtual. One displayed frame is one game tic (1/35 s), and each frame
carries exactly 1260 stereo samples (44100 / 35). During a screen melt frames
and sound go on while the game stands still.

| mode | output |
|---|---|
| `sim` | `T n prndindex hash`: the whole game state after each tic (`dump_state` lists the fields) |
| `video` | `F n hash`: the 320x200 palette indices, then the 768 palette bytes after gamma, low two bits cleared |
| `audio` | `A n hash`: 1260 stereo s16le frames |
| `full` | both `F` and `A` |
| `math`, `mus`, `opl` | one part, no game data: fixed point and tables, MUS to MIDI, the OPL3 emulator |
| `wad`, `tables`, `gfx`, `map`, `view`, `snd` | one part, after the game data is loaded |

Every output ends with `END ok`, `END quit` (the game left by itself, exit
status 0) or `END error` (the original stopped with a fatal error, such as "no
more visplanes" or "Savegame buffer overrun"). The port must stop at the same
point. The text of the message is not compared.

## Case directives

    iwad NAME                 doom1, freedoom1 or freedoom2; file $WADS/NAME.wad
    args ...                  command line arguments of the original
    tics N                    stop after N frames (sim: N game tics)
    key TIC DOWN CODE         key event before input poll TIC (codes: doomkeys.h)
    mouse TIC BUTTONS DX DY
    demo HEX                  a demo lump, played with -playdemo
    exit TIC SECRET           G_ExitLevel / G_SecretExitLevel
    act TIC LINE SPECIAL HOW  set off a line special (use, cross, shoot) or, with
                              HOW 3, set the special of the player's sector
    spawn TIC TYPE DISTANCE   put a thing in front of the player
    kill TIC                  kill everything shootable but the player

`do_act` in `main.c` defines the last three. The directives of the component
modes are in the `probe_*` functions.

## Where the original leaves something undefined

The game code in `ref/chocolate-doom` is unmodified. The layer in `ref/headless`
fixes what C, SDL or the clock leave open, and the port must do the same:

* **Reads of memory nobody wrote are 0.** The renderer reads gaps in composite
  textures, and up to 127 bytes past the end (3 before the start) of short
  textures. In C those are heap leftovers. Here every zone block is zeroed and
  has 256 zero bytes on both sides.
* **Sound effects** are resampled by Chocolate Doom's own converter (nearest
  sample, then a float32 low-pass filter), never by SDL's, whose result differs
  between SDL versions. Mixing order and rounding: `fake_sdl.c`.
* **OPL detection** waits twice; each wait generates 64 samples that are thrown
  away, which moves the emulator's phase.
* Volume and panning changes take effect at the next tic's samples.
* The disk icon is not drawn (it depends on the machine's file reads).
* Settings are Chocolate Doom's defaults: OPL2 music, 8 sound channels, 44100 Hz.

## Finding a difference

    sh scripts/check.sh play sim 7 10            # kind, mode, seed, cases
    KEEP=/tmp/k sh scripts/check.sh play sim 7   # keep the case and both outputs
    sh ref/headless/build.sh /tmp/refdoom
    WADS=wads REFDOOM_DUMP=/tmp/f /tmp/refdoom video CASE OUT -v

`-v` prints the full state in `sim`, writes every frame as a PPM in `video` and
`view`, and the raw samples in `audio`. Because the first differing line names
the tic, dump that tic from both programs and compare.
