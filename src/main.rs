#![no_std]
#![no_main]

use core::panic::PanicInfo;

use embedded_hal::delay::DelayNs;


#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}


#[arduino_hal::entry]
fn start() -> ! {
    // Collect all of the the peripherals
    let dp = arduino_hal::Peripherals::take().unwrap();

    // Collect all of the pins
    let pins = arduino_hal::pins!(dp);

    pins.d9.into_output();

    // Allow the program to delay for a time.
    let mut delay = arduino_hal::Delay::new();
    
    let tc1 = dp.TC1;
    tc1.icr1.write(|w| w.bits(4999));
    tc1.tccr1a.write(|w| w.wgm1().bits(0b10).com1a().match_clear());
    tc1.tccr1b.write(|w| w.wgm1().bits(0b11).cs1().prescale_64());

    // let mut pin_d3 = pins.d3.into_output().into_pwm(&mut timer2);

    // pin_d3.enable();

    loop {
        for duty in 100..=700 {

            tc1.ocr1a.write(|w| w.bits(duty));

            delay.delay_ms(90);
        }
    }
}
