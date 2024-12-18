mod motor;
mod yaw_motor;

use motor::Motor;
use yaw_motor::YawMotor;
use crate::{
    traits::Tick,
    error::PeripheralInitError,
    command::commands::DriveCommand,
    config::hardware::drive::DriveConfig,
    definitions::Vector2d,
};

pub struct Drive {
    yaw_motor: YawMotor,
    rear_motor: Motor,
    vector: Vector2d,
}

impl Drive {
    pub fn new(config: &DriveConfig) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            yaw_motor: YawMotor::new(rppal::pwm::Channel::Pwm1, config)?,
            rear_motor: Motor::new(rppal::pwm::Channel::Pwm0, config)?,
            vector: Vector2d{x: 0.0, y: 0.0},
        })
    }

    pub fn handle_command(&mut self, cmd: &DriveCommand) {
        println!("{:?}", cmd);

        match cmd {
            // TODO: check vec for sensical values
            DriveCommand::SetVector(v) => self.vector = v.to_owned()
        }
    }

    fn set_forward_drive(&mut self) {
        let magnitude = self.vector.y;
        self.rear_motor.set_target_duty_cycle(magnitude);
    }

    fn set_yaw_drive(&mut self) {
        let magnitude = self.vector.x.abs();

        if self.vector.x > 0.0 {
            self.yaw_motor.set_left_drive(magnitude);
        } else {
            self.yaw_motor.set_right_drive(magnitude);
        }
    }
}

impl Tick for Drive {
    fn tick(&mut self, tick_count: u128) {
        self.set_forward_drive();
        self.set_yaw_drive();

        self.yaw_motor.tick(tick_count);
        self.rear_motor.tick(tick_count);
    }
}
