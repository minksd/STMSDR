use embassy_stm32::{Peri, Peripherals, gpio::AnyPin};

type PeriAny = Peri<'static, AnyPin>;
pub struct DspPins {
    am_antenna_pin: PeriAny,
    fm_antenna_pin: PeriAny,
}
impl DspPins {
    pub fn new(am_antenna_pin: PeriAny, fm_antenna_pin: PeriAny) -> DspPins {
        DspPins {
            am_antenna_pin: am_antenna_pin,
            fm_antenna_pin: fm_antenna_pin,
        }
    }
}

#[embassy_executor::task]
pub async fn setup_dsp(_dsp_pins: DspPins){

}

