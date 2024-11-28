use rppal::gpio::{ Gpio, OutputPin };
use crate::error::PeripheralInitError;
use crate::traits::{ Tick, Component };

pub struct Motor {
    // TODO: Probably use pwm so output can be varied
    en_pin: OutputPin,
}

impl Motor {
    pub fn new(control_pin: u8) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            //en_pin: pwm::Pwm::new().map_err(|e| {
            //    PeripheralInitError{
            //        message: format!("Failed to init Gpio for pin {}: {}", control_pin, e.to_string())
            //    }
            //})?.get(control_pin).map_err(|e| {
            //    PeripheralInitError {
            //        message: format!("Failed to get gpio pin {}: {}", control_pin, e.to_string())
            //    }
            //})?.into_output(),
            en_pin: Gpio::new().map_err(|e| {
                PeripheralInitError{
                    message: format!("Failed to init Gpio for pin {}: {}", control_pin, e.to_string())
                }
            })?.get(control_pin).map_err(|e| {
                PeripheralInitError {
                    message: format!("Failed to get gpio pin {}: {}", control_pin, e.to_string())
                }
            })?.into_output(),
        })
    }

    //pub fn set_drive_magnitude(self, _mag: f32) {
    //    //if mag <= 1.0 && mag >= 0.0 {
    //    //    self.drive_magnitude = mag;
    //    //}
    //}
}

impl Component for Motor {
    fn enable(&mut self) {
        self.en_pin.set_high();
    }
    fn disable(&mut self) {
        self.en_pin.set_low();
    }
}

impl Tick for Motor {
    fn tick(&mut self, _tick_count: u128) {
        
    }
}
