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

        examples = [
          "spi"
          "blinky_delay"
        ];
        buildDefaultPackageAttr = system: name: {
          ${name} = if (name == "default") then pkgs.callPackage ./. {inherit system inputs;} else pkgs.callPackage ./examples.nix {inherit system name inputs;};
        };
        runner = name: example: pkgs.writeShellApplication {
          name = "run-stm-rust";
          text = if (!example) then "probe-rs run --connect-under-reset ${self.packages.${system}.${name}}/bin/stm-rust --chip STM32G431KB"
                 else "probe-rs run --connect-under-reset ${self.packages.${system}.${name}}/bin/${name} --chip STM32G431KB";
          runtimeInputs = [
            pkgs.probe-rs-tools
          ];
        };
        buildDefaultAppAttr = system: name: {
          ${name} = {
            type = "app";
            program = "${runner name (if (name == "default") then false else true)}/bin/run-stm-rust";};
        };
      in
        {
          packages = (buildDefaultPackageAttr system "default") //
                     (builtins.foldl' (first: second: first // second) {} (map (buildDefaultPackageAttr system) (["default"] ++ examples)));
          apps = (builtins.foldl' (first: second: first // second) {} (map (buildDefaultAppAttr system) (examples ++ ["default"])));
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
