{
  description = "Testing stm development in nix";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    flake-utils = {
      url = "github:numtide/flake-utils";
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      naersk,
    }@inputs:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ rust-overlay.overlays.default ];
        pkgs = import nixpkgs { inherit system overlays; };
        pname = "stmsdr";

        packageToolchain = pkgs.rust-bin.selectLatestNightlyWith (
          toolchain:
          toolchain.default.override {
            targets = [ "thumbv7em-none-eabihf" ];
            extensions = [
              "rust-src"
            ];
          }
        );
        shellToolchain = pkgs.rust-bin.selectLatestNightlyWith (
          toolchain:
          toolchain.default.override {
            targets = [ "thumbv7em-none-eabihf" ];
            extensions = [
              "rust-src"
              "rust-analyzer"
              "rustfmt"
              
            ];
          }
        );
      in
        {
          packages = {
            runner = pkgs.writeShellApplication {
              name = pname;
              text = "probe-rs run --connect-under-reset ${self.packages.${system}.default}/bin/${pname} --chip STM32G431KB";
              runtimeInputs = [
                pkgs.probe-rs-tools
              ];
            };
            default = pkgs.callPackage ./. {inherit system inputs pname packageToolchain;};
          };

          apps = {
            default = {
              type = "app";
              program = "${self.packages.${system}.runner}/bin/${pname}";
            };
          };
          devShells = {

            default = import ./rust-shell.nix { inherit system pkgs self shellToolchain pname;};
          };
          formatter = nixpkgs.legacyPackages.x86_64-linux.nixfmt;
        }
    );
}
