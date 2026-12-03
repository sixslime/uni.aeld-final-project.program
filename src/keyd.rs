use evdev::{self, Device};
use std::{path::PathBuf, thread, time::Duration};

const KEYD_VENDOR: u16 = 0x0fac;
const KEYD_KBD_PRODUCT: u16 = 0x0ade;

pub fn find_keyd() -> Option<(PathBuf, Device)> {
    evdev::enumerate().find(|(_, device)| {
        let id = device.input_id();
        id.vendor() == KEYD_VENDOR && id.product() == KEYD_KBD_PRODUCT
    })
}

pub fn wait_for_keyd(polling_interval: Duration) -> (PathBuf, Device) {
    loop {
        match find_keyd() {
            Some(o) => return o,
            None => thread::sleep(polling_interval)
        };
    }
}