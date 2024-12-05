mod command;
mod definitions;
mod error;
mod hardware_model;
mod metrics;
mod pin_map;
mod traits;

use traits::Tick;
use hardware_model::HardwareModel;
use std::time::Duration;
use std::sync::{ Arc, atomic::{ AtomicBool, Ordering} };
use ctrlc;

const TICK_RATE: Duration = Duration::from_millis(100);

#[tokio::main]
async fn main() {
    let mut hardware = init_system().unwrap();
    run_system(&mut hardware).await;
    stop_system();
}


fn init_system() -> Result<HardwareModel, error::PeripheralInitError> {
    println!("Initializing system..");

    command::start_command_listener();

    hardware_model::HardwareModel::new()
}

async fn run_system(hardware: &mut HardwareModel) {
    println!("Starting system");
    let mut tick_count: u128 = 0;
    let run_system: Arc<AtomicBool> = 
        Arc::new(AtomicBool::new(true));
    let run_system_sigint = run_system.clone();

    ctrlc::set_handler(move || {
        run_system_sigint.store(false, Ordering::SeqCst);
    })
    .expect("Failed to set up SIGINT handler.");

    while run_system.load(Ordering::SeqCst) {
        let tick_start = std::time::Instant::now();

        command::dispatch(hardware);
        hardware.tick(tick_count);

        tick_count += 1;

        let tick_end = std::time::Instant::now();
        let tick_delta = tick_end.duration_since(tick_start);
        let delay = TICK_RATE.checked_sub(tick_delta)
            .get_or_insert(Duration::ZERO).clone();

        std::thread::sleep(delay);
    }
}

fn stop_system() {
    println!("Shutting down");
}
