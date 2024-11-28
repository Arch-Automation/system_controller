mod actuator;
mod drive;

use crate::traits::Tick;
use actuator::Actuator;
use drive::Drive;

pub struct HardwareModel {
    pub actuator: Actuator,
    pub drive: Drive,
}

impl HardwareModel {
    pub fn new() -> Result<HardwareModel, crate::error::PeripheralInitError> {
        Ok(HardwareModel {
            actuator: Actuator::new()?,
            drive: Drive::new()?,
        })
    }
}

impl Tick for HardwareModel {
    fn tick(&mut self, tick_count: u128) {
        self.actuator.tick(tick_count);
        self.drive.tick(tick_count);
    }
}
