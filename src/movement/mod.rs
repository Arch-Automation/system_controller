pub mod drive;
pub mod actuation;

use crate::error::PeripheralInitError;
use crate::traits::HardwareModule;

pub struct Movement {
    drive: drive::Drive,
    //actuation: actuation::B
}

impl Movement {
    pub fn new() -> Result<Self, PeripheralInitError> {
        Ok(Movement {
            drive: drive::Drive::new()?,
        })
    }
}

impl HardwareModule for Movement {
    fn tick(&mut self, tick_count: u128) {
       self.drive.tick(tick_count); 
    }
}
