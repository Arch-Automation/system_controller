mod command;
mod movement;
mod error;
mod traits;

use traits::HardwareModule;
use std::time::Duration;

const TICK_RATE: Duration = Duration::from_millis(100);

#[tokio::main]
async fn main() {
    let mut hardware = init_system().unwrap();
    run_system(&mut hardware).await;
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
    fn tick(&mut self, tick_count: u128) {
        self.movement.tick(tick_count);
    }
}

fn init_system() -> Result<HardwareModel, error::PeripheralInitError> {
    println!("Initializing system..");

    command::start_command_listener();

    HardwareModel::new()
}

async fn run_system(hardware: &mut HardwareModel) {
    println!("Starting system");
    let mut tick_count: u128 = 0;
    loop {
        let tick_start = std::time::Instant::now();

        command::dispatch();

        // assert state

        hardware.tick(tick_count);

        let tick_end = std::time::Instant::now();
        let tick_delta = tick_end.duration_since(tick_start);
        let delay = TICK_RATE.checked_sub(tick_delta)
            .get_or_insert(Duration::ZERO).clone();
        std::thread::sleep(delay);

        tick_count += 1;
    }
}

fn stop_system() {
    println!("Shutting down");
}
