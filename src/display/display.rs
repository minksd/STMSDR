use core::{str::FromStr, usize};

use defmt::{info,warn};
use embassy_stm32::{
    mode::{ Mode}, usart::{Uart}
};
use embassy_time::Timer;
use embassy_sync::blocking_mutex::CriticalSectionMutex as Mutex;
use heapless::{String, format};

use crate::{ADC_BUFFER_COUNT, extras::extras::{Error, SafeContentBuffer}};
use crate::{ConcreteVcpDisplay};

pub struct VcpDisplay<M: Mode>
{
    uart: Uart<'static, M>,
    display_buffer: &'static SafeContentBuffer,
    #[allow(dead_code)]
    buffer_location: u16,
}

impl <M: Mode> VcpDisplay<M>
{
    pub fn new(uart: Uart<'static, M>, display_buffer: &'static SafeContentBuffer) -> Self {
        let display = VcpDisplay {
            uart,
	    display_buffer,
	    buffer_location: 0,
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
    pub fn write_next_data(&mut self) -> Result<(), Error> {	
	match self.display_buffer.get_from_buffer(self.buffer_location){
	    Ok(mutex) => {
		mutex.lock(| buffer_block | {
		    buffer_block.iter().for_each(|value| {
			self.write(value_to_ansi_color(&value).as_bytes())
		    })
		});
		self.increment_buffer_position();
		Ok(())
	    },
	    Err(e) => {
		Err(e)
	    },
	}
    }

    fn increment_buffer_position(&mut self) {
	self.buffer_location += 1;
	if self.buffer_location == ADC_BUFFER_COUNT {
	    self.buffer_location = 0;
	}
    }
}

#[embassy_executor::task]
pub async fn update_blocking_display(display_mutex: Mutex<ConcreteVcpDisplay>) {
    info!("Updating Display");

    loop {
	info!("Should be writing to usart");
	//Safe if never called from within another lock or lock_mut
	unsafe {
	    display_mutex.lock_mut( | display | {
		display.write("\x1b[2J\x1b[999;1H".as_bytes());
		display.write("All Zeros\n\r".as_bytes());
		display.write_next_data().unwrap();
		display.write("\x1b[0m".as_bytes());
	    });
	}
	Timer::after_secs(1).await;
    }
}

fn value_to_ansi_color<'a>(val: &u16) -> String<32> {
    let r = val & (!u8::MAX as u16);
    let g = 0;
    let b = val & (u8::MAX as u16);

    let format_string = match format!(32;"\x1b[48;2;{};{};{}m ",r,g,b) {
	Ok(out) => out,
	Err(_) => {
	    warn!("Error in ansi conversion");
	    String::from_str("").unwrap()
	}
    };
    return format_string
}



