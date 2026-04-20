>[!WARNING]
>*This is not currently a usable project. It is still very much a work in progress. Instructions may not properly work, and functionality may be limited*
## stm-rust
This is a small project to learn how to build embedded rust projects in rust. I am using [Nix](https://nixos.org/) as a build system for repeatable builds.
I will be using the STM32 [Nucleo-G431KB](https://www.st.com/en/microcontrollers-microprocessors/stm32g431kb.html) for this project, as far as I'm aware, small changes need to be made to port this to other g4 boards, and larger changes need to be made compatible with stm32 boards more generally. Use at your own risk.

### Requirements
Clone the repository into your current directoy ```git clone https://github.com/minksd/stm-rust``` and then ```cd ./stm-rust```.

### Development
To enter a development environment with all of the necessary tools, use ```nix develop```.

Alternatively, use [nix-direnv](https://github.com/nix-community/nix-direnv) to automatically load the environment upon entering the directory.

### Building
To build the project use ```nix build```.

### Uploading and running
>[!NOTE] 
> probe-rs requires udev rules to be added. See [here](https://probe.rs/docs/getting-started/probe-setup/).
> If you are using NixOS, you can add this to your configuration.nix
> ```services.udev.packages = [ pkgs.probe-rs-tools ];```

To push the project to the board, simply use ```nix run```.
