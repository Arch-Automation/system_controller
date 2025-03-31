mod motor_controller;

use motor_controller::MotorController;
use crate::{
    traits::Tick,
    error::PeripheralInitError,
    command::commands::DriveCommand,
    config::hardware::drive::DriveConfig,
    definitions::Vector2d,
};

pub struct Drive {
    rear_motor: MotorController,
    right_motor: MotorController,
    left_motor: MotorController,
    vector: Vector2d,
}

impl Drive {
    pub fn new(config: &DriveConfig) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            rear_motor: MotorController::new(config.gpio.rear_pin)?,
            right_motor: MotorController::new(config.gpio.right_pin)?,
            left_motor: MotorController::new(config.gpio.left_pin)?,
            vector: Vector2d{x: 0.0, y: 0.0},
        })
    }

    pub fn handle_command(&mut self, cmd: &DriveCommand) {
        println!("{:?}", cmd);

        match cmd {
            DriveCommand::SetVector(v) => {
                self.vector.x = v.x.clamp(-1.0, 1.0);
                self.vector.y = v.y.clamp(0.0, 1.0);
            }
        }
    }

    pub fn get_direction(&self) -> Vector2d {
        self.vector
    }

    pub fn get_rear_state(&self) -> bool {
        self.rear_motor.get_state()
    }
    pub fn get_right_state(&self) -> bool {
        self.right_motor.get_state()
    }
    pub fn get_left_state(&self) -> bool {
        self.left_motor.get_state()
    }

    fn set_motor_states(&mut self) {
        let rear_en = self.vector.y > 0.3;
        let right_en = self.vector.x > 0.3;
        let left_en = self.vector.x < -0.3;

        if right_en && left_en {
            // this shouldn't happen and I should probably do something
            // TODO: handle this
        }
        
        self.rear_motor.enable(rear_en);
        self.right_motor.enable(right_en);
        self.left_motor.enable(left_en);
    }
}

impl Tick for Drive {
    fn tick(&mut self, tick_count: u32) {
        self.set_motor_states();

        self.rear_motor.tick(tick_count);
        self.right_motor.tick(tick_count);
        self.left_motor.tick(tick_count);
    }
}
