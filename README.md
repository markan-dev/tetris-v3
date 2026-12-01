# Tetris V3

## Overview

![showcase](examples/showcase.gif)

**Tetris V3** is a bare-metal, heapless Tetris game playable on both terminal
and embedded hardware (**ESP32-S3** with 64x64 **HUB75** RGB LED matrix, and
button matrix).

### Project structure

Dependencies point in one direction:

`firmware/tetris-esp32` -> `crates/tetris` -> `crates/tetris-core`

| Crate | Role | Description |
|---|---|---|
| [`firmware/tetris-esp32`](firmware/tetris-esp32s3) | Firmware | ESP32-S3 binary. Implements the `Rng`, `Timer`, `Keyboard` and `MatrixDisplay` traits to abstract hardware differences. |
| [`crates/tetris`](crates/tetris) | Game library | `no_std` game mechanics: piece definitions, collision detection, line clearing, scoring and state management. |
| [`crates/tetris-core`](crates/tetris-core) | Core library | Base traits, structs and macros. |

The repository is split by toolchain:

- **`crates/:`** `no_std` platform-independent libraries, built with the
standard Rust nightly toolchain.
- **`firmware/:`** hardware-specific code. `tetris-esp32` requires the `esp`
toolchain because the ESP32-S3 uses the Xtensa architecture.

## Hardware

- **Board:** ESP32-S3
- **Display:** 64×64 RGB LED matrix (HUB75 interface)
- **Input:** 5x6 button matrix (GPIO pins)

### Wiring

#### Display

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

#### Button Matrix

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

## ESP Toolchain Setup

### Option 1: Nix (Recommended)

Add this line to your configuration to allow dynamically-linked toolchain
binaries:

```nix
programs.nix-ld.enable = true;
```

Enter the development shell to load all dependencies:

```bash
cd firmware/tetris-esp32s3
nix develop
```

### Option 2: Manual Installation

Install the Xtensa toolchain using `espup`:

```bash
cd firmware/tetris-esp32s3
cargo install espup
espup install --targets esp32s3
source "$HOME/export-esp.sh"
```

Add the following to your shell configuration (`~/.bashrc`, `~/.zshrc`, etc.) to
persist the environment variables:

```bash
source "$HOME/export-esp.sh"
```

### Flashing

1. Connect the ESP32-S3 to your machine via USB

2. Flash the firmware:

```bash
cd firmware/tetris-esp32s3
cargo run --release
```

## Testing

This project includes terminal firmware implementation for testing
purposesfirmware implementation for testing purposes.

### Running

1. Reduce terminal font size to fit the 64×64 display grid

2. Run the game:

```bash
cd crates
cargo run --release
```

### Controls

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

Tetris V3 uses **compile-time configuration** via Rust constants. Configuration
can be found here: [`crates/tetris/src/config`](crates/tetris/src/config).

### Game

Located in [crates/tetris/src/config/game_config.rs](crates/tetris/src/config/game_config.rs).

| Constant                | Description                                     |
|-------------------------|-------------------------------------------------|
| `BOARD_X`               | Playfield width                                 |
| `BOARD_Y`               | Playfield height                                |
| `BLOCK_QUEUE_L`         | Number of queued preview pieces                 |
| `BLOCK_CUBE_C`          | Block size (cubes per block unit)               |
| `LINES_PER_LEVEL`       | Lines cleared before leveling up                |
| `GAME_CONFIG`           | Tetrimino shapes, spawn position, initial level |
| `SCORE_COMPUTER_CONFIG` | Scoring config (lines, T-spins, combo, b2b)     |

### UI

Located in [crates/tetris/src/config/ui_config.rs](crates/tetris/src/config/ui_config.rs).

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

Located in [crates/tetris/src/config/run_tetris.rs](crates/tetris/src/config/run_tetris.rs).

Widgets come in two flavors, wrapped in the `Widget` enum:

- `StatelessWidget`: Pure rendering with no frame memory. Draws directly from
game state. Use for boards, backgrounds, blocks.
- `StatefulWidget`: Maintains internal state across frames. Optionally triggers
a global UI lock (halting input and gravity). Use for animations: progress bars,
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

#### Creating UI Widgets

To create a custom widget:

1. Implement `StatelessWidget` or `StatefulWidget` from the `tetris-v3` core
library

2. Add it to the `widgets` array passed to `MatrixUiImpl::new()`

> [!NOTE]
> Widgets are drawn sequentially in array order - the first entry is the bottom
> layer, and the last entry renders on top.

## Porting to Other Boards

To run the game on another platform, implement the `Rng`, `Time`, `Keyboard` and
`Display` traits and pass the implementations to `run_tetris`.

### Example: Terminal

From [`crates/tetris-terminal/src/main.rs`](crates/tetris-terminal/src/main.rs):

```rust
fn main() {
    let poll_duration = Duration::from_millis(6);

    let rng = rand::rng();
    let timer = DeltaTimer::new(SystemTime::new());
    let input = TerminalKeyboard::new(poll_duration, keymap);
    let display = TerminalDisplay::new(DISPLAY_S);

    run_tetris(rng, timer, input, display);
}
```

## License

This project is licensed under the `MIT` License.
See the [LICENSE](LICENSE) file for details.
