use embedded_can::ErrorKind;
use crate::spi::SpiPins;

#[embassy_executor::task]
pub async fn setup_receiver(_pins: SpiPins) {
    
}

pub fn tuneFreq() -> Result<u8, ErrorKind> {
    Ok(0)
}
