use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ActuatorConfig {
    pub gpio: ActuatorGpioConfig
}

#[derive(Debug, Deserialize)]
pub struct ActuatorGpioConfig {
    pub forward_pin: u8,
    pub reverse_pin: u8,
}
