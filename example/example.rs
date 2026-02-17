use std::time::Duration;

use ir_encoder_gpio_cdev::*;

fn main() -> Result<(), IrEncoderErrors> {
    let lmtr_encoder = IrEncoder::new(17, Some(20), None)?;
    let rmtr_encoder = IrEncoder::new(27, Some(20), None)?;

    loop {
        match lmtr_encoder.get_rpm() {
            Ok(rpm) => println!("L: {} rpm", rpm),
            Err(_) => ()
            // Err(e) => eprintln!("L err: {:?}", e),
        }

        match rmtr_encoder.get_rpm() {
            Ok(rpm) => println!("R: {} rpm", rpm),
            Err(_) => ()
            // Err(e) => eprintln!("R err: {:?}", e),
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
