use crate::hardware_model::HardwareModel;
use super::TELEMETRY_PACKET_SIZE;
use crate::definitions::Vector2d;

const SERIALIZED_BUFFER_SIZE: u8 = 9;

pub struct DriveTelemetry {
    pub vector: Vector2d,
    pub rear_en: bool,
    pub right_en: bool,
    pub left_en: bool,
}

impl DriveTelemetry {
    pub fn new() -> Self {
        Self {
            vector: Vector2d{x:0.0,y:0.0},
            rear_en: false,
            right_en: false,
            left_en: false,
        }
    }
}

impl super::Telemeter for DriveTelemetry {
    fn collect(&mut self, hardware: &HardwareModel) {
        let drive = &hardware.drive;
        
        self.vector = drive.get_direction();
        self.rear_en = drive.get_rear_state();
        self.right_en = drive.get_right_state();
        self.left_en = drive.get_left_state();
    }
    fn serialize(&self, buffer: &mut [u8; TELEMETRY_PACKET_SIZE]) -> u8 {
        let x_buf = self.vector.x.to_le_bytes();
        let y_buf = self.vector.y.to_le_bytes();

        buffer[0] = x_buf[0];
        buffer[1] = x_buf[1];
        buffer[2] = x_buf[2];
        buffer[3] = x_buf[3];

        buffer[4] = y_buf[0];
        buffer[5] = y_buf[1];
        buffer[6] = y_buf[2];
        buffer[7] = y_buf[3];

        buffer[8] = buffer[8] << self.rear_en as u8;
        buffer[8] = buffer[8] << self.right_en as u8;
        buffer[8] = buffer[8] << self.left_en as u8;

        SERIALIZED_BUFFER_SIZE
    }
}
