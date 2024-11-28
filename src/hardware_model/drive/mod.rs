mod motor;

use motor::Motor;
use crate::{
    traits::Tick,
    error::PeripheralInitError,
    pin_map::{
        REAR_MOTOR_PIN,
        LEFT_MOTOR_PIN,
        RIGHT_MOTOR_PIN,
    },
    command::commands::{ DriveCommand, DriveVector }
};

pub struct Drive {
    rear_motor: Motor,
    left_motor: Motor,
    right_motor: Motor,
    _vector: DriveVector,
}

impl Drive {
    pub fn new() -> Result<Self, PeripheralInitError> {
        Ok(Self {
            rear_motor: Motor::new(REAR_MOTOR_PIN)?,
            left_motor: Motor::new(LEFT_MOTOR_PIN)?,
            right_motor: Motor::new(RIGHT_MOTOR_PIN)?,
            _vector: DriveVector{x: 0.0, y: 0.0},
        })
    }

    pub fn handle_command(&mut self, cmd: &DriveCommand) {
        println!("{:?}", cmd);

        // check vec for sensical values
        // conver magnitude and direction into pwm for each motor



    }

    // Use positive Y for forward, positive X for right
    //pub fn apply_drive(self, x:f32, y:f32) {
    //    // get vec magnitude
    //    let mag = ((x*x) + (y*y)).sqrt();

    //    // normalize
    //    let x_norm = x / mag;
    //    let y_norm = y / mag;

    //    if x_norm > 0.0 {
    //        // self.right_motor.disable();
    //        // self.left_motor.enable();
    //        // self.left_motor.set_drive_magnitude(x_norm);
    //    } else {
    //        // self.left_motor.disable();
    //        // self.right_motor.enable();
    //        // self.right_motor.set_drive_magnitude(x_norm);
    //    }

    //    if y_norm > 0.0 {
    //        // self.front_motor.disable();
    //        //self.rear_motor.enable();
    //        //self.rear_motor.set_drive_magnitude(y_norm);
    //    } else {
    //        // front motor
    //        // (might not have)
    //    }
    //}

    //pub fn drive(vec: DriveVector) {
        //// normalize vector probably
        //// compute desired output for each motor
        //// apply correct voltage/pwm
        
    //}
}

impl Tick for Drive {
    fn tick(&mut self, tick_count: u128) {
        self.rear_motor.tick(tick_count);
        self.left_motor.tick(tick_count);
        self.right_motor.tick(tick_count);
    }
}
