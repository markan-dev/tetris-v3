# Tetris Terminal

<!--toc:start-->
- [Tetris Terminal](#tetris-terminal)
  - [Overview](#overview)
  - [Prerequisites](#prerequisites)
  - [Using Nix](#using-nix)
  - [Running](#running)
    - [Controls](#controls)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

**Tetris Terminal** is a Rust crate providing a terminal-based Tetris game. It
leverages the [tetris-backend](../tetris-backend) crate for game logic and
supplies the hardware-binding implementations.

## Prerequisites

- [cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

## Using Nix

If you use Nix run:

```bash
nix develop
```

This automatically installs all dependencies.

## Running

Run the following command:

```bash
cargo run --release
```

Then press `S` to start.

> **Note** The display size is 64×64, so you may need to reduce your font size.

### Controls

| Key | Action |
|---:|:---|
| `h`, `Left Arrow` | Move left |
| `j`, `Down Arrow` | Soft drop |
| `l`, `Right Arrow` | Move right |
| `k`, `Up Arrow` | Rotate clockwise |
| `z` | Rotate counter clockwise |
| `x` | Non-locking hard drop |
| `Space` | Locking hard drop |
| `c` | Hold |
| `s` | Play |
| `p` | Pause |
| `q` | Quit |

## License

This project is licensed under the `MIT` License. See the [LICENSE](../LICENSE)
file for details.
