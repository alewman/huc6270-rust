// SPDX-License-Identifier: MIT
//! How long a CPU access to the VRAM takes: a latency, and a stop in the horizontal sync.
//! Transcribed from huc6270-python `tests/test_access_time.py` at `bbcfbb1` (7 test functions,
//! 21 with their parameters), with `tests/raster.py`'s sync generator.
//!
//! What the expected values rest on: the 6 dots and the stop's 8 are fitted to photographs of
//! Covell's CPU test on a PC Engine at the 5 MHz dot clock (TEST ROM: pcengine-python
//! docs/vram-access.md). The stop's place, and dots as the unit at 7 and 10 MHz, are Mesen2's
//! (OBSERVED). A console that disagrees makes these tests wrong, not the console.
//!
//! Times are master clocks from the fall of a line's sync; the line lasts 1365, its display
//! starts at 237 + (HDS + 1) * 8 * divider. No sprites here: the fetch has its own tests
//! (sprite_fetch_tests.rs).

use crate::chip::Vdc;
use crate::regs as r;
use crate::sequencer::VBLANK_LEAD;

const FIRST_LINE: i64 = 25; // the frame line of display line 0 (VSW $02, VDS $17)
const END: i64 = 1357; // the display's end in the standard mode (HDS 2, HDW $1F, HDE 4, 5 MHz)
const STOP: i64 = 1365 + 141; // the VCE's sync reaches the VDC

/// The reference's `tests/raster.py`: the board's order of record (row end, line start, chip).
struct Raster {
    vdc: Vdc,
    divider: i64,
    frame_lines: i64,
    mclk: i64,
    line: i64,
    frame: i64,
    row_end: Option<i64>,
    row_of: Option<(i64, i64)>,
    next_line: i64,
}

impl Raster {
    fn new(vdc: Vdc, divider: i64, frame_lines: i64) -> Raster {
        let next_line = vdc.line_clocks;
        let mut raster = Raster {
            vdc,
            divider,
            frame_lines,
            mclk: 0,
            line: 0,
            frame: 0,
            row_end: None,
            row_of: None,
            next_line,
        };
        let divider = raster.divider;
        raster.vdc.hsync(0, divider);
        raster
    }

    fn new_line(&mut self, at: i64) {
        self.vdc.catch_up(at);
        self.row_of = Some((self.frame, self.line));
        self.row_end = Some(at + self.vdc.hsync_clocks);
        self.line += 1;
        if self.line == self.frame_lines {
            self.line = 0;
            self.frame += 1;
        }
        self.next_line = at + self.vdc.line_clocks;
        let divider = self.divider;
        self.vdc.hsync(at, divider);
        if self.line == self.frame_lines - 3 {
            self.vdc.vsync();
        }
    }

    fn end_row(&mut self, at: i64) {
        self.vdc.catch_up(at - 1);
        let of = self.row_of.expect("a row ends after a line began");
        let dots = (self.vdc.line_clocks / self.divider) as usize;
        let _ = self.vdc.pixel_row(dots);
        self.row_end = None;
        self.row_of = Some(of);
    }

    fn run_to(&mut self, target: i64) {
        loop {
            let line_at = self.next_line;
            let row_at = self.row_end;
            let vdc_at = self.vdc.next_event();
            if let Some(row_at) =
                row_at.filter(|&r| r <= target && r <= line_at && vdc_at.is_none_or(|v| r <= v))
            {
                self.end_row(row_at);
            } else if line_at <= target && vdc_at.is_none_or(|v| line_at <= v) {
                self.new_line(line_at);
            } else if let Some(vdc_at) = vdc_at.filter(|&v| v <= target) {
                self.vdc.catch_up(vdc_at);
                if self.vdc.next_event() == Some(vdc_at) {
                    panic!("the VDC's next event did not move past {vdc_at}");
                }
            } else {
                break;
            }
        }
        self.vdc.catch_up(target);
        self.mclk = self.mclk.max(target);
    }

    fn run_frames(&mut self, frames: i64) {
        let target = self.mclk + frames * self.frame_lines * self.vdc.line_clocks;
        self.run_to(target);
    }

