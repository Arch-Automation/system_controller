pub mod commands;
mod dispatch;
mod listen;
mod serde;

use std::collections::VecDeque;
use std::sync::{ Arc, Mutex };
use once_cell::sync::Lazy;
use std::fs::remove_file;
use commands::*;
use crate::config::CommandingConfig;


static COMMAND_QUEUE: Lazy<Arc<Mutex<VecDeque<CommandDispatchWrapper>>>> =
    Lazy::new(|| {
        Arc::new(Mutex::new(VecDeque::new()))
    });

#[derive(Debug)]
pub enum Module {
    Actuator,
    Light,
    Drive,
}

struct CommandDispatchWrapper {
    module: Module,
    command: Command,
}

pub union Command {
    actuator: std::mem::ManuallyDrop<Arc<ActuatorCommand>>,
    light: std::mem::ManuallyDrop<Arc<LightCommand>>,
    drive: std::mem::ManuallyDrop<Arc<DriveCommand>>,
}

pub fn start_command_listener(config: &CommandingConfig) {
    let socket = config.socket.clone();
    let _ = remove_file(socket.as_str());

    tokio::spawn(async move {
        println!("Spawning command listener thread.");
        listen::listen(socket.as_str()).await;
    });
}

pub fn dispatch(hardware: &mut crate::HardwareModel) {
    dispatch::dispatch_next_command(hardware);
}
