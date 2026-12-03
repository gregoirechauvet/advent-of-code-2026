{ pkgs ? import <nixpkgs> {} }:

let
  # Creates a single derivation with symlinks to all Rust binaries
  rustToolchain = pkgs.symlinkJoin {
    name = "rust-toolchain";
    paths = [
      pkgs.rustc
      pkgs.cargo
      pkgs.rustfmt
      pkgs.clippy
    ];
  };
  rustStdlibSrc = "${pkgs.rustPlatform.rustLibSrc}";
in
pkgs.mkShell {
  buildInputs = [
    rustToolchain
  ];

  shellHook = ''
    mkdir -p .nix-rust
    ln -sfn "${rustToolchain}" .nix-rust/toolchain

    if [ ! -d .nix-rust/stdlib ] || [ "$(cat .nix-rust/.stdlib-src 2>/dev/null)" != "${rustStdlibSrc}" ]; then
      chmod -R u+w .nix-rust/stdlib 2>/dev/null || true
      rm -rf .nix-rust/stdlib
      cp -r --no-preserve=mode "${rustStdlibSrc}" .nix-rust/stdlib
      chmod -R u+rwX .nix-rust/stdlib
      echo "${rustStdlibSrc}" > .nix-rust/.stdlib-src
    fi

    export RUST_SRC_PATH="$PWD/.nix-rust/stdlib"
  '';
}
