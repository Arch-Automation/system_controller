mod motor;

use motor::Motor;
use crate::{ error::PeripheralInitError, traits::HardwareModule };

const LEFT_MOTOR_PIN: u8 = 19;

pub struct Drive {
    //rear_motor: Motor,
    left_motor: Motor,
    //right_motor: Motor,
}

pub struct DriveVector {
    x: f32,
    y: f32,
}

impl Drive {
    pub fn new() -> Result<Self, PeripheralInitError> {
        Ok(Self {
            //rear_motor: Motor::new(todo!("Determine motor pins"))?,
            left_motor: Motor::new(LEFT_MOTOR_PIN)?,
            //right_motor: Motor::new(todo!())?,
        })
    }

    pub fn drive(vec: DriveVector) {
        // normalize vector probably
        // compute desired output for each motor
        // apply correct voltage/pwm

    }
}

impl HardwareModule for Drive {
    fn tick(&mut self, tick_count: u128) {
        //self.rear_motor.tick();
        self.left_motor.tick(tick_count);
        //self.right_motor.tick();
    }
}

//impl DriveVector {

//}
