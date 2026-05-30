# Tetris Backend

<!--toc:start-->
- [Tetris Backend](#tetris-backend)
  - [Overview](#overview)
    - [Matrix UI](#matrix-ui)
  - [Prerequisites](#prerequisites)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris Backend** provides concrete implementations of the game components from
the [tetris-core](../tetris-core) crate. This crate also provides Mocks for
various components for testing.

### Matrix UI

It's designed for LED screens (e.g., 64×64) and uses a widget system. This
isolates display logic, lets you enable/disable certain UI parts. You can access
Matrix UI implementation by enabling the `matrix-ui` feature.

Each widget have two functions:

**should_render(`events`) -> `bool`** - Returns if the widget should re-render on
this frame based on `events`.

**render(`state`, `display`)** - Renders the relevant part of `state` part on `display`.

## Prerequisites

- [cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

## License

This project is licensed under the `MIT` License. See the [LICENSE](../LICENSE)
file for details.
