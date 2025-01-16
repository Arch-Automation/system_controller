mod yaw_motor;
mod rear_motor;

use yaw_motor::{
    YawMotorController,
    YawMotor,
};
use rear_motor::RearMotorController;
use crate::{
    traits::Tick,
    error::PeripheralInitError,
    command::commands::DriveCommand,
    config::hardware::drive::DriveConfig,
    definitions::Vector2d,
};

pub struct Drive {
    yaw_motor: YawMotorController,
    rear_motor: RearMotorController,
    vector: Vector2d,
}

struct PwmStep {
    up: f64,
    down: f64,
}

impl Drive {
    pub fn new(config: &DriveConfig) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            yaw_motor: YawMotorController::new(rppal::pwm::Channel::Pwm1, config)?,
            rear_motor: RearMotorController::new(rppal::pwm::Channel::Pwm0, config)?,
            vector: Vector2d{x: 0.0, y: 0.0},
        })
    }

    pub fn handle_command(&mut self, cmd: &DriveCommand) {
        println!("{:?}", cmd);

        match cmd {
            // TODO: check vec for sensical values
            DriveCommand::SetVector(v) => {
                self.vector.x = v.x.clamp(-1.0, 1.0);
                self.vector.y = v.y.clamp(0.0, 1.0);
            }
        }
    }

    pub fn get_direction(&self) -> Vector2d {
        self.vector
    }

    pub fn get_rear_duty_cycle(&self) -> f64 {
        self.rear_motor.get_current_duty_cycle()
    }

    pub fn get_rear_target_duty_cycle(&self) -> f64 {
        self.rear_motor.get_target_duty_cycle()
    }

    pub fn get_yaw_duty_cycle(&self) -> f64 {
        self.yaw_motor.get_current_duty_cycle()
    }

    pub fn get_yaw_target_duty_cycle(&self) -> f64 {
        self.yaw_motor.get_target_duty_cycle()
    }

    pub fn get_active_yaw_motor(&self) -> u8 {
        self.yaw_motor.get_active_motor()
    }

    fn set_forward_drive(&mut self) {
        let magnitude = self.vector.y as f64;
        self.rear_motor.set_duty_cycle(magnitude);
    }

    fn set_yaw_drive(&mut self) {
        let mut magnitude = self.vector.x.abs() as f64;

        if magnitude < f64::EPSILON {
            magnitude = 0.0;
            self.yaw_motor.set_motor(YawMotor::None);
        } else if self.vector.x > 0.0 {
            self.yaw_motor.set_motor(YawMotor::Right);
        } else {
            self.yaw_motor.set_motor(YawMotor::Left);
        }

        self.yaw_motor.set_duty_cycle(magnitude);
    }
}

impl Tick for Drive {
    fn tick(&mut self, tick_count: u32) {
        self.set_forward_drive();
        self.set_yaw_drive();

        self.yaw_motor.tick(tick_count);
        self.rear_motor.tick(tick_count);
    }
}

trait MotorController {
    fn set_duty_cycle(&mut self, duty_cycle: f64);
    fn enable(&mut self, en: bool);
    fn is_enabled(&self) -> bool;
}

fn compute_new_duty_cycle(
    current_dc: f64,
    target_dc: f64,
    step_up: f64,
    step_down: f64
) -> f64 {
    let delta = target_dc - current_dc;

    if delta > 0.0 + f64::EPSILON {
        let dc = current_dc + step_up;
        if dc > target_dc {
            target_dc
        } else {
            dc
        }
    } else if delta < 0.0 - f64::EPSILON {
        let dc = current_dc - step_down;
        if dc < target_dc {
            target_dc
        } else {
            dc
        }
    } else {
        target_dc
    }
}
