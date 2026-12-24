<!-- SPDX-License-Identifier: MIT -->
# huc6270-rust

> **Lineage:** huc6270-python → **huc6270-rust** → huc6270-rust-fast · pinned by pcengine-rust
> (and through it supergrafx-rust, pcenginecd-rust) · fixes start in huc6270-python and flow down
> by merges · [family charter](https://github.com/alewman/emulator-lineage/blob/main/docs/charter.md)

The Hudson HuC6270 is the video chip of NEC's PC Engine (1987, the TurboGrafx-16 abroad); the
SuperGrafx and the PC-FX have two each. It owns the video memory, draws a scrolling background
of tiles and the sprites over it, and tells the processor when things happen on the screen.
This repository is that chip in Rust, transcribed line by line from
[huc6270-python](https://github.com/alewman/huc6270-python), the Python reference where the
chip's behaviour is defined, and checked to do exactly what the Python does.

**Choose this repository** for a HuC6270 in a Rust program. To learn the chip, read
huc6270-python, which has the explanations. It is one chip, not a console: to run a game use
[pcengine-rust](https://github.com/alewman/pcengine-rust). The speed fork is
[huc6270-rust-fast](https://github.com/alewman/huc6270-rust-fast).

## What the chip does in a PC Engine

The processor reaches the chip through four addresses: one selects a register, two carry a
16-bit value a byte at a time. Through them a game fills the chip's own memory (32,768 16-bit
words) with tile pictures, a map of which tile goes where, and sprite pictures, and sets the
scroll position and the size and place of the picture. Video memory can only be reached at
certain moments of each line, so the chip makes the processor wait when it asks at the wrong
one. For every dot of every line the chip puts out nine bits, a colour number and whether it
came from a sprite; a second chip, the HuC6260 colour encoder (not here), turns them into
colour and supplies the dot clock and sync pulses. The chip raises one interrupt line for the
events a game enables: the start of vertical blanking, a chosen scan line, a sprite collision,
too many sprites on a line, and the end of a block copy within its memory.

## What works, and what does not

**Works.** Everything the reference had at its commit `adadbe0`: the register file and the
processor's port, the access moments and the wait, line and frame timing (the raster compare
15 dots before the display width's end, the scroll taken once a line 34 dots before the
display start, the vertical blanking flag `vblank_lead` = 24 dots before the display start that
the line's HDS gives), the background, the sprites with priority, collision and overflow, both
block copies, burst mode, the status and interrupt flags, and two options for the PC-FX (a
16-bit port, the display pin as a tenth output bit). State is serialisable with serde; the
host's options are kept out of it.

**Not here.** The reference's option for 65,536 words of video memory (`vram_words`, its
commit `a7170c4`, which `adadbe0` includes) has not been carried to Rust: the crate fits the
32,768 words of the PC Engine, the reference's default, which the checks run it at. Colours,
sync generation and the picture are the HuC6260's, in pcengine-rust. The host calls the chip
at the start of each line and collects each line's row.

**Not known.** This repository adds no evidence about the real chip. Its checks compare it with
huc6270-python, so it is as right as the reference and no more. The reference's README says
what that rests on: manuals and hardware notes, nothing run on a real console, a few fitted
values (the 15 and 34 dots above are fitted to another emulator's behaviour, and the 24 to
photographs), and PC-FX options
that are guesses. The crate is version 0.1.0 and not on crates.io;
depend on it by git revision.

## A short example

```toml
[dependencies]
huc6270 = { package = "huc6270-rust", git = "https://github.com/alewman/huc6270-rust" }
```

```rust
use huc6270::{regs as r, Vdc};

// What a game does: select a register, then send the low byte and the high byte.
fn register(vdc: &mut Vdc, number: usize, value: u16) {
    vdc.write(0, number as u8, 0); // the last argument is the time, in master-clock ticks
    vdc.write(2, value as u8, 0);
    vdc.write(3, (value >> 8) as u8, 0);
}

fn main() {
    let mut vdc = Vdc::new(None, 24, true); // the PC Engine's defaults (vblank_lead 24)
    register(&mut vdc, r::MAWR, 0x0100); // the video-memory address to write at
    register(&mut vdc, r::VRW, 0x1234); // the word; stored when its high byte arrives
    assert_eq!(vdc.vram[0x100], 0x1234);
    assert_eq!(vdc.regs.value[r::MAWR], 0x0101); // the address has stepped on by one
    vdc.hsync(0, 4); // a host starts each line; here 4 master clocks a dot
    assert_eq!(vdc.pixel_row(1365 / 4).len(), 341); // one line's row, a value a dot
}
```

The first four statements are the same program as the reference's README. `cargo test` compiles
and runs this example. Rust 1.85 or newer. [docs/board.md](docs/board.md) has the constructor's
arguments and the options a host sets.

## How it is tested, and what each test proves

The checks show that this crate is the reference in another language. They do not show that
either matches the chip.

| Check | What runs | Passing shows |
| --- | --- | --- |
| Side by side with huc6270-python (`scripts/lockstep.py`) | 80 generated cases, a few hundred processor accesses each over three frames, across both port widths, three dot clocks, several line lengths and every option | 80 of 80 identical: every value read with its time and the processor's wait, a checksum of every row, the interrupt line, and the final video memory, sprite table and registers |
| Seeded faults (`scripts/seeded_faults.py`) | 59 one-line faults put into the code one at a time: the 36 of 2026-12-07 (the vblank one replaced by five), 18 for the raster compare and the scroll's place (three updated), and one for the scroll taken past the next sync | 59 of 59 caught: the checks can fail (three were missed at first, and the cases were widened until they were caught) |
| `cargo test` | 23 unit tests (two of a cropped row, the 17 that huc6270-python `ee7c482` added or changed, and the 4 `adadbe0` added: the blanking flag 24 dots before the display start at five HDS and three dot clocks, `vblank_lead` counting back, a display that never starts, the first display line at BYR at every HDS) and this README's example | 24 pass |
| pcengine-rust's own checks | the chip inside a whole console, against pcengine-python | recorded in that repository |

The first three rows were last run on 2026-12-24 at `9cf60cc` (`scripts/ladder.sh --faults`,
branch `carry-pce-line`): 80 of 80 cases identical to huc6270-python `adadbe0` (fresh
reference traces), 59 of 59 faults caught, `cargo test --release` 24 passed.
[docs/status.md](docs/status.md) has each command, count, commit and date.

```console
cargo test --release                     # seconds, needs nothing else
PYTHON=pypy3 scripts/fetch_reference.sh  # huc6270-python at its pinned commit, into external/
scripts/ladder.sh                        # format, lints, tests, the 80 cases; needs rustup
scripts/ladder.sh --faults               # the same, then the 59 faults
```

Continuous integration runs the format check, the lints and `cargo test`; the side-by-side
cases and the faults are run by hand.

## Where it sits in the family

This is one of a family of emulators that keeps three versions of each part. The Python one is
the specification, where hardware behaviour is defined and corrected; the Rust one (this)
transcribes it line by line and must match it on every value and every row; the fast one makes
that faster without changing a result. So a wrong behaviour found here is not fixed here: it is
reported to huc6270-python with a way to reproduce it, fixed there, and carried down. This
crate transcribes huc6270-python commit `adadbe0` (the blanking flag hanging from the display
start and the early latch, 2026-12-23); `a7170c4`'s `vram_words` option, which lies between
`adadbe0` and the `bd8ac38` it was first transcribed from, is not carried. It was
pcengine-rust's video module until 2026-12-07, when the chip became a repository of its own
because a second machine (the PC-FX) needs it. [pcengine-rust](https://github.com/alewman/pcengine-rust)
depends on it at `c9370fc` on `main`, and at `9cf60cc` on its `carry-pce-line` branch (stacked
on `carry-pce-raster`) pending merge; supergrafx-rust and pcenginecd-rust are built on that
board.

## More to read

- [docs/board.md](docs/board.md): the constructor, the host's options, why they are not saved.
- [docs/status.md](docs/status.md): the checks, with commands, counts, commits and dates.
- [docs/provenance.md](docs/provenance.md): where the code came from.
- The chip itself: huc6270-python's README and pcengine-python's `docs/vdc.md`.

## Licence and credits

MIT ([LICENSE](LICENSE)); [NOTICE.md](NOTICE.md); [docs/provenance.md](docs/provenance.md).

The behaviour is huc6270-python's, and so are its sources: Hudson Soft's HuC6270 manual,
Charles MacDonald's pcetech.txt, the PCEdev wiki, PC-FX_Info's HuC6270 pinout and trap15's PC-FX
pages, and MAME's `huc6270.cpp` and `huc6260.cpp` (BSD-3-Clause, copyright Wilbert Pol), read by
the reference as a description, no code transcribed; the BSD-3-Clause notice in huc6270-python's
NOTICE.md applies to anything taken from MAME's files. No GPL or LGPL source was read for this
crate.
