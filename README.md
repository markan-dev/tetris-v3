# Tetris V3

<!--toc:start-->
- [Tetris V3](#tetris-v3)
  - [Overview](#overview)
  - [License](#license)
<!--toc:end-->

## Overview

![showcase](examples/showcase.gif)

**Tetris V3** is a Tetris implementation in bare-metal (no_std) Rust.

There are many Tetris
[variants](https://en.wikipedia.org/wiki/List_of_Tetris_variants), so this
project is split into three crates. This makes it easy to replace individual
components - for example, you can replace the score counter or the block
generator with alternative implementations without touching the rest of the
codebase.

- [tetris-core](tetris-core) game component traits, base structs, and helper macros.
- [tetris-backend](tetris-backend) default, [tetris.com](tetris.com) inspired game implementation.
- [tetris-terminal](tetris-terminal) hardware bindings for screen, keyboard, and time.

> [!WARNING]
> This project is currently under development.

## License

This project is licensed under the `MIT` License.
See the [LICENSE](LICENSE) file for details.
