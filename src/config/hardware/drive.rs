use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct DriveConfig {
    pub gpio: DriveGpioConfig,
}

#[derive(Debug, Deserialize)]
pub struct DriveGpioConfig {
    pub yaw_switch_pin: u8,
}
