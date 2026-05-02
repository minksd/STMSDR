use core::str::FromStr;

use defmt::{info,warn};
use embassy_stm32::{
    mode::Blocking,
    peripherals::{PA2, PA3, USART2},
    usart::{self, Config, Uart},
    Peri,
};
use embassy_time::Timer;
use heapless::{String, format};

pub struct DisplayPins {
    peri: Peri<'static, USART2>,
    tx: Peri<'static, PA2>,
    rx: Peri<'static, PA3>,
}
impl DisplayPins {
    pub fn new(
        peri: Peri<'static, USART2>,
        tx: Peri<'static, PA2>,
        rx: Peri<'static, PA3>,
    ) -> DisplayPins {
        DisplayPins {
            peri: peri,
            rx: rx,
            tx: tx,
        }
    }
}
pub struct Display {
    line_length: u8,
    uart: Uart<'static, Blocking>,
}
impl Display {
    pub fn new(line_length: u8, DisplayPins { peri, tx, rx }: DisplayPins) -> Display {
        let display = Display {
            line_length: line_length,
            uart: usart::Uart::new_blocking(peri, rx, tx, Config::default()).unwrap(),
        };
        info!("Created Display");
        return display;
    }
    pub fn write(&mut self, data: &[u8]) {
        match self.uart.blocking_write(data) {
            Err(e) => {
                panic!("{}", e)
            }
            _ => {}
        };
    }
}

#[embassy_executor::task]
pub async fn setup_display(display_pins: DisplayPins) {
    info!("Started Display Setup");
    let mut display = Display::new(32, display_pins);
    let first: String<2048> = (0..=255)
	.step_by(4)
	.into_iter()
	.map(|value| value_to_ansi_color(&value))
	.fold(String::new(), |mut collector, new| {
	    new.chars().for_each(|char| collector.push(char).unwrap());
	    collector
	});
    let second: String<2048> = (0..=255)
	.step_by(4)
	.rev()
	.into_iter()
	.map(|value| value_to_ansi_color(&value))
	.fold(String::new(), |mut collector, new| {
	    new.chars().for_each(|char| collector.push(char).unwrap());
	    collector
	});

    loop {
	info!("Should be writing to usart");
	display.write("\x1b[2J\x1b[999;1H".as_bytes());
	display.write("0-255\n\r".as_bytes());
	display.write(first.as_bytes());
	display.write("\x1b[0m\n\r".as_bytes());
	display.write("255-0\n\r".as_bytes());
	display.write(second.as_bytes());
	display.write("\x1b[0m".as_bytes());
	Timer::after_secs(1).await;
    }
}

fn value_to_ansi_color<'a>(val:&'a u8) -> String<32> {
    // Linearly calculate Red and Blue channels
    let r = val;
    let g = val/2;
    let b = 255 - val;
    return match format!(32;"\x1b[48;2;{};{};{}m ",r,g,b) {
	Ok(out) => out,
	Err(_) => {
	    warn!("Error in ansi conversion");
	    String::from_str("").unwrap()
	}
    };
}

