{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell rec {
  # Get dependencies from the main package
  inputsFrom = [ (pkgs.callPackage ./default.nix { }) ];
  # Additional tooling
  buildInputs = with pkgs; [
    rust-analyzer # LSP Server
    rustfmt       # Formatter
    clippy        # Linter
    cargo-edit    # Tool for bumping workspace versions
  ];
}

