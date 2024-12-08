mod actuator;
mod light;
mod drive;

use crate::traits::Tick;
use actuator::Actuator;
use light::Light;
use drive::Drive;

pub struct HardwareModel {
    pub actuator: Actuator,
    pub light: Light,
    pub drive: Drive,
}

impl HardwareModel {
    pub fn new() -> Result<HardwareModel, crate::error::PeripheralInitError> {
        Ok(HardwareModel {
            actuator: Actuator::new()?,
            light: Light::new()?,
            drive: Drive::new()?,
        })
    }
}

impl Tick for HardwareModel {
    fn tick(&mut self, tick_count: u128) {
        self.actuator.tick(tick_count);
        self.light.tick(tick_count);
        self.drive.tick(tick_count);
    }
}
