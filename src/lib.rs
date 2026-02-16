use gpio_cdev::{Chip, EventRequestFlags, EventType, LineEventHandle, LineRequestFlags};
use std::{time::*, u32};
use std::os::unix::io::AsRawFd;

pub const TIMEOUT_MILLISECS: u64 = 40;
pub const DEFAULT_NUM_OF_SLOTS: u32 = 20;
const NUM: u32 = 60_000;

pub struct IrEncoder {
    events: LineEventHandle,
    fd: i32,
    num_of_slots: u32,
    was_measured: bool,
    /// Used by get_normalized_rpm()
    max_rpm: Option<u32>,
    last_ts: u64
}

#[derive(Debug)]
pub enum IrEncoderErrors {
    Init,
    Io,
    FdTimeout,
    NoMaxRpmSet,
    NoTimeElapsed
}

fn poll_with_timeout(fd: i32, timeout: Duration) -> Result<bool, IrEncoderErrors> {
    let mut pollfd = libc::pollfd {
        fd,
        events: libc::POLLIN | libc::POLLPRI,
        revents: 0,
    };

    let timeout_ms = timeout.as_millis().min(i32::MAX as u128) as i32;

    unsafe {
        match libc::poll(&mut pollfd, 1, timeout_ms) {
            -1 => Err(IrEncoderErrors::Io),
            0 => Ok(false),  // Timeout
            _ => Ok(true),   // Event available
        }
    }
}

impl IrEncoder {
    pub fn new(out_pin: u32, num_of_slots: Option<u32>, max_rpm: Option<u32>) -> Result<IrEncoder, IrEncoderErrors> {
        let mut chip = Chip::new("/dev/gpiochip4").map_err(|_| IrEncoderErrors::Init)?;

        let line = chip.get_line(out_pin).map_err(|_| IrEncoderErrors::Init)?;

        let events = line.events(
            LineRequestFlags::INPUT,
            EventRequestFlags::RISING_EDGE,
            "ir-encoder-output",
        ).map_err(|_| IrEncoderErrors::Init)?;

        let fd = events.as_raw_fd();

        Ok(Self {
            events,
            fd,
            num_of_slots: num_of_slots.unwrap_or(DEFAULT_NUM_OF_SLOTS),
            was_measured: false,
            max_rpm,
            last_ts: 0u64
        })
    }

    pub fn get_rpm(&mut self) -> Result<u32, IrEncoderErrors> {
        let mut t = Duration::from_millis(0);

        let effective_timeout = Duration::from_millis(TIMEOUT_MILLISECS);

        if !poll_with_timeout(self.fd, effective_timeout).unwrap_or_else(|_| -> bool {false}) {
            self.was_measured = false; // discard last delta
            return Err(IrEncoderErrors::Io)
        }

        if let Some(Ok(event)) = self.events.next() {
            let ts = event.timestamp();
            if event.event_type() == EventType::RisingEdge {
                if self.was_measured {
                    t = Duration::from_nanos(ts - self.last_ts);
                    self.was_measured = false;
                }
                else {
                    self.last_ts = ts;
                    self.was_measured = true;
                }
            }
        }

        if t.is_zero() || t.as_millis() as u32 <= 0u32 {
            return Err(IrEncoderErrors::NoTimeElapsed)
        }

        Ok(NUM/(t.as_millis() as u32 * self.num_of_slots))
    }

    pub fn get_normalized_rpm(&mut self) -> Result<f32, IrEncoderErrors> {
        let rpm = self.get_rpm()? as f32;
        let max_rpm = match self.max_rpm {
            Some(rpm) => rpm as f32,
            None => return Err(IrEncoderErrors::NoMaxRpmSet)
        };
        Ok(rpm/max_rpm)
    }
}
