use rppal::{ gpio::{ Gpio, OutputPin }, pwm };
use crate::error::PeripheralInitError;
use crate::traits::Tick;

pub struct Motor {
    // TODO: Probably use pwm so output can be varied
    en_pin: OutputPin,
    //drive_magnitude: f32,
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

            //drive_magnitude: 0.0,
        })
    }

    pub fn enable(mut self) {
        self.en_pin.set_high();
    }

    pub fn disable(mut self) {
        self.en_pin.set_low();
    }

    //pub fn set_drive_magnitude(self, _mag: f32) {
    //    //if mag <= 1.0 && mag >= 0.0 {
    //    //    self.drive_magnitude = mag;
    //    //}
    //}
}

impl Tick for Motor {
    fn tick(&mut self, _tick_count: u128) {
        
    }
}
