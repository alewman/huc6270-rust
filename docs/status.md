<!-- SPDX-License-Identifier: MIT -->
# Status

The gate is `scripts/ladder.sh [--faults]` (after `scripts/fetch_reference.sh`). This crate is
the Rust transcription of huc6270-python, the Python reference: every count here is agreement
with that reference (execution fidelity). Nothing here ran on a real console, and none of it is
evidence about the real chip.

## 2026-12-28: a CPU access to VRAM takes 6 dots and the sync stop (branch `access-time-2026-12-27`)

Transcribed from huc6270-python `bbcfbb1` (pcengine-python `docs/vram-access.md`): a CPU
access to VRAM takes `ACCESS_LATENCY_DOTS` = 6 at the next dot, then the CPU's next slot
(`slot_time`), and none is done in the first `SYNC_WINDOW_DOTS` = 8 dots of the VDC's
horizontal sync (`Vdc.access_done`; the sync is the VDC's own `(HDE + 1)` characters after
the display width's end when that comes first, else the VCE's `SYNC_REACHES_VDC_CLOCKS` = 141
clocks after `hsync`). The rule's evidence is the Python study's: TEST ROM for the 6-dot
latency and for there being a stop (Covell's CPU test, "X-cycle" screen, against
photographs); FITTED for 6 dots and 6-10 dots for the stop's length (8 taken); OBSERVED on
Mesen2 for the stop's place (the VDC's horizontal sync, 141 clocks after it starts). No
console has judged the rule; the library pictures neither confirm nor refute it.
`src/chip.rs` transcribes `Vdc.access_done` line for line; `schedule_commit` sets
`commit_at = self.access_done(mclk)`.

