use super::Motor;
use rppal::{ gpio::{ Gpio, OutputPin }, pwm::Channel };
use crate::{
    traits::{ Tick, Component },
    error::PeripheralInitError,
    pin_map::DRIVE_YAW_SWITCH_PIN,
};

#[derive(Debug, PartialEq, Eq)]
enum ActiveMotor {
    Left,
    Right,
    None,
}

pub struct YawMotor {
    yaw_switch: OutputPin,
    left_motor: Motor,
    right_motor: Motor,
    active_motor: ActiveMotor,
}

impl YawMotor {
    pub fn new(pwm_channel: Channel) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            yaw_switch: Gpio::new().map_err(|e| {
                PeripheralInitError{
                    message: format!(
                        "Failed to init Gpio for pin {}: {}",
                        DRIVE_YAW_SWITCH_PIN,
                        e.to_string()
                    )
                }
            })?.get(DRIVE_YAW_SWITCH_PIN).map_err(|e| {
                PeripheralInitError {
                    message: format!(
                        "Failed to get gpio pin {}: {}",
                        DRIVE_YAW_SWITCH_PIN,
                        e.to_string()
                    )
                }
            })?.into_output(),
            left_motor: Motor::new(pwm_channel)?,
            right_motor: Motor::new(pwm_channel)?,
            active_motor: ActiveMotor::None,
        })
    }

    pub fn set_left_drive(&mut self, magnitude: f32) {
        self.yaw_switch.set_high();
        self.left_motor.enable();
        self.right_motor.disable();

        self.left_motor.set_target_duty_cycle(magnitude);

        if self.active_motor != ActiveMotor::Left {
            self.left_motor.set_duty_cycle(0.0);
            self.active_motor = ActiveMotor::Left;
        }
    }

    pub fn set_right_drive(&mut self, magnitude: f32) {
        self.yaw_switch.set_low();
        self.left_motor.disable();
        self.right_motor.enable();

        self.right_motor.set_target_duty_cycle(magnitude);

        if self.active_motor != ActiveMotor::Right {
            self.right_motor.set_duty_cycle(0.0);
            self.active_motor = ActiveMotor::Right;
        }
    }

    #[allow(dead_code)]
    pub fn stop(&mut self) {
        self.left_motor.disable();
        self.right_motor.disable();
        self.active_motor = ActiveMotor::None;
    }
}

impl Tick for YawMotor {
    fn tick(&mut self, tick_count: u128) {
        self.left_motor.tick(tick_count);
        self.right_motor.tick(tick_count);
    }
}
