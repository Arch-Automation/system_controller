use super::{ COMMAND_QUEUE, Module };

pub fn dispatch_next_command(hardware: &mut crate::HardwareModel) {
    let wrapper = COMMAND_QUEUE.lock().unwrap().pop_front();

    match wrapper {
        Some(w) => {
            match w.module {

                Module::Actuator => {
                    let cmd =
                        std::mem::ManuallyDrop::into_inner(
                            unsafe{w.command.actuator}
                        );

                    hardware.actuator.handle_command(cmd.as_ref());
                },
                Module::Light => {
                    let cmd =
                        std::mem::ManuallyDrop::into_inner(
                            unsafe{w.command.light}
                        );

                    hardware.light.handle_command(cmd.as_ref());
                },
                Module::Drive => {
                    let cmd =
                        std::mem::ManuallyDrop::into_inner(
                            unsafe{w.command.drive}
                        );

                    hardware.drive.handle_command(cmd.as_ref());
                },

            }
        },
        None => {}
    }
}
