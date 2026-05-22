#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts, dma, mode::{Blocking, }, peripherals, usart::{self, Config}
};
use embassy_time::Timer;
use embassy_sync::blocking_mutex::CriticalSectionMutex as Mutex;
use extras::extras::SafeContentBuffer;
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

mod extras;
mod display;
mod receiver;
mod dsp;

use display::{VcpDisplay, update_blocking_display};

bind_interrupts!(pub struct Irqs {
    USART1 => usart::InterruptHandler<peripherals::USART1>;
    DMA1_CHANNEL2 => dma::InterruptHandler<peripherals::DMA1_CH2>;
    DMA1_CHANNEL3 => dma::InterruptHandler<peripherals::DMA1_CH3>;
});

pub const ADC_BUFFER_COUNT: u16 = 2;
pub const ADC_BUFFER_SIZE: u16 = 64;
    
pub type ConcreteVcpDisplay = VcpDisplay<Blocking>;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("Program Loaded.");

    let p = embassy_stm32::init(Default::default());
    
    info!("Allocating ADC Buffer");
    static ADC_BUFFER: StaticCell<SafeContentBuffer> = StaticCell::new();
    let adc_buffer_ref = ADC_BUFFER.init(SafeContentBuffer::new());

    info!("Setting up DSP");
    

    info!("Setting Up Display");
    let display_uart = usart::Uart::new_blocking(p.USART2, p.PA3, p.PA2, Config::default()).expect("Could not create uart with given parameters");
    let display = VcpDisplay::new(display_uart, adc_buffer_ref);
    


    spawner.spawn(update_blocking_display(Mutex::new(display)).unwrap());
    info!("Spawned Tasks");
    loop {
	info!("Now in main loop");
	Timer::after_secs(10).await;
    }
}



