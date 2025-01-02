use {
    crate::{
        error::PeripheralInitError,
        traits::Tick,
        command::commands::ActuatorCommand,
        config::hardware::actuator::ActuatorConfig,
    },
    rppal::gpio::{ OutputPin, Gpio },
};

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum ActuatorState {
    Reverse,
    Forward,
    Idle,
    Transition,
}

pub struct Actuator {
    reverse_mode_pin: OutputPin,
    forward_mode_pin: OutputPin,
    target_state: ActuatorState,
    state: ActuatorState,
}

impl Actuator {
    pub fn new(config: &ActuatorConfig) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            reverse_mode_pin: Gpio::new().map_err(|e| {
                PeripheralInitError{
                    message: format!(
                        "Failed to init Gpio for pin {}: {}",
                        config.gpio.reverse_pin,
                        e.to_string()
                    )
                }
            })?.get(config.gpio.reverse_pin).map_err(|e| {
                PeripheralInitError {
                    message: format!(
                        "Failed to get gpio pin {}: {}",
                        config.gpio.reverse_pin,
                        e.to_string()
                    )
                }
            })?.into_output(),

            forward_mode_pin: Gpio::new().map_err(|e| {
                PeripheralInitError{
                    message: format!(
                        "Failed to init Gpio for pin {}: {}",
                        config.gpio.forward_pin,
                        e.to_string()
                    )
                }
            })?.get(config.gpio.forward_pin).map_err(|e| {
                PeripheralInitError {
                    message: format!(
                        "Failed to get gpio pin {}: {}",
                        config.gpio.forward_pin,
                        e.to_string()
                    )
                }
            })?.into_output(),

            state: ActuatorState::Idle,
            target_state: ActuatorState::Idle,
        })
    }

    pub fn handle_command(
        &mut self,
        cmd: &ActuatorCommand
    ) {
        match cmd {
            // TODO: forward and reverse modes
            ActuatorCommand::Idle => self.set_idle_state(),
            ActuatorCommand::Forward => self.set_forward_state(),
            ActuatorCommand::Reverse => self.set_reverse_state(),
        }
    }

    pub fn get_current_state(&self) -> ActuatorState {
        self.state
    }

    pub fn get_target_state(&self) -> ActuatorState {
        self.target_state
    }
    
    fn set_reverse_state(&mut self) {
        self.state = ActuatorState::Transition;
        self.target_state = ActuatorState::Reverse;
    }
    fn set_forward_state(&mut self) {
        self.state = ActuatorState::Transition;
        self.target_state = ActuatorState::Forward;
    }
    fn set_idle_state(&mut self) {
        self.state = ActuatorState::Transition;
        self.target_state = ActuatorState::Idle;
    }

    fn stop_all(&mut self) {
        self.reverse_mode_pin.set_low();
        self.forward_mode_pin.set_low();
    }
}

impl Tick for Actuator {
    fn tick(&mut self, _tick_count: u32) {
        if self.state == ActuatorState::Transition {
            self.stop_all();
        }

        match self.state {
            ActuatorState::Idle => {
                self.stop_all();
            },
            ActuatorState::Forward => {
                self.forward_mode_pin.set_high();
                self.reverse_mode_pin.set_low();
            },
            ActuatorState::Reverse => {
                self.forward_mode_pin.set_low();
                self.reverse_mode_pin.set_high();
            },
            ActuatorState::Transition => self.state = self.target_state.clone(),
        };
    }
}
