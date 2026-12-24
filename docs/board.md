<!-- SPDX-License-Identifier: MIT -->
# What a board supplies

> Moved whole from the README on 2026-12-22 (its opening paragraph, its example and the
> paragraph after it, as they stood at `c9370fc`). A **board** is a whole machine built around
> the chip (pcengine-rust). The **reference** is huc6270-python, the Python core this crate
> transcribes; "tier `x-rust`" is the family's name for such a transcription.

Hudson's **HuC6270** video display controller in Rust (crate `huc6270`): a line-by-line
transcription of huc6270-python, tier `x-rust`. It was pcengine-rust's `src/vdc/` until
2026-12-07, when the reference chip became its own core because a second board (the PC-FX) needs
it; it moved here with its history, behaviour unchanged.

```rust
use huc6270::{Vdc, VdcOptions};

let mut vdc = Vdc::new(None, 24, true); // the PC Engine's defaults (vblank_lead 24)
let mut fx = Vdc::with_options(
    None,
    24,
    true,
    VdcOptions { port_width: 16, raw_pixels: true, ..VdcOptions::default() },
);
fx.write16(0, 0x05, 0); // select CR through the word port
vdc.hsync(0, 4); // the board's sync generator drives the line machine
assert_eq!(vdc.pixel_row(1365 / 4).len(), 341);
```

`Vdc::new(power_on, vblank_lead, dma_resumes)` takes the reference's arguments (`power_on` is any
`RandomBits`, the board's generator); `VdcOptions` holds what a board supplies besides (the line
geometry `line_clocks`/`hsync_clocks`, the 8/16 pin as `port_width`, `raw_pixels`), defaulting to
the PC Engine's. The options are configuration, not state: they are kept out of serde, so the PC
Engine's save states keep their bytes, and a board puts its own back after a load.

The example above was compiled and run by `cargo test` while it stood in the README; the
README's present example is, and this copy is not. What each of the reference's arguments means
(`vblank_lead`, `dma_resumes`, the line geometry, the PC-FX options and how far each is a
guess) is in huc6270-python's `docs/board.md`.
