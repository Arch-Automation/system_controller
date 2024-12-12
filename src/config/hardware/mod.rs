pub mod actuator;
pub mod light;
pub mod drive;

use serde::Deserialize;
use actuator::ActuatorConfig;
use light::LightConfig;
use drive::DriveConfig;

#[derive(Debug, Deserialize)]
pub struct HardwareConfig {
    pub actuator: ActuatorConfig,
    pub light: LightConfig,
    pub drive: DriveConfig,
}
