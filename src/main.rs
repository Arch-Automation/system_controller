mod movement;
mod error;
mod traits;

use traits::HardwareModule;
use std::time::Duration;

const TICK_RATE: Duration = Duration::from_millis(100);

fn main() {
    let mut hardware = init_system().unwrap();
    run_system(&mut hardware);
    stop_system();
}

struct HardwareModel {
    movement: movement::Movement,
}

impl HardwareModel {
    pub fn new() -> Result<HardwareModel, error::PeripheralInitError> {
        Ok(HardwareModel {
            movement: movement::Movement::new()?,
        })
    }
}

impl traits::HardwareModule for HardwareModel {
    fn tick(&mut self) {
        self.movement.tick();
    }
}

fn init_system() -> Result<HardwareModel, error::PeripheralInitError> {
    println!("Initializing system..");
    HardwareModel::new()
}

fn run_system(hardware: &mut HardwareModel) {
    println!("Starting system");
    loop {
        // assert state

        hardware.tick();
        std::thread::sleep(TICK_RATE);
    }
}

fn stop_system() {
    println!("Shutting down");

}
