use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct DriveConfig {
    pub gpio: DriveGpioConfig,
    pub pwm_step_up: f64,
    pub pwm_step_down: f64,
}

#[derive(Debug, Deserialize)]
pub struct DriveGpioConfig {
    pub rear_pin: u8,
    pub right_pin: u8,
    pub left_pin: u8,
}
