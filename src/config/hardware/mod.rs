pub mod actuator;
pub mod light;
pub mod drive;
pub mod dht11;

use serde::Deserialize;
use actuator::ActuatorConfig;
use light::LightConfig;
use drive::DriveConfig;
use dht11::Dht11Config;

#[derive(Debug, Deserialize)]
pub struct HardwareConfig {
    pub actuator: ActuatorConfig,
    pub light: LightConfig,
    pub drive: DriveConfig,
    pub dht11: Dht11Config,
}
