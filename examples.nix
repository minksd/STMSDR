{
  pkgs,
  lib,
  inputs,
  system,
  name,
}:
let
  toolchain = pkgs.rust-bin.selectLatestNightlyWith (
    toolchain:
    toolchain.default.override {
      targets = [ "thumbv7em-none-eabihf" ];
      extensions = [
        "llvm-tools"
        "rust-src"
      ];
    }
  );
  naersk' = inputs.naersk.lib.${system}.override {
    cargo = toolchain;
    rustc = toolchain;
  };
in
naersk'.buildPackage {
  src = ./.;
  release = true;
  nativeBuildInputs = with pkgs; [
    cargo-binutils
    probe-rs-tools
  ];
  CARGO_BUILD_TARGET = "thumbv7em-none-eabihf";
  CARGO_BUILD_RUSTFLAGS = "-C link-arg=-Tlink.x -C link-arg=-Tdefmt.x";

  overrideMain = old: {
    preConfigure = ''
      cargo_build_options="$cargo_build_options --example ${name}"
    '';
  };
}
