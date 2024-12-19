mod actuator;
mod light;
mod drive;
mod dht11;

use crate::{ traits::Tick, config::hardware::HardwareConfig };
use actuator::Actuator;
use light::Light;
use drive::Drive;
use dht11::Dht11;

pub struct HardwareModel {
    pub actuator: Actuator,
    pub light: Light,
    pub drive: Drive,
    pub dht11: Dht11,
}

impl HardwareModel {
    pub fn new(config: &HardwareConfig)
        -> Result<HardwareModel, crate::error::PeripheralInitError>
    {
        Ok(HardwareModel {
            actuator: Actuator::new(&config.actuator)?,
            light: Light::new(&config.light)?,
            drive: Drive::new(&config.drive)?,
            dht11: Dht11::new(&config.temperature)?,
        })
    }
}

impl Tick for HardwareModel {
    fn tick(&mut self, tick_count: u128) {
        self.actuator.tick(tick_count);
        self.light.tick(tick_count);
        self.drive.tick(tick_count);
        self.dht11.tick(tick_count);
    }
}
