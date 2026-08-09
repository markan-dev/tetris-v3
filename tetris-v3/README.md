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

Core game logic and UI components for building Tetris on embedded devices.
Written in bare-metal `no_std` Rust.

There are many Tetris variants
([list](https://en.wikipedia.org/wiki/List_of_Tetris_variants)), so the game
logic is split into traits for easy component replacement. You can swap the
score computer, block generator, or display implementation without touching the
rest of the codebase.

### Traits

| Trait | Purpose |
|-------|---------|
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

| Macro | Purpose |
|-------|---------|
| `avec!` | Creates an `ArrayVec` from comma-separated expressions |
| `board!` | Creates a 2D `Option<BlockId>` array (. = `None`, numbers = `Some(BlockId(id))`) |
| `points!` | Creates an array of `Point` from `(x, y)` tuples |
| `const_for!` | Const-compatible loop over a range for `const fn` contexts |

### Features

This crate provides two features:

| Feature | Purpose | Default |
|---------|---------|---------|
| `backend` | Game component implementations | Yes |
| `matrix_ui` | Matrix display with widget system | No |

#### Backend

Enables concrete trait implementations:

- `GameImpl`
- `BoardImpl`
- `ScoreComputerImpl`
- `LevelComputerImpl`
- `TickDurationComputerImpl`
- `BlockBagImpl`
- `BlockQueueImpl`

`App` - main application loop coordinating `Time`, `EventEmitter`, `Game`, and
`Ui` traits. Handles input, advances game state and renders UI with UI lock
support.

#### Matrix UI

Enables `MatrixUiImpl` with a widget system and compile-time bitmap rendering:

| Trait / Type | Purpose |
|--------------|---------|
| `StatelessWidget` | Renders directly from game state, no frame memory |
| `StatefulWidget` | Maintains internal state; returns `bool` to trigger UI lock (pauses gravity/input) |
| `Bitmap` | Const-evaluated pixel buffers supporting compile-time drawing of text, glyphs, borders, rectangles, and bitmaps |

Widgets assemble into an array — render order determines layering (last entry
on top).

### Compiler Features

Requires these unstable features due to const-evaluation limitations:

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
