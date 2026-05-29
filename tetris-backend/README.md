# Tetris Backend

<!--toc:start-->
- [Tetris Backend](#tetris-backend)
  - [Overview](#overview)
    - [Trait Implementations](#trait-implementations)
    - [Mocks](#mocks)
    - [Matrix UI](#matrix-ui)
  - [Prerequisites](#prerequisites)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris Backend** provides concrete implementations of the game components from
the [tetris-core](../tetris-core) crate.

### Trait Implementations

Crate contains following implementations:

- [`App`](src/app/mod.rs)
- [`Block Bag`](src/block_bag/mod.rs)
- [`Block Queue`](src/block_queue/mod.rs)
- [`Board`](src/board/mod.rs)
- [`Game`](src/game/mod.rs)
  - [`Components`](src/game/components/mod.rs)
  - [`Config`](src/game/config/mod.rs)
  - [`State`](src/game/state/mod.rs)
  - [`Status`](src/game/status/mod.rs)
- [`Level Computer`](src/level_computer/mod.rs)
- [`Tick Duration Computer`](src/tick_duration_computer/mod.rs)
- [`Score Computer`](src/score_computer/mod.rs)
  - [`Back To Back`](src/score_computer/back_to_back/mod.rs)
  - [`Config`](src/score_computer/config/mod.rs)
  - [`Level Multiplier`](src/score_computer/level_multiplier/mod.rs)
  - [`Scored Action`](src/score_computer/scored_action/mod.rs)

### Mocks

This crate also provides Mocks for various components for testing:

- [`Block Bag`](src/mocks/block_bag/mod.rs)
- [`Event Emitter`](src/mocks/event_emitter/mod.rs)
- [`Game`](src/mocks/game/mod.rs)
- [`Level Computer`](src/mocks/level_computer/mod.rs)
- [`Rng`](src/mocks/rng/mod.rs)
- [`Score Computer`](src/mocks/score_computer/mod.rs)
- [`Tick Duration Computer`](src/mocks/tick_duration_computer/mod.rs)
- [`Time`](src/mocks/time/mod.rs)
- [`UI`](src/mocks/ui/mod.rs)

### Matrix UI

You can access Matrix UI implementation by enabling the `matrix-ui` feature.
It's designed for LED screens (e.g., 64×64) and uses a widget system. This
isolates display logic, lets you enable/disable certain UI parts.

Each widget have two functions:

**should_render(`events`) -> `bool`** - Returns if the widget should re-render on
this frame based on `events`.

**render(`state`, `display`)** - Renders the relevant part of `state` part on `display`.

- [`Display`](src/matrix_ui/display/mod.rs)
- [`Ui`](src/matrix_ui/ui/mod.rs)
- [`Widgets`](src/matrix_ui/widgets/mod.rs)
  - [`Stateful`](src/matrix_ui/widgets/stateful/mod.rs)
    - [`Block`](src/matrix_ui/widgets/stateful/block/mod.rs)
  - [`Stateless`](src/matrix_ui/widgets/stateless/mod.rs)
    - [`Background`](src/matrix_ui/widgets/stateless/background/mod.rs)
    - [`Block Queue`](src/matrix_ui/widgets/stateless/block_queue/mod.rs)
    - [`Board`](src/matrix_ui/widgets/stateless/board/mod.rs)
    - [`Hold Block`](src/matrix_ui/widgets/stateless/hold_block/mod.rs)
    - [`Status`](src/matrix_ui/widgets/stateless/status/mod.rs)

## Prerequisites

- [cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

## License

This project is licensed under the `MIT` License. See the [LICENSE](../LICENSE)
file for details.
