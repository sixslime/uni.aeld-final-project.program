use remapper_bridge::hidg::Hidg;
use remapper_bridge::keyd::wait_for_keyd;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Display;
use std::time::Duration;
use std::{env, thread};

const KEYD_WAIT_INTERVAL: Duration = Duration::from_millis(250);
const HIDG_WAIT_INTERVAL: Duration = Duration::from_millis(250);
const DEVICE_RETRY_DELAY: Duration = Duration::from_millis(250);
const HIDG_WAIT_MAX_POLLS: usize = 100;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        return Err(Box::new(ProgramError::IncorrectUsage));
    }
    let hidg_path = &args[1];

    eprintln!("waiting for hidg device at {}...", hidg_path);
    let mut hidg = Hidg::wait_for(hidg_path, HIDG_WAIT_INTERVAL, HIDG_WAIT_MAX_POLLS)?
        .ok_or(ProgramError::HidgNotFound(hidg_path.clone()))?;
    eprintln!("found hidg device at {hidg_path}");

    loop {
        eprintln!("waiting for keyd virtual keyboard...");
        let (keyd_path, mut keyd_device) = wait_for_keyd(KEYD_WAIT_INTERVAL);
        eprintln!(
            "found keyd virtual keyboard at {}",
            keyd_path
                .into_string()
                .unwrap_or("<NON UNICODE PATH>".to_owned())
        );
        let Err(e) = hidg.forward_device_until_unavailable(&mut keyd_device);
        eprintln!("lost keyd device: {}", e);
        hidg.send_keys(&BTreeSet::new());
        thread::sleep(DEVICE_RETRY_DELAY);
    }
}

#[derive(Debug)]
enum ProgramError {
    IncorrectUsage,
    HidgNotFound(String),
}

impl Display for ProgramError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message: String = match self {
            Self::IncorrectUsage => "Incorrect usage. Args: <hidg device path>".to_owned(),
            Self::HidgNotFound(path) => format!(
                "hidg device {} not found after {}ms",
                path,
                HIDG_WAIT_INTERVAL.as_millis() * (HIDG_WAIT_MAX_POLLS as u128)
            ),
        };
        write!(f, "{}", message)
    }
}

impl Error for ProgramError {}
