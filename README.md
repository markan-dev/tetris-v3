# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
  - [Prerequisites](#prerequisites)
  - [Quick Start](#quick-start)
    - [Flashing to ESP32-S3](#flashing-to-esp32-s3)
    - [Running on terminal](#running-on-terminal)
      - [Controls](#controls)
  - [Configuration](#configuration)
    - [Game Settings](#game-settings)
    - [UI Settings](#ui-settings)
  - [Development](#development)
    - [Nix Shells](#nix-shells)
    - [Architecture](#architecture)
    - [Creating UI Widgets](#creating-ui-widgets)
    - [Adding New Frontends](#adding-new-frontends)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

**Tetris V3** bare-metal Tetris game playable on both terminal
and embedded hardware (ESP32-S3 with 64x64 RGB LED matrix).

This repository contains a Rust workspace with the following crates:

| Crate | Type | Description |
|-------|------|-------------|
| [tetris-v3](tetris-v3/README.md) | Library | Core game logic, rendering (`no_std`) |
| [terminal](terminal) | Binary | Terminal frontend using `crossterm` (for testing) |
| [esp32s3](esp32s3) | Binary | Embedded frontend for ESP32-S3 with HUB75 LED matrix + button matrix |
| [config](config) | Library | Shared configuration (backend, ui, app setup) |

## Prerequisites

- [nix](https://nixos.org)

## Quick Start

> [!NOTE]
> All `nix run` commands require the default development shell. Enter it once
> before running the commands below:

```bash
nix develop
```

Once inside the dev shell, you can run the following commands directly:

### Flashing to ESP32-S3

1. Connect your ESP32-S3 via USB

2. Compile and flash the firmware:

```bash
nix run .#esp32s3
```

### Running on terminal

1. Reduce your terminal font size to fit the 64×64 display grid

2. Run the game:

```bash
nix run .#terminal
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

As a `no_std` embedded application, Tetris V3 uses
**compile-time configuration** via Rust constants. To customize the game, modify
the relevant constants in the [config](config) crate.

### Game Settings

In ([config/src/backend/mod.rs](config/src/backend/mod.rs)).

| Constant | Default | Description |
|----------|---------|-------------|
| `BOARD_X` | `10` | Playfield width (columns) |
| `BOARD_Y` | `21` | Playfield height (rows) |
| `BLOCK_QUEUE_L` | `3` | Number of queued preview pieces |
| `BLOCK_CUBE_C` | `4` | Cubes per block unit |
| `BLOCK_C` | `7` | Number of tetromino types |
| `LINES_PER_LEVEL` | `10` | Lines cleared before leveling up |
| `POOL_DURATION` | `8ms` | Event polling interval |

`GAME_CONFIG` defines block shapes (all 7 tetrominoes with their rotation
points), initial spawn position, and starting level.

`SCORE_COMPUTER_CONFIG` controls all scoring values for lines, T-spins, combos,
perfect clears, and back-to-back bonuses.

### UI Settings

In ([config/src/frontend/mod.rs](config/src/frontend/mod.rs)).

`PALETTE` Nine named colors defined as hex values: cyan, yellow, red, green,
magenta, blue, orange, gray, and white. Each tetromino type maps to one color
via `BLOCK_COLORS`.

Widgets are arranged on the 64×64 display using `Rect` and `Point` coordinates:

| Widget Type | Config Constant | Purpose |
|-------------|-----------------|---------|
| Background | `BG_BITMAP` | Full-screen bitmap with borders and static text labels |
| Board | `BOARD_CONFIG` | Main playfield at (17, 0) |
| Hold Piece | `HOLD_BLOCK_FRAME` | Preview area at (1, 1), size 15×10 |
| Block Queue | `BLOCK_QUEUE_FRAME` | Next pieces at (48, 1), size 15×10 |
| Score Display | `SCORE_VALUE_CONFIG` | Live score at (50, 44) |
| Level Display | `LEVEL_VALUE_CONFIG` | Current level at (3, 24) |
| B2B Counter | `B2B_COMBO_COUNTER_CONFIG` | Back-to-back indicator at (2, 62) |
| Combo Counter | `LINES_COMBO_COUNTER_CONFIG` | Line combo at (7, 62) |
| Progress Bar | `LINES_PROGRESS_BAR_CONFIG` | Lines to next level at (12, 62) |
| Points Modal | `POINTS_MODAL_CONFIG` | Pop-up for scored actions |
| Status Modal | `STATUS_MODAL_CONFIG` | Game state overlays (Start/Pause/Game Over) |
| Lines Animation | `LINES_ANIMATION_CONFIG` | Clear animation |

## Development

### Nix Shells

| Shell | Purpose | Command |
|-------|---------|---------|
| `default` | Production builds, ESP toolchain | `nix develop` |
| `nightly` | IDE support, rust-analyzer | `nix develop .#nightly` |

### Architecture

The project follows a **front-end/back-end separation** pattern with three
distinct layers:

**1. Frontend Layer (platform-specific)** The `terminal` and `esp32s3` crates
handle platform-specific concerns. They implement four key traits (`Rng`,
`Time`, `EventEmitter`, `MatrixDisplay`) that abstract away hardware
differences. This allows the same game logic to run on anything from a terminal
emulator to an embedded LED matrix.

**2. Configuration Layer (shared settings)** The `config` crate centralizes all
game parameters. It defines the board dimensions, scoring rules, color palettes,
widget layouts, and UI configurations. Both backend game logic and frontend
rendering depend on these constants, making it easy to tune gameplay without
touching the core library.

**3. Core Library Layer (no_std game engine)** The `tetris-v3` crate contains
the pure game mechanics: piece definitions, collision detection, line clearing,
scoring computation, and state management. As a `no_std` library, it has zero
runtime dependencies and can run on any platform with minimal hardware
requirements.

### Creating UI Widgets

Widgets come in two flavors, both wrapped in the `Widget` enum:

**Stateless widgets** - Pure rendering with no memory between frames. Each
`render()` call draws directly from the current game state via a closure or
accessor function. Use these for elements that don't need to track progress or
animate — boards, static UI, blocks, backgrounds.

**Stateful widgets** - Persist internal state across frames via a mutable
`update()` method that receives game state and elapsed time. The `render()`
method then draws from the widget's internal state rather than directly from
game state. Use these for anything that animates or transitions — progress bars,
combo counters, line-clear animations, modal pop-ups.

To create a custom widget:

**Implement the appropriate trait** (`StatelessWidget` or `StatefulWidget`) in
the `tetris-v3` core library, wiring game state access through closures

**Instantiate and register** the widget in `config/src/app/mod.rs` by adding it
to the `widgets` array passed to `MatrixUiImpl::new()`

**Disabling widgets.** To remove a UI element entirely, simply omit its
corresponding widget instance from the `widgets` array in `run_tetris()`. For
example, to disable the ghost piece:

```rust
let widgets = [
    Widget::Stateless(&bg_widget),
    // ... other widgets ...
    Widget::Stateless(&ghost_widget), // Remove this line to disable ghost
    Widget::Stateless(&block_widget),
    // ...
];
```

**Render order matters.** Widgets are drawn sequentially in array order — the
first entry is the bottom layer, and the last entry renders on top. Place
background and static elements early, dynamic content in the middle, and
overlays or pop-ups at the end so they appear above everything else.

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
