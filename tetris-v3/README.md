# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
    - [Traits](#traits)
    - [Macros](#macros)
    - [Features](#features)
      - [Backend](#backend)
      - [Matrix UI](#matrix-ui)
    - [Compiler Features](#compiler-features)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris V3** is a Rust crate providing core game logic and UI components to
build Tetris for embedded devices. It's written in bare-metal `no_std` Rust.

There are many Tetris
([variants](https://en.wikipedia.org/wiki/List_of_Tetris_variants)), so
the game logic is split into several traits. This makes it easy to replace
individual components - for example, you can replace the score computer, or
display implementation with alternative versions without touching the rest of
the codebase.

### Traits

| Trait | Description |
|-------|-------------|
| `Game` | Orchestrates game state and player actions |
| `Board` | Validates block positions, inserts pieces, detects line clears |
| `ScoreComputer` | Calculates points for lines, T-spins, combos, perfect clears |
| `LevelComputer` | Computes level from lines cleared |
| `TickDurationComputer` | Calculates gravity tick duration per level |
| `BlockBag` | Bag randomizer for fair piece distribution |
| `BlockQueue` | Manages upcoming piece preview buffer |
| `Time` | Provides elapsed time between frames |
| `EventEmitter` | Reads input events from keyboard/buttons |
| `Ui` | Renders game state to display |

### Macros

| Macro | Description |
|-------|-------------|
| `avec!` | Creates an `ArrayVec` from comma-separated expressions |
| `board!` | Creates a 2D `Option<BlockId>` array using `.` for `None` and numeric IDs for `Some(BlockId(id))` |
| `points!` | Creates an array of `Point` from comma-separated `(x, y)` tuples |
| `const_for!` | Const-compatible loop over a range for use in `const fn` contexts |

### Features

This crate provides two features:

| Feature | Description | Default |
|---------|-------------|---------|
| `backend` | Game component implementations | Yes |
| `matrix_ui` | Matrix display with widget system | No |

#### Backend

Enables core game logic with concrete trait implementations:

- `GameImpl`
- `BoardImpl`
- `ScoreComputerImpl`
- `LevelComputerImpl`
- `TickDurationComputerImpl`
- `BlockBagImpl`
- `BlockQueueImpl`

It also provides the `App` struct - main application loop that coordinates
`Time`, `EventEmitter`, `Game`, and `Ui` components. It Handles input, advances
game state and renders UI.

#### Matrix UI

Enables `MatrixUiImpl` with a widget system and compile-time bitmap rendering:

| Trait / Type | Description |
|--------------|-------------|
| `StatelessWidget` | Renders directly from game state, no frame memory |
| `StatefulWidget` | Maintains internal state; returns `bool` to trigger UI lock (pauses gravity/input) |
| `Bitmap` | Const-evaluated pixel buffers supporting compile-time drawing of text, glyphs, borders, rectangles, and bitmaps |

### Compiler Features

Because of current const-evaluation limitations, this crate requires the
following unstable features:

- `const_cmp`
- `const_clone`
- `const_convert`
- `const_destruct`
- `const_index`
- `const_ops`
- `const_trait_impl`
- `derive_const`

## License

This project is licensed under the `MIT` License. See the [LICENSE](../LICENSE)
file for details.
