use super::serde;

#[derive(Clone, Copy, Debug)]
pub enum ActuatorCommand {
    // 1: forward mode, 0: reverse
    Activate(bool),
    Deactivate,
}

// One byte: 0: disable, 1: forward mode, 2: reverse mode
impl serde::Serde for ActuatorCommand {
    fn deserialize(
        command_payload: &[u8]
    ) -> Result<Box<Self>, ()> {
        match command_payload[0] {
            0 => Ok(Box::new(ActuatorCommand::Deactivate)),
            1 => Ok(Box::new(ActuatorCommand::Activate(true))),
            2 => Ok(Box::new(ActuatorCommand::Activate(false))),
            _ => return Err(())
        }
    }
}

//pub en
