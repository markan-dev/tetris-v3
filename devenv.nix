{
  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };

  env = {
    RUST_BACKTRACE = 1;
  };
}
