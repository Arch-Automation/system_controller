use crate::hardware_model::{
    HardwareModel,
};
use super::TELEMETRY_PACKET_SIZE;

const SERIALIZED_BUFFER_SIZE: u8 = 3;

pub struct ActuatorTelemetry {
    pub current_state: u8,
    pub target_state: u8,
}

impl ActuatorTelemetry {
    pub fn new() -> Self {
        Self {
            current_state: 0x0,
            target_state: 0x0,
        }
    }
}

impl super::Telemeter for ActuatorTelemetry {
    fn collect(&mut self, hardware: &HardwareModel) {
        let actuator = &hardware.actuator;

        self.current_state = actuator.get_current_state() as u8;
        self.target_state = actuator.get_target_state() as u8;
    }
    fn serialize(&self) -> ([u8; TELEMETRY_PACKET_SIZE], u8) {
        let mut buffer: [u8; TELEMETRY_PACKET_SIZE] = [0; TELEMETRY_PACKET_SIZE];

        buffer[0] = self.current_state;
        buffer[1] = self.target_state;

        (buffer, SERIALIZED_BUFFER_SIZE)
    }
}