    /// `serve(vdc)` of the reference's test: while a word is pending, run the board to the
    /// pending word's commit (or the next line if that comes first), and return the clock then.
    fn serve(&mut self) -> i64 {
        let start = self.mclk;
        let limit = start + 8 * self.frame_lines * self.vdc.line_clocks;
        while self.vdc.bsy() {
            let next_event = self
                .vdc
                .next_event()
                .expect("a pending word has a commit time");
            let target = self.next_line.min(next_event);
            if target <= self.mclk {
                panic!("the board's serve makes no progress at {}", self.mclk);
            }
            self.run_to(target);
            if self.mclk > limit {
                panic!("the board's serve did not end a pending word");
            }
        }
        self.mclk
    }

    fn write(&mut self, held: &mut Vec<i64>, offset: u32, value: u8, at: i64) {
        let mut mclk = at;
        loop {
            self.vdc.serve_wanted = false;
            self.vdc.write(offset, value, mclk);
            if !self.vdc.serve_wanted {
                return;
            }
            self.vdc.serve_wanted = false;
            let served = self.serve();
            if served > mclk {
                held.push(served - mclk);
            }
            mclk = served.max(mclk);
        }
    }

    fn read(&mut self, held: &mut Vec<i64>, offset: u32, at: i64) -> u8 {
        let mut mclk = at;
        loop {
            self.vdc.serve_wanted = false;
            let value = self.vdc.read(offset, mclk);
            if !self.vdc.serve_wanted {
                return value;
            }
            self.vdc.serve_wanted = false;
            let served = self.serve();
            if served > mclk {
                held.push(served - mclk);
            }
            mclk = served.max(mclk);
        }
    }
}

fn setup_reg(vdc: &mut Vdc, register: usize, value: i64, mclk: i64) {
    vdc.write(0, register as u8, mclk);
    vdc.write(2, (value & 0xFF) as u8, mclk);
    vdc.write(3, ((value >> 8) & 0xFF) as u8, mclk);
}

fn standard_display(vdc: &mut Vdc, cr: i64, mclk: i64) {
    setup_reg(vdc, r::HSR, 0x0202, mclk);
    setup_reg(vdc, r::HDR, 0x041F, mclk);
    setup_reg(vdc, r::VPR, 0x1702, mclk);
    setup_reg(vdc, r::VDW, 0x00DF, mclk);
    setup_reg(vdc, r::VCR, 0x000C, mclk);
    setup_reg(vdc, r::CR, cr, mclk);
}

fn make(hsr: i64, hdr: i64, divider: i64, serve: bool) -> Raster {
    let mut vdc = Vdc::new(None, VBLANK_LEAD, true);
    vdc.serve = serve;
    standard_display(&mut vdc, 0x0080, 0);
    setup_reg(&mut vdc, r::HSR, hsr, 0);
    setup_reg(&mut vdc, r::HDR, hdr, 0);
    let mut raster = Raster::new(vdc, divider, 263);
    raster.run_frames(1);
    raster
}

/// A word written `at` clocks into display line `line`: when it is in the VRAM.
fn stored(raster: &mut Raster, line: i64, at: i64) -> i64 {
    let zero = (263 + FIRST_LINE + line) * 1365;
    raster.run_to(zero + at);
    setup_reg(&mut raster.vdc, r::MAWR, 0x0700 + line, zero + at);
    setup_reg(&mut raster.vdc, r::VRW, 0x1234, zero + at);
    assert!(raster.vdc.bsy() && raster.vdc.vram[(0x0700 + line) as usize] == 0);
    let mut steps = 0;
    while raster.vdc.bsy() {
        steps += 1;
        if steps > 100_000 {
            panic!("the word never reached the VRAM");
        }
        let next = raster.mclk + 1;
        raster.run_to(next);
    }
    assert_eq!(raster.vdc.vram[(0x0700 + line) as usize], 0x1234);
    raster.mclk - zero
}

#[test]
fn a_word_is_stored_six_dots_later_at_the_next_slot() {
    // the display starts at 333; the CPU's slots are its even dots, 333 + 8 n
    let cases = [
        (333, 357), // dot 0: ready at dot 6, a slot
        (334, 365), // ready within dot 7: dot 8
        (337, 365), // ready at dot 7
        (341, 365), // ready at dot 8
        (342, 373),
        // the blanking: the next dot, 333 + 4 n
        (END, END + 24),
        (END + 1, END + 28),
        (END + 4, END + 28),
    ];
    for (at, done) in cases {
        let mut raster = make(0x0202, 0x041F, 4, false);
        assert_eq!(stored(&mut raster, 40, at), done, "at {at}");
    }
}

