use ir_encoder_gpio_cdev::*;

fn main() -> Result<(), IrEncoderErrors> {
    let mut lmtr_encoder = IrEncoder::new(17, Some(20), None)?;
    let mut rmtr_encoder = IrEncoder::new(27, Some(20), None)?;
    let mut lmtr_rpm: u32;
    let mut rmtr_rpm: u32;

    loop {
        lmtr_rpm = lmtr_encoder.get_rpm().or(Ok(0u32))?;
        rmtr_rpm = rmtr_encoder.get_rpm().or(Ok(0u32))?;

        if lmtr_rpm != 0 && rmtr_rpm != 0 {
            println!("Left motor rpm: {:?}", lmtr_rpm);
            println!("Right motor rpm: {:?}", rmtr_rpm);
        }
    };
}
