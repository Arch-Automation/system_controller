use super::Motor;
use rppal::{ gpio::{ Gpio, OutputPin }, pwm::Channel };
use crate::{
    traits::{ Tick, Component },
    error::PeripheralInitError,
    config::hardware::drive::DriveConfig,
};

#[derive(Debug, PartialEq, Eq, Clone)]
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
    pub fn new(pwm_channel: Channel, config: &DriveConfig) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            yaw_switch: Gpio::new().map_err(|e| {
                PeripheralInitError{
                    message: format!(
                        "Failed to init Gpio for pin {}: {}",
                        config.gpio.yaw_switch_pin,
                        e.to_string()
                    )
                }
            })?.get(config.gpio.yaw_switch_pin).map_err(|e| {
                PeripheralInitError {
                    message: format!(
                        "Failed to get gpio pin {}: {}",
                        config.gpio.yaw_switch_pin,
                        e.to_string()
                    )
                }
            })?.into_output(),
            left_motor: Motor::new(pwm_channel, config)?,
            right_motor: Motor::new(pwm_channel, config)?,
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

    pub fn get_active_motor(&self) -> u8 {
        self.active_motor.clone() as u8
    }

    pub fn get_current_duty_cycle(&self) -> f32 {
        self.left_motor.get_current_duty_cycle()
    }

    pub fn get_target_duty_cycle(&self) -> f32 {
        self.left_motor.get_target_duty_cycle()
    }

    #[allow(dead_code)]
    pub fn stop(&mut self) {
        self.left_motor.disable();
        self.right_motor.disable();
        self.active_motor = ActiveMotor::None;
    }
}

impl Tick for YawMotor {
    fn tick(&mut self, tick_count: u32) {
        self.left_motor.tick(tick_count);
        self.right_motor.tick(tick_count);
    }
}
