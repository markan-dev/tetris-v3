# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
    - [Features](#features)
    - [Compiler Features](#compiler-features)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris V3** is a Rust crate providing core game logic and UI components to
build Tetris for embedded devices. It's written in bare-metal `no_std` Rust.

There are many Tetris variants
([list](https://en.wikipedia.org/wiki/List_of_Tetris_variants)), so the game
logic is split into several traits. This makes it easy to replace individual
components - for example, you can replace the score computer, block generator,
or display implementation with alternative versions without touching the rest of
the codebase.

| Component | Description |
|-----------|-------------|
| `Game` | Manages game state |
| `Board` | Validates block positions, inserts pieces, detects line clears |
| `ScoreComputer` | Calculates points for scored actions |
| `LevelComputer` | Calculates game level from lines cleared |
| `TickDurationComputer` | Calculates gravity tick duration for a given level |
| `BlockBag` | Generates next piece ID (bag randomizer) |
| `BlockQueue` | Manages upcoming piece buffer via shift operations |
| `Time` | Provides elapsed time between frames |
| `EventEmitter` | Reads input events from keyboard/buttons |
| `Ui` | Renders game state to display |

### Features

This crate provides two features:

| Feature | Description | Default |
|---------|-------------|---------|
| `backend` | Game component implementations | Yes |
| `matrix_ui` | Matrix display with widget system | No |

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
