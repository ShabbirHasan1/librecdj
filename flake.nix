
{
  description = "A devShell that can run three-d examples";

  inputs = {
    nixpkgs.url      = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url  = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils}:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        

        buildDeps = with pkgs; [
          pkg-config
          rust
          jack2

        ];

        utils = with pkgs; [
          rust-analyzer
        ];
      in
      with pkgs;
      {
        devShells.default = mkShell {
          name = "librecdj"; 
          buildInputs = buildDeps ++ utils;
        };
      }
    );
}
