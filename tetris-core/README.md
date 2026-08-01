# Tetris Core

<!--toc:start-->
- [Tetris Core](#tetris-core)
  - [Overview](#overview)
  - [Prerequisites](#prerequisites)
  - [Using Nix](#using-nix)
  - [License](#license)
<!--toc:end-->

## Overview

**Tetris Core** provides traits, base structs, and helper macros for building
Tetris game.

Because of current const-evaluation limitations, this crate requires the
following unstable features:

- `const_cmp`
- `const_clone`
- `const_convert`
- `const_destruct`
- `const_index`
- `const_ops`
- `const_trait_impl`
- `derive_const`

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
