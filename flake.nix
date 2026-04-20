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
    let
      overlays = [ rust-overlay.overlays.default ];
    in
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system overlays; };
      in
      {
        packages = {
          default = pkgs.callPackage ./. { inherit inputs system; };
          runner = pkgs.writeShellApplication {
            name = "run-stm-rust";
            text = "probe-rs run --connect-under-reset ${self.packages.${system}.default}/bin/stm-rust --chip STM32G431KB";
            runtimeInputs = [
              pkgs.probe-rs-tools
            ];
          };
          mock = pkgs.callPackage ./mock.nix {inherit inputs system;};
        };
        apps = {
          default = {
            type = "app";
            program = "${self.packages.${system}.runner}/bin/run-stm-rust";
          };
        };
        devShells = {

          default = pkgs.mkShell {
            inputsFrom = [ self.packages.${system}.default ];
            packages = [
              pkgs.nixfmt-tree
            ];
            shellHook = ''
              alias emacs="emacs -nw"
            '';
          };
        };
        formatter = nixpkgs.legacyPackages.x86_64-linux.nixfmt;
      }
    );
}
