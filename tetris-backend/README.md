# Tetris Backend

<!--toc:start-->
- [Tetris Backend](#tetris-backend)
  - [Overview](#overview)
    - [Matrix UI](#matrix-ui)
  - [Prerequisites](#prerequisites)
  - [Using Nix](#using-nix)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris Backend** provides implementations and mocks of the game components from
the [tetris-core](../tetris-core) crate.

### Matrix UI

It's designed for LED screens (e.g., 64×64) and uses a widget system. This
isolates display logic, lets you enable/disable certain UI parts. You can access
it by enabling the `matrix-ui` feature.

## Prerequisites

- [cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

## Using Nix

If you use Nix run:

```bash
nix develop
```

This automatically installs all dependencies.

## License

This project is licensed under the `MIT` License. See the [LICENSE](../LICENSE)
file for details.
