{
  self,
  pkgs,
  system,
  shellToolchain,
  pname,
  ...
}:
let
in pkgs.mkShell {
  inputsFrom = [ self.packages.${system}.default ];
  packages = [
    #Contains cargo, rustc, rust-analyzer, etc.
    shellToolchain
  ];
  shellHook = ''
              '';
}

