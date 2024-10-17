
{ pkgs ? import <nixpkgs> { } }:
let 
    libPath = with pkgs; lib.makeLibraryPath [
      libGL
      libxkbcommon
      wayland
    ];
in pkgs.mkShell rec {
  # Get dependencies from the main package
  # Additional tooling
  buildInputs = with pkgs; [
    rust-analyzer # LSP Server
    rustfmt       # Formatter
    clippy        # Linter
    cargo-edit    # Tool for bumping workspace versions
    jack2
    pkg-config
    rustup
  ];
  
  LD_LIBRARY_PATH = libPath;
}


