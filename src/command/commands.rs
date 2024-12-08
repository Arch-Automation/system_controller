use super::serde;
use crate::definitions::Vector2d;
use std::sync::Arc;

#[derive(Debug, Copy, Clone)]
pub enum ActuatorCommand {
    Idle,
    Forward,
    Reverse,
}

// One byte: 0: stop, 1: forward mode, 2: reverse mode
// [ [] [][][][][][][][][][][] ]
impl serde::Serde for ActuatorCommand {
    fn deserialize(
        command_payload: &[u8]
    ) -> Result<Arc<Self>, ()> {
        match command_payload[0] {
            0 => Ok(Arc::new(ActuatorCommand::Idle)),
            1 => Ok(Arc::new(ActuatorCommand::Forward)),
            2 => Ok(Arc::new(ActuatorCommand::Reverse)),
            _ => Err(())
        }
    }
}


#[derive(Copy, Clone, Debug)]
pub enum DriveCommand {
    SetVector(Vector2d),
}

//   x: f32   y: f32   unused
// [ [][][][] [][][][] [][][][] ]
impl serde::Serde for DriveCommand {
    fn deserialize(
        command_payload: &[u8]
    ) -> Result<Arc<Self>, ()> {
        let mut x_component: [u8; 4] = [0; 4];
        let mut y_component: [u8; 4] = [0; 4];

        x_component[0] = command_payload[0];
        x_component[1] = command_payload[1];
        x_component[2] = command_payload[2];
        x_component[3] = command_payload[3];

        y_component[0] = command_payload[4];
        y_component[1] = command_payload[5];
        y_component[2] = command_payload[6];
        y_component[3] = command_payload[7];

        let x_component: f32 = f32::from_le_bytes(x_component);
        let y_component: f32 = f32::from_le_bytes(y_component);

        Ok(Arc::new(DriveCommand::SetVector(Vector2d {
            x: x_component,
            y: y_component,
        })))
    }
}

#[derive(Copy, Clone, Debug)]
pub enum LightCommand {
    On,
    Off,
    Blink,
}

// One byte: 0: Off, 1: On, 2: Blink
// [ [] [][][][][][][][][][][] ]
impl serde::Serde for LightCommand {
    fn deserialize(
        command_payload: &[u8]
    ) -> Result<Arc<Self>, ()> {
        match command_payload[0] {
            0 => Ok(Arc::new(LightCommand::Off)),
            1 => Ok(Arc::new(LightCommand::On)),
            2 => Ok(Arc::new(LightCommand::Blink)),
            _ => Err(())
        }
    }
}
