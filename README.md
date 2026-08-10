# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
  - [Architecture](#architecture)
  - [Frontends](#frontends)
    - [Terminal](#terminal)
    - [ESP32-S3](#esp32-s3)
      - [HUB75 Wiring](#hub75-wiring)
  - [Quick Start](#quick-start)
    - [ESP Toolchain Setup](#esp-toolchain-setup)
      - [Option 1: Nix Development Shell (Recommended)](#option-1-nix-development-shell-recommended)
        - [NixOS Users](#nixos-users)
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
  - [Development](#development)
    - [Nix Shells](#nix-shells)
    - [Adding New Frontends](#adding-new-frontends)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

**Tetris V3** bare-metal Tetris game playable on both terminal
and embedded hardware (**ESP32-S3** with 64x64 **HUB75** RGB LED matrix).

This is a Rust workspace with four crates:

| Crate | Type | Description |
|-------|------|-------------|
| [`tetris-v3`](tetris-v3/README.md) | Library | Core game logic and rendering (`no_std`) |
| [`terminal`](terminal) | Binary | Terminal frontend using `crossterm` |
| [`esp32s3`](esp32s3) | Binary | **ESP32-S3** embedded frontend (**HUB75** LED + buttons) |
| [`config`](config) | Library | Shared configuration |

## Architecture

- **Frontend Layer** ([`terminal`](terminal), [`esp32s3`](esp32s3)) - Implements
`Rng`, `Time`, `InputSource`, `MatrixDisplay` traits to abstract hardware
differences.

- **Configuration Layer** ([`config`](config)) - Centralizes parameters (board
dimensions, scoring, colors, widget layouts).

- **Core Library** ([`tetris-v3`](tetris-v3/README.md)) - Pure `no_std` game
mechanics (piece definitions, collision detection, line clearing, scoring, state
management).

## Frontends

### Terminal

Runs in any terminal emulator.

### ESP32-S3

Bare-metal firmware for **ESP32-S3**:

- **Display:** 64×64 RGB LED matrix (**HUB75** interface)
- **Input:** 16-button matrix (**GPIO** pins)

#### HUB75 Wiring

| HUB75 | ESP32-S3 GPIO |
|-------|---------------|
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
> Power the LED matrix from an external **5V** supply. USB power alone may not
suffice at full brightness.

## Quick Start

### ESP Toolchain Setup

The **ESP32-S3** uses the Xtensa architecture, which upstream LLVM and Rust do
not support. Espressif maintains a fork with Xtensa support. `espup` installs
this toolchain, including `rustc`, linker, and flashing utilities.

#### Option 1: Nix Development Shell (Recommended)

Enter the development shell to load all dependencies:

```bash
nix develop
```

##### NixOS Users

Enable `nix-ld` to allow dynamically-linked toolchain binaries to execute:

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

1. Connect your **ESP32-S3** via USB

2. Flash the firmware:

```bash
cargo run --release --bin esp32s3 --target xtensa-esp32s3-none-elf -Zbuild-std=core
```

### Terminal Version

1. Reduce terminal font size to fit the **64×64** display grid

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

Tetris V3 uses **compile-time configuration** via Rust constants. Modify the
relevant constants in the [`config`](config) crate.

### Game Settings

Located in [config/src/backend/mod.rs](config/src/backend/mod.rs).

| Constant | Description |
|----------|-------------|
| `BOARD_X` | Playfield width |
| `BOARD_Y` | Playfield height |
| `BLOCK_QUEUE_L` | Number of queued preview pieces |
| `BLOCK_CUBE_C` | Block size (cubes per block unit) |
| `LINES_PER_LEVEL` | Lines cleared before leveling up |
| `POOL_DURATION` | Event polling interval |
| `GAME_CONFIG` | Tetrimino shapes, spawn position, starting level |
| `SCORE_COMPUTER_CONFIG` | Scoring config (lines, T-spins, combo, b2b) |

### UI Settings

Located in [config/src/frontend/mod.rs](config/src/frontend/mod.rs).

| Constant | Description |
|----------|-------------|
| `PALETTE` | Color palette |
| `BLOCK_COLORS` | Tetromino color mapping |
| `BG_BITMAP` | Static background and labels |
| `BOARD_CONFIG` | Main playfield layout |
| `HOLD_BLOCK_FRAME` | Hold piece area |
| `BLOCK_QUEUE_FRAME` | Next pieces preview |
| `SCORE_VALUE_CONFIG` | Score display |
| `LEVEL_VALUE_CONFIG` | Level display |
| `B2B_COMBO_COUNTER_CONFIG` | Back-to-back counter |
| `LINES_COMBO_COUNTER_CONFIG` | Line combo counter |
| `LINES_PROGRESS_BAR_CONFIG` | Level progress bar |
| `POINTS_MODAL_CONFIG` | Scored action popup |
| `STATUS_MODAL_CONFIG` | Game state overlays |
| `LINES_ANIMATION_CONFIG` | Line clear animation |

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

## Development

### Nix Shells

| Shell | Purpose | Command |
|-------|---------|---------|
| `default` | Production builds, ESP toolchain | `nix develop` |
| `nightly` | IDE support, nightly toolchain | `nix develop .#nightly` |

**Note:** The Xtensa ESP toolchain lacks LSP support. Use the `nightly`
shell for rust-analyzer integration during development, and `default` for
production builds and flashing.

### Adding New Frontends

To create a new platform frontend, implement these four traits:

| Trait | Purpose |
|-------|----------------|
| `Rng` | Random number generation (piece selection) |
| `Time` | Timing interface (gravity ticks, animation) |
| `InputSource` | Input event handling (keyboard, buttons) |
| `MatrixDisplay` | Rendering output (characters, LEDs) |

Example from [terminal/src/main.rs](terminal/src/main.rs):

```rust
fn main() {
    let time = SystemTimeImpl::new();
    let input = TerminalInputSourceImpl::new(key_events, POOL_DURATION);
    let rng = rand::rng();
    let display = TerminalMatrixDisplayImpl::new(DISPLAY_S);

    run_tetris(rng, time, input, display);
}
```

## License

This project is licensed under the `MIT` License.
See the [LICENSE](LICENSE) file for details.