#[test]
fn the_latency_is_counted_in_dots() {
    for (hsr, hdr, divider, at, done) in [
        (0x0503, 0x0627, 3, 1341, 1341 + 18), // the display ends at 237 + (6 + 40) * 24
        (0x0B02, 0x043F, 2, 1453, 1453 + 12), // 237 + (12 + 64) * 16
    ] {
        let mut raster = make(hsr, hdr, divider, false);
        assert_eq!(
            stored(&mut raster, 40, at),
            done,
            "hsr {hsr:#06x} hdr {hdr:#06x} divider {divider}"
        );
    }
}

#[test]
fn no_word_is_stored_in_the_first_dots_of_the_sync() {
    for line in [40, 230] {
        // ready at 1477 + 24 = 1501 (dot 292 from 333), 1505, 1509, ... 1537, 1541
        let mut raster = make(0x0202, 0x041F, 4, false);
        assert_eq!(stored(&mut raster, line, 1477), 1501);
        assert_eq!(stored(&mut raster, line + 1, 1481), 1505);
        assert_eq!(stored(&mut raster, line + 2, 1482), STOP + 32);
        assert_eq!(stored(&mut raster, line + 3, 1510), STOP + 32);
        assert_eq!(stored(&mut raster, line + 4, 1514), 1541);
    }
}

#[test]
fn the_stop_is_as_many_dots_at_another_dot_clock() {
    let mut raster = make(0x0503, 0x0627, 3, false);
    assert_eq!(stored(&mut raster, 40, 1500), STOP + 24);
}

#[test]
fn the_stop_comes_with_the_vdcs_own_sync_if_that_is_first() {
    // HDE 0: one character after the display's end the VDC begins its sync by itself
    let mut raster = make(0x0202, 0x001F, 4, false);
    assert_eq!(stored(&mut raster, 40, END), END + 24);
    assert_eq!(stored(&mut raster, 41, END + 8), END + 32 + 32);
    assert_eq!(stored(&mut raster, 42, END + 36), END + 32 + 32);
    assert_eq!(stored(&mut raster, 43, END + 40), END + 64);
    assert_eq!(stored(&mut raster, 44, STOP - 9), STOP + 15); // 1521, a dot: no second stop
                                                              // asked for before the VCE's sync falls at 1365: ready at 1386, so at dot 1389, the stop's first
    assert_eq!(stored(&mut raster, 45, END + 5), END + 32 + 32);
}

#[test]
fn lines_whose_display_never_starts_have_the_stop_with_the_vces_sync() {
    // HDS $7F: the display would start past the next line's step
    let mut raster = make(0x0202, 0x001F, 4, false);
    raster.run_to((263 + FIRST_LINE + 36) * 1365);
    let now = raster.mclk;
    setup_reg(&mut raster.vdc, r::HSR, 0x7F02, now);
    assert_eq!(stored(&mut raster, 40, 141 - 8), 141 + 32);
    assert_eq!(stored(&mut raster, 42, 600), 600 + 24 + 2); // its dots: 333 + 4 n, 7 lines ago
    raster.vdc.regs.value[r::HDR] = 0x041F;
    assert_eq!(stored(&mut raster, 44, 141 + 4), 141 + 32);
}

#[test]
fn a_read_and_a_write_take_the_same_time() {
    let mut held: Vec<i64> = Vec::new();
    let mut raster = make(0x0202, 0x041F, 4, true);
    let zero = (263 + FIRST_LINE + 40) * 1365 + END;
    raster.vdc.vram[0x0700] = 0xBEEF;
    raster.run_to(zero);
    raster.write(&mut held, 0, r::MARR as u8, zero);
    raster.write(&mut held, 2, 0x00, zero);
    raster.write(&mut held, 3, 0x07, zero);
    raster.write(&mut held, 0, r::VRW as u8, zero);
    assert_eq!(raster.read(&mut held, 2, zero + 6), 0xEF);
    assert_eq!(held, vec![24 - 6]);
    held.clear();
    raster.run_to(zero + 1365);
    raster.write(&mut held, 2, 0x34, zero + 1365);
    raster.write(&mut held, 3, 0x12, zero + 1365);
    raster.write(&mut held, 2, 0x56, zero + 1365 + 6);
    assert_eq!(held, vec![24 - 6]);
}
