use gpio_cdev::{Chip, EventRequestFlags, EventType, Line, LineHandle, LineRequestFlags};
use std::{thread::sleep, time::*};
use std::os::unix::io::AsRawFd;

pub struct IrEncoder {
    out_pin: Line
}

pub enum IrEncoderErrors {
    Init,
    Io,
    FdTimeout
}

impl IrEncoder {
    pub fn new(&mut self, out_pin: u32) -> Result<IrEncoder, IrEncoderErrors> {
        let req_chip = Chip::new("/dev/gpiochip4");

        let mut chip = match req_chip.ok() {
            Some(chip) => chip,
            None => return Err(IrEncoderErrors::Init)
        };

        let output_line = match chip.get_line(out_pin).ok() {
            Some(line) => line,
            None => return Err(IrEncoderErrors::Init)
        };

        Ok(Self { out_pin: output_line })
    }
}
