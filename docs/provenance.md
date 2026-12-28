<!-- SPDX-License-Identifier: MIT -->
# Provenance

`src/` was pcengine-rust's `src/vdc/` (a line-by-line transcription of pcengine-python's
`vdc/`, made in pcengine-rust's clean re-transcription of 2026-11-19 and audited clean there)
until 2026-12-07, moved here with its history by `git filter-repo` (`mod.rs` became `lib.rs`).
Changes in the move follow the reference's (huc6270-python `bd8ac38`): the line geometry as
`line_clocks`/`hsync_clocks` (`BoardOptions`), the SAT transfer's three lines of `line_clocks`, the
PC-FX's 16-bit port (`read16`, `write16`) and raw pixels (DISP in bit 9); `py_floordiv` came along
from pcengine-rust's `machine.rs`, and the board's Mersenne Twister became a trait (`RandomBits`)
the board implements. `src/bin/huc6270-trace.rs`, `scripts/` and the tests are new. No emulator
source was open while writing them. Comments that name `docs/restart.md` mean pcengine-rust's (or
pcengine-python's) document of that name.

## Author respect

Nothing here comes through a set-aside lineage (huc6270-python docs/provenance.md).

## Note of 2026-12-22 (documentation pass)

The struct the first paragraph calls `BoardOptions` is `VdcOptions` in the code (`src/chip.rs`);
no `BoardOptions` exists in `src/`. The reference has moved on to `a7170c4` (a 65,536-word video
memory option), which this crate has not carried.

## Note of 2026-12-23 (the raster compare and the scroll's place)

`src/sequencer.rs` and `src/chip.rs` carry huc6270-python `ee7c482` (pcengine-python
`docs/raster-line.md`): the raster compare 15 dots before the display width's end, scheduled at
the display start from HDW and the dot clock; the scroll taken once a line 34 dots before the
display start with BXR, CR's layer bits and the vertical counter (`byr_written`); a compare still
owed made at the line step. `src/raster_tests.rs` transcribes the tests `ee7c482` added or
changed, with the reference's `tests/raster.py` sync generator inlined. `scripts/fetch_reference.sh`
pins `ee7c482`; `a7170c4`'s `vram_words` option, which lies between it and `bd8ac38`, is still
not carried (the crate fits 32,768 words, the reference's default).

## Note of 2026-12-24 (the blanking flag's place)

`src/sequencer.rs` and `src/chip.rs` carry huc6270-python `adadbe0`: the vertical blanking flag
hangs from the display start, `vblank_lead` = 24 dots before it (`VBLANK_LEAD`; 0 is the display
start), moving with HDS; the first display line's scroll is an early latch when its place falls
before the line step. `src/raster_tests.rs` transcribes the four tests `adadbe0` added.
`scripts/fetch_reference.sh` pins `adadbe0`; `vram_words` is still not carried.

## Note of 2026-12-28 (the VRAM access time)

`src/chip.rs` carries huc6270-python `bbcfbb1`'s `Vdc.access_done` and `schedule_commit` change,
transcribed line for line (`ACCESS_LATENCY_DOTS` 6, `SYNC_WINDOW_DOTS` 8,
`SYNC_REACHES_VDC_CLOCKS` 141). `src/access_time_tests.rs` transcribes
`tests/test_access_time.py` (7 test functions); `src/sprite_fetch_tests.rs` follows the Python
tests' updated expectations. `scripts/fetch_reference.sh` pins `bbcfbb1`;
`scripts/seeded_faults.py` appends the 16 access-time faults. Evidence tags: TEST ROM (Covell's
X-cycle: the 6-dot latency and the existence of the stop), FITTED (6 dots; the stop 6-10 dots,
8 taken), OBSERVED on Mesen2 (the stop's place at the VDC's horizontal sync, 141 clocks); no
console has judged the rule. `vram_words` is still not carried.

## Note of 2026-12-25 (the CPU waits while sprites are fetched)

`src/chip.rs` and `src/sequencer.rs` carry huc6270-python `49ea495` (pcengine-python
`docs/sprite-fetch.md`): `SPRITE_FETCH_DOTS`, `HELD_REGISTERS`, `scan_sprites`,
`sprite_fetch_end`, `slot_time` into the blanking, `seq_line_to_come` asked of the events;
`write`/`write16` stop before changing anything for a held register or low byte. What the rule
rests on is in the comments: DOC for the slots (Hudson's manual, MWR table (b), 2.4.1 (6));
OBSERVED on Mesen2 for the wait and its start; Beetle PCE has no such wait; HYPOTHESIS for SB
read at the access; no console has judged it. `src/sprite_fetch_tests.rs` transcribes
`tests/test_sprite_fetch.py` (23 test functions, 55 with their parameters) with
`tests/raster.py`'s sync generator. `scripts/fetch_reference.sh` pins `49ea495`;
`scripts/lockstep.py` generates changed cases (SM 3, a blanking write burst) and
`scripts/fetch_holds.py` counts the accesses held at each SM and port. `vram_words` is still
not carried.
