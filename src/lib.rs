use gpio_cdev::{Chip, EventRequestFlags, EventType, LineEventHandle, LineRequestFlags};
use std::os::unix::io::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::*;

pub const TIMEOUT_MILLISECS: u64 = 400;
pub const DEFAULT_NUM_OF_SLOTS: u32 = 20;
const NUM: u32 = 60_000;

#[derive(Debug, Clone)]
pub enum IrEncoderErrors {
    Init,
    Io,
    FdTimeout,
    NoMaxRpmSet,
    NoTimeElapsed,
    Busy
}

pub struct IrEncoder {
    latest_rpm: Arc<Mutex<Result<u32, IrEncoderErrors>>>,
    stop_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    max_rpm: Option<u32>,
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
            0 => Ok(false),
            _ => Ok(true),
        }
    }
}

fn worker_loop(
    mut events: LineEventHandle,
    fd: i32,
    num_of_slots: u32,
    latest_rpm: Arc<Mutex<Result<u32, IrEncoderErrors>>>,
    stop_flag: Arc<AtomicBool>,
) {
    let mut was_measured = false;
    let mut last_ts: u64 = 0;
    let effective_timeout = Duration::from_millis(TIMEOUT_MILLISECS);

    while !stop_flag.load(Ordering::Relaxed) {
        let result = compute_rpm(
            &mut events,
            fd,
            num_of_slots,
            &mut was_measured,
            &mut last_ts,
            effective_timeout,
        );

        if let Ok(mut latest) = latest_rpm.lock() {
            *latest = result;
        }
    }
}

fn compute_rpm(
    events: &mut LineEventHandle,
    fd: i32,
    num_of_slots: u32,
    was_measured: &mut bool,
    last_ts: &mut u64,
    timeout: Duration,
) -> Result<u32, IrEncoderErrors> {
    if !poll_with_timeout(fd, timeout).unwrap_or(false) {
        *was_measured = false;
        return Err(IrEncoderErrors::FdTimeout);
    }

    let mut t = Duration::from_millis(0);

    if let Some(Ok(event)) = events.next() {
        let ts = event.timestamp();
        if event.event_type() == EventType::RisingEdge {
            if *was_measured {
                t = Duration::from_nanos(ts - *last_ts);
                *was_measured = false;
            } else {
                *last_ts = ts;
                *was_measured = true;
            }
        }
    }

    if t.is_zero() || t.as_millis() as u32 <= 0u32 {
        return Err(IrEncoderErrors::NoTimeElapsed);
    }

    Ok(NUM / (t.as_millis() as u32 * num_of_slots))
}

impl IrEncoder {
    pub fn new(
        out_pin: u32,
        num_of_slots: Option<u32>,
        max_rpm: Option<u32>,
    ) -> Result<IrEncoder, IrEncoderErrors> {
        let mut chip = Chip::new("/dev/gpiochip4").map_err(|_| IrEncoderErrors::Init)?;
        let line = chip.get_line(out_pin).map_err(|_| IrEncoderErrors::Init)?;
        let events = line
            .events(
                LineRequestFlags::INPUT,
                EventRequestFlags::RISING_EDGE,
                "ir-encoder-output",
            )
            .map_err(|_| IrEncoderErrors::Init)?;
        let fd = events.as_raw_fd();

        let num_of_slots = num_of_slots.unwrap_or(DEFAULT_NUM_OF_SLOTS);
        let latest_rpm = Arc::new(Mutex::new(Err(IrEncoderErrors::NoTimeElapsed)));
        let stop_flag = Arc::new(AtomicBool::new(false));

        let rpm_clone = Arc::clone(&latest_rpm);
        let stop_clone = Arc::clone(&stop_flag);

        let worker = thread::spawn(move || {
            worker_loop(events, fd, num_of_slots, rpm_clone, stop_clone);
        });

        Ok(Self {
            latest_rpm,
            stop_flag,
            worker: Some(worker),
            max_rpm,
        })
    }

    pub fn get_rpm(&self) -> Result<u32, IrEncoderErrors> {
        self.latest_rpm.try_lock().map_err(|_| -> IrEncoderErrors {IrEncoderErrors::Busy})?.clone()
    }

    pub fn get_normalized_rpm(&self) -> Result<f32, IrEncoderErrors> {
        let rpm = self.get_rpm()? as f32;
        let max_rpm = match self.max_rpm {
            Some(rpm) => rpm as f32,
            None => return Err(IrEncoderErrors::NoMaxRpmSet),
        };
        Ok(rpm / max_rpm)
    }
}

impl Drop for IrEncoder {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
