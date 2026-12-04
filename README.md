# Tetris V3

![showcase](examples/showcase.gif)

## Overview

**Tetris V3** is a bare-metal, heapless Tetris game that runs on embedded
hardware and in the terminal. The embedded target is an **ESP32-S3** with
a 64×64 **HUB75** RGB LED matrix and a button matrix. The codebase strictly
separates hardware-agnostic application logic from target-specific embedded
firmware allowing game modules to remain reusable and testable independently of
the underlying hardware.

## Project Structure

The repository is split by target:

- **`lib/`**: platform-independent `no_std` libraries and the terminal
binary, built with the standard Rust nightly toolchain.
- **`firmware/`**: board-specific firmware and peripheral setup.
`tetris-esp32s3` requires the `esp` toolchain because the ESP32-S3 uses the
Xtensa architecture.

```text
tetris-v3/
├── lib/
│   ├── tetris/            -> no_std game mechanics with tests
│   ├── tetris-core/       -> base traits, structs and macros
│   └── tetris-terminal/   -> terminal binary for testing
└── firmware/
    └── tetris-esp32s3/    -> ESP32-S3 firmware
```

### Architecture

Both binaries build on the game library, which builds on the core library:

```mermaid
flowchart LR
  esp[tetris-esp32s3] --> tetris
  term[tetris-terminal] --> tetris
  tetris --> core[tetris-core]
```

## Hardware

- **Board:** ESP32-S3
- **Display:** 64×64 RGB LED matrix (HUB75 interface)
- **Input:** 6×5 button matrix (GPIO pins)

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
> Power the LED matrix from an external 5V supply. USB power alone may not be
sufficient at full brightness.

#### Button Matrix

| Row | ESP32-S3 |
|-----|----------|
| 1   | GPIO 19  |
| 2   | GPIO 20  |
| 3   | GPIO 4   |
| 4   | GPIO 5   |
| 5   | GPIO 6   |
| 6   | GPIO 7   |

| Column | ESP32-S3 |
|--------|----------|
| 1      | GPIO 8   |
| 2      | GPIO 15  |
| 3      | GPIO 16  |
| 4      | GPIO 17  |
| 5      | GPIO 18  |

## Toolchain Setup

### Option 1: Nix (Recommended)

On NixOS, add this line to your configuration to allow dynamically linked
toolchain binaries:

```nix
programs.nix-ld.enable = true;
```

Then enter the development shell to load all dependencies.

For firmware binary:

```bash
cd firmware/tetris-esp32s3
nix develop
```

For host library development:

```bash
cd lib
nix develop
```

### Option 2: Manual Installation

1. Install [Rust](https://rust-lang.org/tools/install/) via rustup (running
any cargo command in the repository will automatically install the toolchain
specified in rust-toolchain.toml):

2. Install [espflash](https://github.com/esp-rs/espflash) for flashing and serial monitoring:

```bash
cargo install espflash
```

3. Install the Xtensa toolchain using `espup`:

```bash
cargo install espup
espup install --targets esp32s3
source "$HOME/export-esp.sh"
```

To persist the environment variables, add this line to your shell configuration
(`~/.bashrc`, `~/.zshrc`, etc.):

```bash
source "$HOME/export-esp.sh"
```

## Flashing

1. Connect the ESP32-S3 to your machine via USB.
2. Flash the firmware:

```bash
cd firmware/tetris-esp32s3
cargo run --release
```

## Terminal Simulator

The terminal binary lets you test the game without hardware.

### Running

1. Reduce your terminal font size so the 64×64 display grid fits.
2. Run the game:

```bash
cd lib
cargo run --release
```

### Controls

| Input     | Action                   |
|-----------|--------------------------|
| `←` / `h` | Move left                |
| `→` / `l` | Move right               |
| `↑` / `k` | Rotate clockwise         |
| `↓` / `j` | Soft drop                |
| `z`       | Rotate counterclockwise  |
| `Space`   | Hard drop                |
| `c`       | Hold piece               |
| `p`       | Pause/resume             |
| `s`       | Start game               |
| `q`       | Quit                     |

## Configuration

Tetris V3 is configured at **compile time** through Rust constants in [`lib/tetris/src/config`](lib/tetris/src/config).

### Game

Defined in [`game_config.rs`](lib/tetris/src/config/game_config.rs).

| Constant                | Description                                     |
|-------------------------|-------------------------------------------------|
| `BOARD_X`               | Playfield width                                 |
| `BOARD_Y`               | Playfield height                                |
| `BLOCK_QUEUE_L`         | Number of queued preview pieces                 |
| `BLOCK_CUBE_C`          | Block size (cubes per block unit)               |
| `LINES_PER_LEVEL`       | Lines cleared before leveling up                |
| `GAME_CONFIG`           | Tetromino shapes, spawn position, initial level |
| `SCORE_COMPUTER_CONFIG` | Scoring (lines, T-spins, combo, back-to-back)   |

### UI

Defined in [`ui_config.rs`](lib/tetris/src/config/ui_config.rs).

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

Widgets are set up in [`run_tetris.rs`](lib/tetris/src/config/run_tetris.rs).
They are wrapped in the `Widget` enum and come in two kinds:

- **`StatelessWidget`**: pure rendering with no frame memory. It draws directly
from game state. Use it for boards, backgrounds and blocks.
- **`StatefulWidget`**: keeps internal state across frames and can trigger a
global UI lock, which halts input and gravity. Use it for animations such as
progress bars, combo counters, line-clear effects and modal pop-ups.

> [!NOTE]
> Widgets are drawn in array order. The first entry is the bottom layer, and the
last is on top.

#### Disabling a Widget

Omit its instance from the `widgets` array in `run_tetris()`:

```rust
let widgets = [
    Widget::Stateless(&bg_widget),
    // ... other widgets ...
    // Widget::Stateless(&ghost_widget), // Disabled
    Widget::Stateless(&block_widget),
];
```

#### Creating a Widget

1. Implement `StatelessWidget` or `StatefulWidget` from [`tetris-core`](lib/tetris-core).
2. Add the widget to the `widgets` array passed to `MatrixUiImpl::new()`.

## Porting to Other Platforms

Implement the `Rng`, `Time`, `Keyboard` and `Display` traits, then pass the
implementations to `run_tetris`.

### Example: Terminal

From [`lib/tetris-terminal/src/main.rs`](lib/tetris-terminal/src/main.rs):

```rust
// ...
fn main() {
    let poll_duration = Duration::from_millis(6);

    let rng = rand::rng();
    let timer = DeltaTimer::new(SystemTime::new());
    let input = TerminalKeyboard::new(poll_duration, keymap);
    let display = TerminalDisplay::new(DISPLAY_S);

    run_tetris(rng, timer, input, display);
}
```

## Testing

Run unit tests for the platform-independent libraries on your host machine:

```bash
cd lib
cargo test
```

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for
details.
