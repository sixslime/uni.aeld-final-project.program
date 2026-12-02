use evdev::{self, Device};
use std::{thread, time::Duration};

const KEYD_VENDOR: u16 = 0x0fac;
const KEYD_KBD_PRODUCT: u16 = 0x0ade;

pub fn find_keyd() -> Option<Device> {
    evdev::enumerate().map(|(_, device)| device).find(|device| {
        let id = device.input_id();
        id.vendor() == KEYD_VENDOR && id.product() == KEYD_KBD_PRODUCT
    })
}

pub fn wait_for_keyd(polling_interval: Duration, max_polls: usize) -> Option<Device> {
    for _ in 0..max_polls {
        match find_keyd() {
            Some(device) => return Some(device),
            None => thread::sleep(polling_interval)
        };
    }
    None
}