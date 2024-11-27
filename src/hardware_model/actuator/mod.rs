use {
    crate::{
        error::PeripheralInitError,
        pin_map::ACTUATOR_MOTOR_PIN,
        traits::{ Tick, HardwareModule, Component },
    },
    rppal::gpio::{ OutputPin, Gpio },
};

pub struct Actuator {
    en_pin: OutputPin,

}

impl Actuator {
    pub fn new() -> Result<Self, PeripheralInitError> {
        Ok(Self {
            en_pin: Gpio::new().map_err(|e| {
                PeripheralInitError{
                    message: format!(
                        "Failed to init Gpio for pin {}: {}",
                        ACTUATOR_MOTOR_PIN,
                        e.to_string()
                    )
                }
            })?.get(ACTUATOR_MOTOR_PIN).map_err(|e| {
                PeripheralInitError {
                    message: format!(
                        "Failed to get gpio pin {}: {}",
                        ACTUATOR_MOTOR_PIN,
                        e.to_string()
                    )
                }
            })?.into_output(),
        })
    }
}

impl Tick for Actuator {
    fn tick(&mut self, tick_count: u128) {
        
    }
}

impl Component for Actuator {
    fn enable(&mut self) {
        self.en_pin.set_high();
    }
    fn disable(&mut self) {
        self.en_pin.set_low();
    }
}

impl HardwareModule for Actuator {
    fn handle_command(&mut self, cmd: crate::command::Command) {
        if cmd.en {
            self.enable();
        } else {
            self.disable();
        }
    }
}
