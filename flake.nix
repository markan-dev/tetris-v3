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

        mkPackages = builtins.mapAttrs (
          name: text: pkgs.writeShellApplication {inherit name text;}
        );

        mkShells = builtins.mapAttrs (name: config: pkgs.mkShell config);

        cargoRunCmd = {
          bin,
          target,
          extra ? "",
        }:
          builtins.concatStringsSep " " [
            "cargo"
            "run"
            "--release"
            "--bin"
            bin
            "--target"
            target
            extra
          ];
      in {
        packages = mkPackages {
          esp32s3 = cargoRunCmd {
            bin = "esp32s3";
            target = "xtensa-esp32s3-none-elf";
            extra = "-Zbuild-std=core";
          };
          terminal = cargoRunCmd {
            bin = "terminal";
            target = "x86_64-unknown-linux-gnu";
          };
        };

        devShells = mkShells {
          nightly = {
            buildInputs = with pkgs; [
              rust-bin.nightly.latest.default
            ];
          };
          default = {
            buildInputs = with pkgs; [
              espflash
              espup
              rustup
            ];

            shellHook = ''
              if [ ! -f "export-esp.sh" ]; then
                espup install -t "esp32s3" -f "export-esp.sh"
              fi
              source "export-esp.sh"
            '';
          };
        };
      }
    );
}
