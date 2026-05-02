{
  pkgs,
  lib,
  inputs,
  system,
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
    flip-link
  ];
  CARGO_BUILD_TARGET = "thumbv7em-none-eabihf";
  CARGO_BUILD_RUSTFLAGS = "-C linker=flip-link -C link-arg=--nmagic -C link-arg=-Tlink.x -C link-arg=-Tdefmt.x";

  DEFMT_LOG = "info";
}