`src/access_time_tests.rs` transcribes `tests/test_access_time.py` (7 test functions, 21
with their parameters); `src/sprite_fetch_tests.rs` follows the Python tests' updated
expectations (the let-go place, a word written at the step that ends a long display, the
16-bit port waits) and adds `a_word_written_at_the_step_that_ends_a_long_display`. The
README's example calls `vdc.catch_up(100)` before its assertion because a word write is no
longer stored at once. Gate `scripts/ladder.sh --faults` on 2026-12-28 in WSL2 Ubuntu 24.04
(rustc 1.100.1, `JOBS=4`, reference `bbcfbb1`):

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings` (stable) | clean |
| `cargo test --release` | **55 pass**: 54 unit tests (the 46 before, the 7 functions `bbcfbb1` added and the new sprite-fetch test) and the README's example |
| Lockstep, `scripts/lockstep.py --cases 80` | **80 of 80 cases identical** to `bbcfbb1` (the reference's traces of `bbcfbb1` from the trial run) |
| Seeded faults, `scripts/seeded_faults.py` | **103 of 103 caught, 1 equivalent (not counted)**: the 87 caught before (and the 1 equivalent of `49ea495`'s set) and the 16 access-time faults `bbcfbb1` added (each caught by `cargo test`) |

**Saved state.** No state field is new; the state shape is unchanged. `scripts/fetch_reference.sh`
pins `bbcfbb1` and `scripts/seeded_faults.py` appends the 16 faults. No speed claim: no change
was aimed at speed, no profile was taken and no A/B was run here; the board's bench with this
core is in pcengine-rust-fast's docs/status.md.

**Branches.** `main` is `c705218`; `access-time-2026-12-27` is this carry. Nothing pushed.

## 2026-12-25: the CPU waits while the next line's sprites are fetched (branch `carry-pce-sprite`, gate at `a420711`)

Transcribed from huc6270-python `49ea495` (pcengine-python `docs/sprite-fetch.md`): in the
blanking before a display line the sprite pattern fetch takes the VRAM from the display's end
for `SPRITE_FETCH_DOTS` a pattern, 16 patterns at most, cut two characters before the display;
while a word is pending, either byte of MAWR, MARR and VWR holds the CPU until it commits. What
it rests on, kept in the comments: DOC for the slots taken (Hudson's manual, MWR table (b) and
2.4.1 (6)), OBSERVED on Mesen2 for the wait and its start, Beetle PCE against (no such wait),
HYPOTHESIS for SB read at the access; no console has judged it.

The gate is `scripts/ladder.sh --faults` with the reference at `49ea495` (`scripts/fetch_reference.sh`,
PyPy for the reference), run on 2026-12-25 with `JOBS=8`:

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings` (stable) | clean |
| `cargo test --release` | **47 pass**: 46 unit tests (the 23 before and the 23 tests `49ea495` added, `src/sprite_fetch_tests.rs`, 55 with their parameters) and the README's example |
| Lockstep, `scripts/lockstep.py --cases 80` | **80 of 80 cases identical** to `49ea495` (fresh reference traces; the cases are not the 80 of before: see below) |
| Seeded faults, `scripts/seeded_faults.py` | **87 of 87 caught and 1 equivalent (not counted)**: the 59 before and the 28 `49ea495` added (huc6270-python's nos. 73-100), plus one that huc6270-python cannot have |

**Accesses held by the fetch, over the 80 cases**
(`external/huc6270-python/.venv-pypy/bin/python -I scripts/fetch_holds.py`): an access counts
when it waited and its wait ended at `sprite_fetch_end`, strictly after the display end.

| SM | 8-bit port | 16-bit port |
| --- | ---: | ---: |
| 0 | 312 | 298 |
| 1 | 35 | 48 |
| 2 | 57 | 32 |
| 3 | 147 | 118 |

None is zero; 1,047 in all. The generator changed to reach the rule: both MWR choice lists
include `0x0C` (SM 3, which the old cases never picked), the initial CR has the sprite layer
on, and every case starts with a burst of word writes in the blanking after line 50's display
(frame 1, after the first vertical blanking has taken MWR). The cases are therefore not the 80
of before; the reference traces were made anew at `49ea495`.

**The one Rust-only fault.** *The low byte of MAWR or MARR is stored before the stop.* No test
and no lockstep case sees it: the byte is stored again when the board makes the access again
(the same value), and nothing reads MAWR or MARR while the CPU is held, so it is equivalent
and not counted (`EQUIVALENT` in `scripts/seeded_faults.py`). The other 28 new faults are
caught by `cargo test`, except "a word write is stored at the time it was asked for", caught
by the lockstep (46 of 80 cases identical).

**What changed.** `src/chip.rs`: `SPRITE_FETCH_DOTS`, `HELD_REGISTERS`, `scan_sprites` taken
out of `fetch_sprites`; `slot_time` goes on into the fetch after the display and in the
blanking; `sprite_fetch_end`; `write` stops before the register is told apart for a held
register (either byte) and `write16` catches up and waits before its low byte. `src/sequencer.rs`:
`seq_line_to_come`, asking the events whether the line's step has run. `src/sprite_fetch_tests.rs`:
the 23 tests of `tests/test_sprite_fetch.py` with `tests/raster.py`'s sync generator.
`scripts/fetch_reference.sh` pins `49ea495`; `scripts/lockstep.py` and
`scripts/seeded_faults.py` as above; `scripts/fetch_holds.py` new. The saved state's shape is
unchanged (no field is new).

**Branches.** `main` is `5585127`; `carry-pce-sprite` is this carry (code `a420711`, documents
after it). Nothing pushed.

## 2026-12-24: the blanking flag hangs from the display start (branch `carry-pce-line`, gate at `9cf60cc`)

Transcribed from huc6270-python `adadbe0` (pcengine-python `docs/raster-line.md`, "What the Rust
versions must carry": the blanking flag's place and the early latch). The gate is
`scripts/ladder.sh --faults` with the reference at `adadbe0` (`scripts/fetch_reference.sh`, PyPy
for the reference), run on 2026-12-24 on two machines, first under WSL2, then again from the
start on a Linux one, with the same counts and each fault caught by the same check:

| Step | Result |
| --- | --- |
| fmt, clippy `-D warnings` (stable) | clean |
| `cargo test --release` | **24 pass**: the two cropped-row tests, the 17 tests `ee7c482` added or changed, the 4 `adadbe0` added (`src/raster_tests.rs`), and the README's example |
| Lockstep, `scripts/lockstep.py --cases 80` | **80 of 80 cases identical** to `adadbe0` (fresh reference traces) |
| Seeded faults, `scripts/seeded_faults.py` | **59 of 59 caught** |

**What changed.** `src/sequencer.rs`: `vblank_lead` (24 dots before the display start, `VBLANK_LEAD`;
0 is the display start itself) for `vblank_dots`; the flag is scheduled at the display start
less `vblank_lead` dots on the line that begins the vertical blanking, at the step when the
display would start past the next step; the scroll's place is `max(mclk, start - 34 dots)`, an `Event::EarlyLatch` when it falls
before the line step and `Event::Latch` otherwise; `stepped` out, `seq_latch(first_line)` in
place of `seq_first_display_line`. `src/chip.rs`: `Vdc::new`/`with_options` take `vblank_lead:
i64` (`VBLANK_LEAD` 24). `src/raster_tests.rs`: the four tests `adadbe0` added; the tests'
`Some(-16)` becomes `VBLANK_LEAD`. `scripts/ref_trace.py`, `scripts/lockstep.py` and
`src/bin/huc6270-trace.rs` take `vblank_lead` (the cases cover 0, 8, 12, 24 and 26). The
reference pin moves `ee7c482` -> `adadbe0`; the saved state's shape changed (`vblank_lead` for
`vblank_dots`, `EarlyLatch`), so pcengine-rust raises its state version 4 -> 5. pcengine-rust's
carry pins this crate at `9cf60cc`. Nothing here ran on a real console: the place of the flag
is OBSERVED on two emulators and the 24 is FITTED (pcengine-python docs/raster-line.md).

**Branches.** `main` is `5991057`; `carry-pce-line` is this carry (code `9cf60cc`, documents
after it), stacked on `carry-pce-raster` (`0802877`). Nothing pushed.

## 2026-12-23: the raster compare and the scroll's place (branch `carry-pce-raster`, gate at `f8025cf`)

Transcribed from huc6270-python `ee7c482` (pcengine-python `docs/raster-line.md`, "What the Rust
versions must carry", items 1-7). The gate is `scripts/ladder.sh --faults` with the reference at
`ee7c482` (`scripts/fetch_reference.sh`, PyPy for the reference), run on 2026-12-23 on two
machines, first under WSL2, then again from the start on a Linux one, with the same counts and
each fault caught by the same check:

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

**Branches.** `main` is `5991057`; `carry-pce-raster` is this carry (code `f8025cf`, documents
after it). Nothing pushed.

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
