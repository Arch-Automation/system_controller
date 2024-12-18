use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct DriveConfig {
    pub gpio: DriveGpioConfig,
    pub pwm_step_up: f64,
    pub pwm_step_down: f64,
}

#[derive(Debug, Deserialize)]
pub struct DriveGpioConfig {
    pub yaw_switch_pin: u8,
}
