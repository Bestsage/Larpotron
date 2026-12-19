use embassy_stm32::gpio::Output;
use embassy_time::{Duration, Instant};

const CONTINUITY_MAX_RAW: u16 = 200;
const PULSE_MS: u64 = 50;
const CHECK_MS: u64 = 2;

#[derive(defmt::Format)]
pub enum PyroError {
    NotArmed,
    NoContinuity,
    AlreadyActive,
}

pub enum OutputMode {
    TimedPulse { duration_ms: u64 },
    SmartPyro { max_duration_ms: u64 },
    PowerSwitch,
}

#[derive(Copy, Clone)]
enum PyroState {
    Disarmed,
    Armed,
    Firing { pulse_until: Instant, max_until: Instant },
    Checking { check_until: Instant, max_until: Instant },
    On,
}
pub struct PyroChannel<'d>{
    fire: Output<'d>,
    state: PyroState,
    mode: OutputMode,
    last_raw : u16,
}
impl<'d> PyroChannel<'d> {
    pub fn new(mut fire: Output<'d>, mode: OutputMode) -> Self {
        fire.set_low();
        let state = PyroState::Disarmed;
        let last_raw = CONTINUITY_MAX_RAW;
        Self { mode, state, fire, last_raw }
    }
    pub fn arm(&mut self) {
        if matches!(self.state, PyroState::Disarmed) { self.state = PyroState::Armed; }
    }

    pub fn disarm(&mut self) {
        self.fire.set_low();
        self.state = PyroState::Disarmed
    }

    pub fn fire(&mut self) -> Result<(), PyroError> {
        let now = Instant::now();
        match self.state {
            PyroState::Disarmed => return Err(PyroError::NotArmed),
            PyroState::Armed => {
                self.fire.set_high()
            },
            _ => return Err(PyroError::AlreadyActive),
        };
        match self.mode {
            OutputMode::TimedPulse { duration_ms } => {
                let end = now + Duration::from_millis(duration_ms);
                self.fire.set_high();
                self.state = PyroState::Firing {
                    pulse_until: end,
                    max_until: end
                };
            }
            OutputMode::SmartPyro { max_duration_ms } => {
                self.fire.set_high();
                self.state = PyroState::Firing {
                    pulse_until: now + Duration::from_millis(PULSE_MS),
                    max_until: now + Duration::from_millis(max_duration_ms)
                };
            }
            OutputMode::PowerSwitch => {
                self.fire.set_high();
                self.state = PyroState::On;
            }
        }
        Ok(())
    }
    pub fn has_continuity(&self) -> bool { self.last_raw < CONTINUITY_MAX_RAW }
    pub fn update(&mut self, raw: u16) {
        self.last_raw = raw;
        let now = Instant::now();
        match self.state {
            PyroState::Disarmed | PyroState::Armed | PyroState::On => {},
            PyroState::Firing { pulse_until, max_until } => {
                if now >= pulse_until {
                    self.fire.set_low();
                    if matches!(self.mode, OutputMode::SmartPyro { .. }) && now < max_until {
                        self.state = PyroState::Checking {
                            check_until: now + Duration::from_millis(CHECK_MS),
                            max_until,
                        };
                    } else {
                        self.state = PyroState::Armed;
                    }
                } else {
                    self.state = PyroState::Armed
                }
            }
            PyroState::Checking { check_until, max_until } => {
                if now >= check_until {
                    if !self.has_continuity() || now >= max_until {
                        self.state = PyroState::Armed
                    } else {
                        self.fire.set_high();
                        self.state = PyroState::Firing {
                            pulse_until: now + Duration::from_millis(PULSE_MS),
                            max_until
                        }
                    }
                }
            }
        }
    }
    pub fn voltage(&self) -> f32 { raw_to_volts(self.last_raw) }
}
pub fn raw_to_volts(raw: u16) -> f32 {
    (raw as f32 / 4095.0) * 3.3 * 5.7
}
