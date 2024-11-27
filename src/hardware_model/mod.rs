mod actuator;
mod drive;

use crate::traits::Tick;
use actuator::Actuator;

pub struct HardwareModel {
    pub actuator: Actuator,
}

impl HardwareModel {
    pub fn new() -> Result<HardwareModel, crate::error::PeripheralInitError> {
        Ok(HardwareModel {
            actuator: Actuator::new()?,
        })
    }
}

impl Tick for HardwareModel {
    fn tick(&mut self, tick_count: u128) {
        self.actuator.tick(tick_count);
    }
}
