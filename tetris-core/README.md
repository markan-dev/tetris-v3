# Tetris Core

<!--toc:start-->
- [Tetris Core](#tetris-core)
  - [Overview](#overview)
    - [Components](#components)
  - [Prerequisites](#prerequisites)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris Core** provides traits, base structs, and helper macros for building
Tetris game.

### Components

- [`Block`](src/block/mod.rs)
  - [`Block Points`](src/block/block_points/mod.rs)
    - [`Id`](src/block/block_points/block_id/mod.rs)
    - [`Shape`](src/block/block_points/block_shape/mod.rs)
  - [`Bag`](src/block/block_bag/mod.rs)
  - [`Queue`](src/block/block_queue/mod.rs)
- [`Board`](src/board/mod.rs)
- Computers
  - [`Level Computer`](src/computers/level_computer/mod.rs)
  - [`Score Computer`](src/computers/score_computer/mod.rs)
    - [`Points`](src/computers/score_computer/points/mod.rs)
    - [`Scored Action`](src/computers/score_computer/scored_action/mod.rs)
  - [`Tick Duration Computer`](src/computers/tick_duration_computer/mod.rs)
- [`Cow (no_std)`](src/cow/mod.rs)
- [`Event Emitter`](src/event_emitter/mod.rs)
  - [`Input Event`](src/event_emitter/input_event/mod.rs)
- [`Game`](src/game/mod.rs)
  - [`State Event`](src/game/state_event/mod.rs)
- Macros
  - [`array_vec!`](src/macros/array_vec/mod.rs)
  - [`board!`](src/macros/board/mod.rs)
  - [`const_for!`](src/macros/const_for/mod.rs)
  - [`glyph!`](src/macros/glyph/mod.rs)
  - [`points!`](src/macros/points/mod.rs)
- Math
  - [`Point`](src/math/point/mod.rs)
  - [`Rect`](src/math/rect/mod.rs)
  - [`Size`](src/math/size/mod.rs)
  - [`Translate`](src/math/translate/mod.rs)
- [`Time`](src/time/mod.rs)
  - [`Tick Timer`](src/time/tick_timer/mod.rs)
- [`UI`](src/ui/mod.rs)
  - [`Rgba`](src/ui/rgba/mod.rs)
  - [`Transparent`](src/ui/transparent/mod.rs)
  - [`Bitmap (with const evaluation)`](src/ui/bitmap/mod.rs)
    - [`Alignment`](src/ui/bitmap/alignment/mod.rs)
    - [`Border`](src/ui/bitmap/border/mod.rs)
    - [`Fill Type`](src/ui/bitmap/fill_type/mod.rs)
    - [`Glyph`](src/ui/bitmap/glyph/mod.rs)
    - [`Location`](src/ui/bitmap/location/mod.rs)
  - Pre-rendered Block Bitmaps (with const evaluation)
    - [`Colors`](src/ui/block_bitmaps/block_colors/mod.rs)
    - [`Outline`](src/ui/block_bitmaps/block_outline_bitmaps/mod.rs)
    - [`Filled`](src/ui/block_bitmaps/filled_block_bitmaps/mod.rs)
    - [`Centered`](src/ui/block_bitmaps/centered_block_bitmaps/mod.rs)
  - [`Fonts`](src/ui/font/mod.rs)
    - [`3 x 5`](src/ui/font/font_3_5)
    - [`3 x 5`](src/ui/font/font_5_7)

Because of current const-evaluation limitations, this crate requires the
following nightly features:

- `const_cmp`
- `const_clone`
- `const_convert`
- `const_destruct`
- `const_index`
- `const_ops`
- `const_trait_impl`
- `derive_const`

## Prerequisites

- [cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

## License

This project is licensed under the `MIT` License. See the [LICENSE](../LICENSE)
file for details.
