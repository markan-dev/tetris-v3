# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
  - [Architecture](#architecture)
  - [Frontends](#frontends)
    - [Terminal](#terminal)
    - [ESP32-S3](#esp32-s3)
      - [Wiring](#wiring)
  - [Quick Start](#quick-start)
    - [ESP Toolchain Setup](#esp-toolchain-setup)
      - [Option 1: Nix Development Shell (Recommended)](#option-1-nix-development-shell-recommended)
      - [Option 2: Manual Installation](#option-2-manual-installation)
    - [Flashing to ESP32-S3](#flashing-to-esp32-s3)
    - [Terminal Version](#terminal-version)
      - [Controls](#controls)
  - [Configuration](#configuration)
    - [Game Settings](#game-settings)
    - [UI Settings](#ui-settings)
    - [UI Widgets](#ui-widgets)
      - [Disabling UI Widgets](#disabling-ui-widgets)
      - [Creating UI Widgets](#creating-ui-widgets)
  - [Adding New Frontends](#adding-new-frontends)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

**Tetris V3** bare-metal Tetris game playable on both terminal
and embedded hardware (**ESP32-S3** with 64x64 **HUB75** RGB LED matrix).

This is a Rust workspace with four crates:

| Crate                              | Type    |
|------------------------------------|---------|
| [`tetris-v3`](tetris-v3/README.md) | Library |
| [`terminal`](terminal)             | Binary  |
| [`esp32s3`](esp32s3)               | Binary  |
| [`config`](config)                 | Library |

## Architecture

- **Frontend Layer** ([`terminal`](terminal), [`esp32s3`](esp32s3)) - Implements
`Rng`, `Time`, `InputSource`, `MatrixDisplay` traits to abstract hardware
differences.

- **Configuration Layer** ([`config`](config)) - Centralizes parameters (board
dimensions, scoring, colors, widget layouts).

- **Core Library** ([`tetris-v3`](tetris-v3/README.md)): Pure `no_std` game
mechanics including piece definitions, collision detection, line clearing,
scoring, and state management.

## Frontends

### Terminal

Runs in any terminal emulator.

### ESP32-S3

Bare-metal firmware for ESP32-S3:

- **Display:** 64×64 RGB LED matrix (HUB75 interface)
- **Input:** 5x6 button matrix (GPIO pins)

#### Wiring Display

| HUB75 | ESP32-S3 |
|-------|----------|
| R1    | GPIO 16  |
| G1    | GPIO 4   |
| B1    | GPIO 17  |
| R2    | GPIO 18  |
| G2    | GPIO 5   |
| B2    | GPIO 19  |
| A     | GPIO 15  |
| B     | GPIO 13  |
| C     | GPIO 12  |
| D     | GPIO 14  |
| E     | GPIO 2   |
| CLK   | GPIO 27  |
| LAT   | GPIO 26  |
| OE    | GPIO 25  |

> [!NOTE]
> Power the LED matrix from an external 5V supply. USB power alone may not
suffice at full brightness.

#### Wiring Button Matrix

| ROW | ESP32-S3 |
|-----|----------|
| 1   | GPIO 19  |
| 2   | GPIO 20  |
| 3   | GPIO 4   |
| 4   | GPIO 5   |
| 5   | GPIO 6   |
| 6   | GPIO 7   |

| COLUMN | ESP32-S3 |
|--------|----------|
| 1      | GPIO 8   |
| 2      | GPIO 15  |
| 3      | GPIO 16  |
| 4      | GPIO 17  |
| 5      | GPIO 18  |

## Quick Start

### ESP Toolchain Setup

The ESP32-S3 uses the Xtensa CPU architecture. Upstream LLVM and Rust don't
support Xtensa, so Espressif maintains a special fork. `espup` installs this
complete toolchain, including `rustc`, `cargo`, and the linker.

#### Option 1: Nix Development Shell (Recommended)

Enter the development shell to load all dependencies:

```bash
cd tetris-v3/esp32s3
nix develop
```

**NixOS Users**: enable `nix-ld` to allow dynamically-linked toolchain binaries
to execute:

```nix
programs.nix-ld.enable = true;
```

#### Option 2: Manual Installation

Install the Xtensa toolchain using `espup`:

```bash
cargo install espup
espup install --targets esp32s3
source "$HOME/export-esp.sh"
```

Add the following to your shell configuration (`~/.bashrc`, `~/.zshrc`, etc.) to
persist the environment variables:

```bash
source "$HOME/export-esp.sh"
```

### Flashing to ESP32-S3

1. Connect your ESP32-S3 via USB

2. Flash the firmware:

```bash
cd tetris-v3/esp32s3
cargo run --release
```

### Terminal Version

1. Reduce terminal font size to fit the 64×64 display grid

2. Run the game:

```bash
cd tetris-v3
cargo run --release
```

#### Controls

| Input     | Action                   |
|-----------|--------------------------|
| `←` / `h` | Move left                |
| `→` / `l` | Move right               |
| `↑` / `k` | Rotate clockwise         |
| `↓` / `j` | Soft drop                |
| `z`       | Rotate counter-clockwise |
| `Space`   | Hard drop                |
| `c`       | Hold piece               |
| `p`       | Pause/resume             |
| `s`       | Start game               |
| `q`       | Quit                     |

## Configuration

Tetris V3 uses **compile-time configuration** via Rust constants. Modify the
relevant constants in the [`config`](config) crate.

### Game Settings

Located in [config/src/backend/mod.rs](config/src/backend/mod.rs).

| Constant                | Description                                     |
|-------------------------|-------------------------------------------------|
| `BOARD_X`               | Playfield width                                 |
| `BOARD_Y`               | Playfield height                                |
| `BLOCK_QUEUE_L`         | Number of queued preview pieces                 |
| `BLOCK_CUBE_C`          | Block size (cubes per block unit)               |
| `LINES_PER_LEVEL`       | Lines cleared before leveling up                |
| `GAME_CONFIG`           | Tetrimino shapes, spawn position, initial level |
| `SCORE_COMPUTER_CONFIG` | Scoring config (lines, T-spins, combo, b2b)     |

### UI Settings

Located in [config/src/frontend/mod.rs](config/src/frontend/mod.rs).

| Constant                     | Description             |
|------------------------------|-------------------------|
| `PALETTE`                    | Color palette           |
| `BLOCK_COLORS`               | Tetromino color mapping |
| `BG_BITMAP`                  | Static background       |
| `BOARD_CONFIG`               | Main playfield layout   |
| `HOLD_BLOCK_FRAME`           | Hold piece area         |
| `BLOCK_QUEUE_FRAME`          | Next pieces preview     |
| `SCORE_VALUE_CONFIG`         | Score display           |
| `LEVEL_VALUE_CONFIG`         | Level display           |
| `B2B_COMBO_COUNTER_CONFIG`   | Back-to-back counter    |
| `LINES_COMBO_COUNTER_CONFIG` | Line combo counter      |
| `LINES_PROGRESS_BAR_CONFIG`  | Level progress bar      |
| `POINTS_MODAL_CONFIG`        | Scored action popup     |
| `STATUS_MODAL_CONFIG`        | Game state overlays     |
| `LINES_ANIMATION_CONFIG`     | Line clear animation    |

### UI Widgets

Located in [config/src/app/mod.rs](config/src/app/mod.rs).

Widgets come in two flavors, wrapped in the `Widget` enum:

- `StatelessWidget`: Pure rendering with no frame memory.Draws directly from
game state. Use for boards, backgrounds, blocks.
- `StatefulWidget`: Maintains internal state across frames. The `update()`
method receives game state and delta time, returning bool: `true` triggers a
global UI lock (halting input and gravity). Use for animations: progress bars,
combo counters, line-clear effects, modal pop-ups.

#### Disabling UI Widgets

Remove a UI element by omitting its widget instance from the `widgets` array
in `run_tetris()`:

```rust
let widgets = [
    Widget::Stateless(&bg_widget),
    // ... other widgets ...
    // Widget::Stateless(&ghost_widget), // Remove this line
    Widget::Stateless(&block_widget),
];
```

> [!WARNING]
> Delete **both** the widget definition and array entry. Widget arrays use const
> generics inferred from all elements. Leaving a definition after removing it
> from the array causes type inference failures.

#### Creating UI Widgets

To create a custom widget:

1. Implement `StatelessWidget` or `StatefulWidget` from the `tetris-v3` core
library

2. Add it to the `widgets` array passed to `MatrixUiImpl::new()`

> [!NOTE]
> Widgets are drawn sequentially in array order - the first entry is the bottom
> layer, and the last entry renders on top.

## Adding New Frontends

To create a new platform frontend, implement these four traits:

| Trait           | Description              |
|-----------------|--------------------------|
| `Rng`           | Random number generation |
| `Time`          | Elapsed time getter      |
| `InputSource`   | Generating input events  |
| `MatrixDisplay` | Rendering output         |

Example from [terminal/src/main.rs](terminal/src/main.rs):

```rust
fn main() {
    // ...

    let rng = rand::rng();
    let time = SystemTimeImpl::new();
    let input = TerminalInputSourceImpl::new(key_events, pool_duration);
    let display = TerminalMatrixDisplayImpl::new(DISPLAY_S);

    run_tetris(rng, time, input, display);
}
```

## License

This project is licensed under the `MIT` License.
See the [LICENSE](LICENSE) file for details.
