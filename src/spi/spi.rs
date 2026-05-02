use embassy_stm32::{gpio::AnyPin, Peri};
type PeriAny = Peri<'static, AnyPin>;
pub struct SpiPins {
    sclk: PeriAny,
    miso: PeriAny,
    mosi: PeriAny,
    ss: PeriAny,
}
impl SpiPins {
    pub fn new(sclk: PeriAny, miso: PeriAny, mosi: PeriAny, ss: PeriAny) -> SpiPins {
        SpiPins {
            sclk: sclk,
            miso: miso,
            mosi: mosi,
            ss: ss,
        }
    }
}
