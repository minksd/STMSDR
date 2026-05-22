{
  pkgs,
  lib,
  inputs,
  system,
  pname,
  packageToolchain,
}:
let
  
  naersk' = inputs.naersk.lib.${system}.override {
    cargo = packageToolchain;
    rustc = packageToolchain;
  };
in
naersk'.buildPackage {
  inherit pname;
  src = ./.;
  release = true;
  nativeBuildInputs = with pkgs; [
    flip-link
  ];
  CARGO_BUILD_TARGET = "thumbv7em-none-eabihf";
  CARGO_BUILD_RUSTFLAGS = "-C linker=flip-link -C link-arg=--nmagic -C link-arg=-Tlink.x -C link-arg=-Tdefmt.x";

  DEFMT_LOG = "info";
}
