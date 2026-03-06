use arduino_hal::simple_pwm::*;

const SERVO_CENTER: u8 = 23;
const SERVO_RIGHT: u8 = 15;
const SERVO_LEFT: u8 = 31;

/// We use a generic for the pin
pub struct ServoUnit {
    pub servo: Pin<PwmOutput<Timer2Pwm>, PD3>,
}

/// We implement embedded_hal::PwmPin for the struct ServoUnit,
/// with rotations as methods and not lost functions
impl ServoUnit {
    pub fn look_right(&mut self) {
        self.servo.set_duty(SERVO_RIGHT);
    }
    pub fn look_left(&mut self) {
        self.servo.set_duty(SERVO_LEFT);
    }
    pub fn look_front(&mut self) {
        self.servo.set_duty(SERVO_CENTER);
    }
}