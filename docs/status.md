<!-- SPDX-License-Identifier: MIT -->
# Status

The gate is `scripts/ladder.sh [--faults]` (after `scripts/fetch_reference.sh`). This crate is
the Rust transcription of huc6270-python, the Python reference: every count here is agreement
with that reference (execution fidelity). Nothing here ran on a real console, and none of it is
evidence about the real chip.

## 2026-12-23: the raster compare and the scroll's place (branch `carry-pce-raster`, gate at `f8025cf`)

Transcribed from huc6270-python `ee7c482` (pcengine-python `docs/raster-line.md`, "What the Rust
versions must carry", items 1-7). The gate is `scripts/ladder.sh --faults` with the reference at
`ee7c482` (`scripts/fetch_reference.sh`, PyPy for the reference), on the gaming PC's WSL2 (16
threads, `nice -n 5`, 2026-12-23 18:18:03-18:19:57 UTC, `JOBS=2`, job-budget 113.93 s, peak
638.3 MiB, oom_kill 0):

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings` (stable) | clean |
| `cargo test --release` | **20 pass**: the two cropped-row tests, the 17 tests `ee7c482` added or changed (`src/raster_tests.rs`), and the README's example |
| Lockstep, `scripts/lockstep.py --cases 80` | **80 of 80 cases identical** to `ee7c482` (fresh reference traces): every value read with its time and the CPU's hold, every row's CRC-32 and the IRQ line, the final VRAM, SAT and registers |
| Seeded faults, `scripts/seeded_faults.py` | **54 of 54 caught**: the 36 before (the BYR fault updated) and 18 new for the new lines; the new ones by `cargo test` |

**What changed.** `src/sequencer.rs`: `RASTER_COMPARE_DOTS` 15 and `SCROLL_LATCH_DOTS` 34
replace `RASTER_COMPARE_CLOCKS` and 16; `rcr_compared` out, `compare_owed` and `stepped` in; the
latch is scheduled in `hsync` with the HDS of that moment, at the display start less 34 dots (at
the step when the display would start past the next step); the raster compare is scheduled at
the display start from HDW and the dot clock, on every line (blanking and burst mode too); a
compare still owed is made at the step; `cr_cache` is taken with the scroll (`seq_first_display_line`,
`seq_compare`). `src/chip.rs`: `bg_y_counter` out; `bg_y_offset` is the vertical scroll counter,
counted where it is taken; `byr_written` is set by either BYR byte and cleared when the scroll is
taken; `latch_scroll(first_line)`. `src/raster_tests.rs` transcribes the tests `ee7c482` added or
changed with the reference's `tests/raster.py` sync generator. The reference pin moves
`bd8ac38` -> `ee7c482`; `a7170c4`'s `vram_words` option, which lies between them, is still not
carried (the crate fits 32,768 words, the reference's default, which the lockstep runs it at).
The saved state's shape changed (item 7): pcengine-rust raises its state version 3 -> 4, and
pcengine-rust's carry pins this crate at `f8025cf`. Nothing here ran on a real console: the
places of the compare and the scroll are OBSERVED on two emulators and FITTED to Mesen2's
numbers (pcengine-python's docs/raster-line.md).

**Branches.** `main` is `5991057`; `carry-pce-raster` is `f8025cf` (this carry: code `f8025cf`
plus this documentation commit). Nothing pushed.

## 2026-12-22: where `main` stands, and the quick check

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| The tests | `cargo test --release` (rustc 1.93.1, a new target directory) | 3 passed: the cropped row, raw pixels of a cropped row, and the README's example (which changed that day) | the documentation branch on `c9370fc`, 2026-12-22 |
| The whole gate with faults | `scripts/ladder.sh --faults` | 80 of 80 cases identical; 36 of 36 faults caught (the table below) | `c9370fc`, 2026-12-07 |

**Not rerun, and why that is taken as safe.** `c9370fc` is the head of `main` and the commit
the ladder ran on: nothing has changed since but documents. The README is compiled into the
crate's documentation tests, so a README change is covered by `cargo test`, rerun above.

**Upstream: one change is waiting.** The reference is huc6270-python `bd8ac38`
(`scripts/fetch_reference.sh`). Its `main` is `a7170c4` (2026-12-08), which adds `vram_words`:
32,768 words (the default, the PC Engine) or the chip's whole 65,536-word space, for the PC-FX.
This crate has no such option (`VRAM_WORDS` is a constant in `src/chip.rs`). The default is
unchanged in the reference, so the PC Engine machines are not affected; a Rust PC-FX would need
the carry: transcribe `a7170c4`, move the pin, widen the generated cases to cover the option.

**Downstream.** pcengine-rust depends on this crate at `c9370fc` (its `Cargo.toml`), and
supergrafx-rust and pcenginecd-rust are built on that board. huc6270-rust-fast, the speed fork,
was made from `c9370fc`; this documentation branch is still to be merged there (it will meet the
fork's own README, which the fork keeps).

**Branches.** `main` equals the public repository's `main` (`c9370fc`). A local branch
`next-due` points at an ancestor of `main` and holds nothing `main` lacks. `docs-2026-12-22` is
local and not pushed.

## 2026-12-07: the crate, broken out of pcengine-rust's `src/vdc/` (reference huc6270-python `bd8ac38`)

`TMPDIR=<a folder with room> JOBS=1 nice taskset -c 0-19,21-31 scripts/ladder.sh --faults`
(rustc 1.93.1, fmt and clippy from rustup stable, the reference on PyPy 7.3.23):

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings` (stable) | clean |
| `cargo test --release` | 3 pass (the cropped row, raw pixels of a cropped row, the README) |
| Lockstep, `scripts/lockstep.py --cases 80` | **80 of 80 cases identical**: every value read with its time and the CPU's hold, every row's CRC-32 and the IRQ line, the final VRAM, SAT and registers; the cases cover both port widths, raw pixels, line lengths 1,364/1,365/1,400 and sync widths 200/237, the three dot clocks, 262/263 lines, every `vblank_dots` choice and both `dma_resumes` readings, a few hundred CPU accesses each over three frames |
| Seeded faults, `scripts/seeded_faults.py` | **36/36 caught** (three were missed by the first case table, which then gained high select bits, the 128 increment and a late display start; recorded here) |

One transcription bug was found by the lockstep before the first commit: the raw-pixel DISP range
panicked when the display width lay all in the pad (the reference's empty `range`); fixed.

The PC Engine boards run the crate again: pcengine-rust's ladder (277 cases against
pcengine-python) with the crate pinned, and the add-ons' (their docs/status.md).
