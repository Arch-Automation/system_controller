pub mod actuator;
pub mod light;
pub mod drive;
pub mod temperature;

use serde::Deserialize;
use actuator::ActuatorConfig;
use light::LightConfig;
use drive::DriveConfig;
use temperature::TemperatureConfig;

#[derive(Debug, Deserialize)]
pub struct HardwareConfig {
    pub actuator: ActuatorConfig,
    pub light: LightConfig,
    pub drive: DriveConfig,
    pub temperature: TemperatureConfig,
}
