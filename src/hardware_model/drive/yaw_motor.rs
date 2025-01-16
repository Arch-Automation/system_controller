use super::{ MotorController, PwmStep };
use rppal::{
    gpio::{ Gpio, OutputPin },
    pwm::{ Channel, Pwm, Polarity, }
};
use crate::{
    traits::Tick,
    error::PeripheralInitError,
    config::hardware::drive::DriveConfig,
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum YawMotor {
    Left,
    Right,
    None,
}

pub struct YawMotorController {
    yaw_switch_pin: OutputPin,
    pwm_pin: Pwm,
    target_duty_cycle: f64,
    active_motor: YawMotor,
    target_motor: YawMotor,
    pwm_step: PwmStep,
}

impl YawMotorController {
    pub fn new(pwm_channel: Channel, config: &DriveConfig) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            yaw_switch_pin: Gpio::new().map_err(|e| {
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
            pwm_pin: Pwm::with_frequency(
                pwm_channel,
                50000.0,
                0.0,
                Polarity::Normal,
                true
            ).map_err(|e| PeripheralInitError{
                message: format!("Failed to get motor pin as pwm: {}", e)
            })?,
            target_duty_cycle: 0.0,
            active_motor: YawMotor::None,
            target_motor: YawMotor::None,
            pwm_step: PwmStep {up: config.pwm_step_up, down: config.pwm_step_down},
        })
    }

    pub fn set_motor(&mut self, motor: YawMotor) {
        self.target_motor = motor;
    }

    fn update(&mut self) {
        let current_dc = self.pwm_pin.duty_cycle().unwrap();
        let mut target_dc: f64 = 0.0;

        if self.active_motor != self.target_motor {
            if current_dc < f64::EPSILON {
                self.active_motor = self.target_motor;
            }
        } else {
            target_dc = self.target_duty_cycle;
        }

        self.pwm_pin.set_duty_cycle(super::compute_new_duty_cycle(
            current_dc, target_dc, self.pwm_step.up, self.pwm_step.down
        )).unwrap();

        match self.active_motor {
            YawMotor::None => self.enable(false),
            YawMotor::Left => {
                self.enable(true);
                self.yaw_switch_pin.set_high();
            },
            YawMotor::Right => {
                self.enable(true);
                self.yaw_switch_pin.set_low();
            }
        }
    }

    pub fn get_active_motor(&self) -> u8 {
        self.active_motor.clone() as u8
    }

    pub fn get_current_duty_cycle(&self) -> f64 {
        self.pwm_pin.duty_cycle().unwrap()
    }

    pub fn get_target_duty_cycle(&self) -> f64 {
        self.target_duty_cycle
    }
}

impl Tick for YawMotorController {
    fn tick(&mut self, _tick_count: u32) {
        self.update()
    }
}

impl MotorController for YawMotorController {
    fn set_duty_cycle(&mut self, duty_cycle: f64) {
        self.target_duty_cycle = duty_cycle;
    }

    fn enable(&mut self, en: bool) {
        if en {
            self.pwm_pin.enable().unwrap();
        } else {
            self.pwm_pin.disable().unwrap();
        }
    }

    fn is_enabled(&self) -> bool {
        self.pwm_pin.is_enabled().unwrap()
    }
}
