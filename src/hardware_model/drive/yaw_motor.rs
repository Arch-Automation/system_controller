use super::Motor;
use rppal::pwm::Channel;
use crate::{
    traits::{ Tick, Component },
    error::PeripheralInitError,
};

pub struct YawMotor {
    left_motor: Motor,
    //right_motor: Motor,
}

impl YawMotor {
    pub fn new(pwm_channel: Channel) -> Result<Self, PeripheralInitError> {
        Ok(Self {
            left_motor: Motor::new(pwm_channel)?,
            //right_motor: Motor::new(pwm_channel)?,
        })
    }

    pub fn set_left_drive(&mut self, magnitude: f32) {
        self.left_motor.enable();
        //self.right_motor.disable();

        // set left drive mag
        self.left_motor.set_duty_cycle(magnitude);
    }

    //pub fn set_right_drive(&mut self, magnitude: f32) {
    //    self.left_motor.disable();
    //    self.right_motor.enable();

    //    // set right drive mag
    //}
}

impl Tick for YawMotor {
    fn tick(&mut self, tick_count: u128) {
        self.left_motor.tick(tick_count);
        //self.right_motor.tick(tick_count);
    }
}
