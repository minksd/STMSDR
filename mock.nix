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
  nativeBuildInputs = with pkgs; [
    cargo-binutils
    probe-rs-tools
  ];
  cargoBuildOptions = opts: opts ++ [ "--features" "mock" ];
  CARGO_BUILD_TARGET = "thumbv7em-none-eabihf";
  CARGO_BUILD_RUSTFLAGS = "-C link-arg=-Tlink.x";
}
