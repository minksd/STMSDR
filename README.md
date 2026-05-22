>[!WARNING]
>*This is not currently a usable project. It is still very much a work in progress. Instructions may not properly work, and functionality may be limited*
## STMSDR

STMSDR is a software defined radio (SDR), built for the STM32 [Nucleo-G431KB](https://www.st.com/en/microcontrollers-microprocessors/stm32g431kb.html). It uses an [Si4735](https://www.digikey.com/en/products/detail/skyworks-solutions-inc/SI4735-D60-GU/2674322) Radio-on-a-Chip (ROC) for basic signal tuning and decoding of audio signals, sent to analog speakers. The STM processor controls the ROC over SPI, and also processes the incoming signal in parallel with it in order to show a spectrograph of the received signal. As far as I'm aware, small changes can be made to port this to other g4 boards, and larger changes need to be made compatible with stm32 boards more generally. Use at your own risk. This project uses [Nix](https://nixos.org/) as a build system for repeatable builds.

### Requirements
Clone the repository into your current directoy ```git clone https://github.com/minksd/STMSDR``` and then ```cd ./STMSDR```.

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

After connecting your computer to the STM board over usb, push the project to the board, using ```nix run```. The project is uploaded to the board automatically, and will begin running immediately.
