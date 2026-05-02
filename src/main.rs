#![no_std]
#![no_main]

use core::{ str::FromStr};

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts, dma, peripherals, usart
};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

mod spi;
use spi::{SpiPins};

mod display;
use display::{DisplayPins, setup_display};

mod dsp;
use dsp::{DspPins, setup_dsp};

mod receiver;
use receiver::setup_receiver;

bind_interrupts!(pub struct Irqs {
    USART1 => usart::InterruptHandler<peripherals::USART1>;
    DMA1_CHANNEL2 => dma::InterruptHandler<peripherals::DMA1_CH2>;
    DMA1_CHANNEL3 => dma::InterruptHandler<peripherals::DMA1_CH3>;
});

#[embassy_executor::main]
async fn main(spawner: Spawner) {


    let p = embassy_stm32::init(Default::default());
    info!("Program Loaded. Preparing Connected Devices.");

    let spi_pins = SpiPins::new(p.PB3.into(), p.PB4.into(), p.PB5.into(), p.PA11.into());
    let dsp_pins = DspPins::new(p.PA0.into(), p.PA1.into());
    let display_pins = DisplayPins::new(p.USART2 ,p.PA2, p.PA3);
    info!("Allocated Pins");

    spawner.spawn(setup_receiver(spi_pins).unwrap());
    spawner.spawn(setup_dsp(dsp_pins).unwrap());
    spawner.spawn(setup_display(display_pins).unwrap());
    info!("Spawned Tasks");
    loop {
	info!("Now in main loop");
	Timer::after_secs(10).await;
    }
}



