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
    let hidg_path = args.get(1).map_or("/dev/hidg0", String::as_str);

    eprintln!("waiting for hidg device at {}...", hidg_path);
    let mut hidg = Hidg::wait_for(hidg_path, HIDG_WAIT_INTERVAL, HIDG_WAIT_MAX_POLLS)?
        .ok_or(ProgramError::HidgNotFound(hidg_path.to_owned()))?;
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
    HidgNotFound(String),
}

impl Display for ProgramError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message: String = match self {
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
