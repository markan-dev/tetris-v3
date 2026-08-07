{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    nixpkgs,
    rust-overlay,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        overlays = [(import rust-overlay)];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
      in {
        devShells.default = with pkgs;
          mkShell {
            buildInputs = [
              (
                rust-bin.selectLatestNightlyWith
                (toolchain:
                  toolchain.default.override {
                    extensions = ["rust-src"];
                  })
              )
              espflash
              espup
              rustup
            ];

            shellHook = ''
              if [ ! -f "export-esp.sh" ]; then
                espup install -f "export-esp.sh"
              fi
              source "export-esp.sh"
            '';
          };
      }
    );
}
