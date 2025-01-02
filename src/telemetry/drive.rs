use crate::hardware_model::HardwareModel;
use super::TELEMETRY_PACKET_SIZE;
use crate::definitions::Vector2d;

const SERIALIZED_BUFFER_SIZE: u8 = 13;

pub struct DriveTelemetry {
    pub vector: Vector2d,
    pub rear_duty_cycle: u8,
    pub rear_target_duty_cycle: u8,
    pub yaw_duty_cycle: u8,
    pub yaw_target_duty_cycle: u8,
    pub yaw_active_motor: u8,
}

impl DriveTelemetry {
    pub fn new() -> Self {
        Self {
            vector: Vector2d{x:0.0,y:0.0},
            rear_duty_cycle: 0,
            rear_target_duty_cycle: 0,
            yaw_duty_cycle: 0,
            yaw_target_duty_cycle: 0,
            yaw_active_motor: 0,
        }
    }
}

impl super::Telemeter for DriveTelemetry {
    fn collect(&mut self, hardware: &HardwareModel) {
        let drive = &hardware.drive;
        
        self.vector = drive.get_direction();
        self.rear_duty_cycle = ( drive.get_rear_duty_cycle() * 100.0) as u8;
        self.rear_target_duty_cycle = ( drive.get_rear_target_duty_cycle() * 100.0 ) as u8;
        self.yaw_duty_cycle = ( drive.get_yaw_duty_cycle() * 100.0 ) as u8;
        self.yaw_target_duty_cycle = ( drive.get_yaw_target_duty_cycle() * 100.0 ) as u8;
        self.yaw_active_motor = drive.get_active_yaw_motor() as u8;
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

        buffer[8] = self.rear_duty_cycle;
        buffer[9] = self.rear_target_duty_cycle;
        buffer[10] = self.yaw_duty_cycle;
        buffer[11] = self.yaw_target_duty_cycle;
        buffer[12] = self.yaw_active_motor;

        SERIALIZED_BUFFER_SIZE
    }
}
