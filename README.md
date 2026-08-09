# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
    - [Architecture](#architecture)
    - [Frontends](#frontends)
  - [Quick Start](#quick-start)
    - [Prerequisites](#prerequisites)
    - [Setup](#setup)
    - [Flashing to ESP32-S3](#flashing-to-esp32-s3)
    - [Running on terminal](#running-on-terminal)
      - [Controls](#controls)
  - [Configuration](#configuration)
    - [Game Settings](#game-settings)
    - [UI Settings](#ui-settings)
    - [UI Widgets](#ui-widgets)
      - [Disabling UI Widgets](#disabling-ui-widgets)
      - [Creating UI Widgets](#creating-ui-widgets)
  - [Development](#development)
    - [Nix Shells](#nix-shells)
    - [Adding New Frontends](#adding-new-frontends)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

**Tetris V3** bare-metal Tetris game playable on both terminal
and embedded hardware (**ESP32-S3** with 64x64 **HUB75** RGB LED matrix).

This repository contains a Rust workspace with four crates:

| Crate | Type | Description |
|-------|------|-------------|
| [tetris-v3](tetris-v3/README.md) | Library | Core game logic and rendering (`no_std`) |
| [terminal](terminal) | Binary | Terminal frontend using `crossterm` |
| [esp32s3](esp32s3) | Binary | **ESP32-S3** embedded frontend (**HUB75** LED + buttons) |
| [config](config) | Library | Shared configuration |

### Architecture

Platform-specific frontends (`terminal` and `esp32s3`) implement four traits
(`Rng`, `Time`, `EventEmitter`, `MatrixDisplay`) to abstract hardware
differences.

The `config` crate centralizes all parameters (board dimensions, scoring,
colors, widget layouts).

The `tetris-v3` library contains pure `no_std` game mechanics (piece
definitions, collision detection, line clearing, scoring, state management).

### Frontends

- `terminal`: Runs in any terminal emulator using `crossterm` for
keyboard input and colored character output.

- `esp32s3`: Bare-metal firmware for **ESP32-S3** with:
  - **Display:** 64×64 RGB LED matrix (**HUB75** interface)
  - **Input:** 16-button matrix (**GPIO** pins)

**Wiring (HUB75 LED Matrix):**

| HUB75 | ESP32-S3 |
|-------|----------|
| R1 | GPIO 16 |
| G1 | GPIO 4 |
| B1 | GPIO 17 |
| R2 | GPIO 18 |
| G2 | GPIO 5 |
| B2 | GPIO 19 |
| A | GPIO 15 |
| B | GPIO 13 |
| C | GPIO 12 |
| D | GPIO 14 |
| E | GPIO 2 |
| CLK | GPIO 27 |
| LAT | GPIO 26 |
| OE | GPIO 25 |

> [!NOTE]
> Power the LED matrix from external 5V supply (USB power alone may not
> suffice).

## Quick Start

### Prerequisites

- [nix](https://nixos.org)

### Setup

First, enter the development shell:

```bash
nix develop
```

Now you can run commands directly.

### Flashing to ESP32-S3

1. Connect your **ESP32-S3** via USB

2. Compile and flash the firmware:

```bash
cargo run --release --bin esp32s3 --target xtensa-esp32s3-none-elf -Zbuild-std=core
```

### Running on terminal

1. Reduce your terminal font size to fit the **64×64** display grid

2. Run the game:

```bash
cargo run --release --bin terminal
```

#### Controls

| Input | Action |
|-------|--------|
| `←` / `h` | Move left |
| `→` / `l` | Move right |
| `↑` / `k` | Rotate clockwise |
| `↓` / `j` | Soft drop |
| `z` | Rotate counter-clockwise |
| `x` | Hard drop (no lock delay) |
| `Space` | Hard drop (with lock delay) |
| `c` | Hold piece |
| `p` | Pause/resume |
| `s` | Start game |
| `q` | Quit |

## Configuration

As a `no_std` embedded application, Tetris V3 uses **compile-time
configuration** via Rust constants. To customize the game, modify the relevant
constants in the [config](config) crate.

### Game Settings

In ([config/src/backend/mod.rs](config/src/backend/mod.rs)).

| Constant | Description |
|----------|-------------|
| `BOARD_X` | Playfield width |
| `BOARD_Y` | Playfield height |
| `BLOCK_QUEUE_L` | Number of queued preview pieces |
| `BLOCK_CUBE_C` | Block size |
| `BLOCK_C` | Number of tetromino types |
| `LINES_PER_LEVEL` | Lines cleared before leveling up |
| `POOL_DURATION` | Event polling interval |
| `GAME_CONFIG` | Tetrimino shapes, initial spawn position, and starting level |
| `SCORE_COMPUTER_CONFIG` | Scoring config for lines, T-spins, and bonuses |

### UI Settings

In ([config/src/frontend/mod.rs](config/src/frontend/mod.rs)).

| Constant | Description |
|----------|-------------|
| `PALETTE` | Color palette |
| `BLOCK_COLORS` | Block colors |
| `BG_BITMAP` | Borders and static text labels |
| `BOARD_CONFIG` | Main playfield at |
| `HOLD_BLOCK_FRAME` | Hold block area |
| `BLOCK_QUEUE_FRAME` | Next pieces area |
| `SCORE_VALUE_CONFIG` | Live score at |
| `LEVEL_VALUE_CONFIG` | Current level |
| `B2B_COMBO_COUNTER_CONFIG` | Back-to-back indicator |
| `LINES_COMBO_COUNTER_CONFIG` | Line combo indicator |
| `LINES_PROGRESS_BAR_CONFIG` | Lines to next level |
| `POINTS_MODAL_CONFIG` | Pop-up for scored actions |
| `STATUS_MODAL_CONFIG` | Game state overlays |
| `LINES_ANIMATION_CONFIG` | Clear animation |

### UI Widgets

In ([config/src/app/mod.rs](config/src/app/mod.rs)).

Widgets come in two flavors, both wrapped in the `Widget` enum:

- `StatelessWidget`: Pure rendering with no memory between frames. Each
`render()` call draws directly from the current game state. Use
for static elements: boards, backgrounds, blocks.

- `StatefulWidget`: Maintains internal state across frames. The `update()`
method receives game state and delta time, returns bool: true triggers global UI
lock (halting input and gravity). `render()` draws from internal state. Use for
animations: progress bars, combo counters, line-clear effects, modal pop-ups.

#### Disabling UI Widgets

To remove a UI element, simply omit its corresponding widget instance
from the `widgets` array in `run_tetris()`. For example, to disable the ghost
piece:

```rust
let widgets = [
    Widget::Stateless(&bg_widget),
    // ... other widgets ...
    Widget::Stateless(&ghost_widget), // Remove this line to disable ghost
    Widget::Stateless(&block_widget),
    // ...
];
```

> [!WARNING]
> Delete both the widget definition and array entry in `run_tetris()`. Widget
> arrays use const generics inferred from all elements. Leaving a definition
> after removing it from the array causes type inference failures.

#### Creating UI Widgets

To create a custom widget:

1. Implement `StatelessWidget` or `StatefulWidget` from the `tetris-v3` core
library

2. Add it to the `widgets` array passed to `MatrixUiImpl::new()`

> [!NOTE]
> Widgets are drawn sequentially in array order - the first entry is the bottom
> layer, and the last entry renders on top.

## Development

### Nix Shells

| Shell | Purpose | Command |
|-------|---------|---------|
| `default` | Production builds, ESP toolchain | `nix develop` |
| `nightly` | IDE support, rust-analyzer | `nix develop .#nightly` |

**Note:** The Xtensa ESP toolchain does not include LSP support or IDE
completion. Use the `nightly` shell for rust-analyzer integration during
development, and `default` for production builds and flashing.

### Adding New Frontends

To create a new platform frontend, implement these four traits:

| Trait | Responsibility |
|-------|----------------|
| `Rng` | Random number generation (piece selection) |
| `Time` | Timing interface (gravity ticks, animation) |
| `EventEmitter` | Input event handling (keyboard, buttons) |
| `MatrixDisplay` | Rendering output (characters, LEDs) |

Example skeleton (from [terminal/src/main.rs](terminal/src/main.rs)):

```rust
fn main() {
    let time = SystemTimeImpl::new();
    let emitter = TerminalEventEmitterImpl::new(key_events, POOL_DURATION);
    let rng = rand::rng();
    let display = TerminalMatrixDisplayImpl::new(DISPLAY_S);

    run_tetris(rng, time, emitter, display);
}
```

## License

This project is licensed under the `MIT` License.
See the [LICENSE](LICENSE) file for details.
