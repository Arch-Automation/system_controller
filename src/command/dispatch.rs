use super::{ COMMAND_QUEUE, Component };
use crate::traits::HardwareModule;

pub fn dispatch_next_command(hardware: &mut crate::HardwareModel) {
    let command = COMMAND_QUEUE.lock().unwrap().pop_front();

    match command {
        Some(c) => {
            match c.component {
                Component::Motor => {
                    hardware.actuator.handle_command(c);
                },
            }
        },
        None => {}
    }
}
