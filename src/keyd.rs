use evdev::{self, Device};
use std::{thread, time::Duration};

struct Keyd {
    device: Device,
}

impl Keyd {
    const DEVICE_VENDOR_ID: u16 = 0x0fac;
    const DEVICE_KBD_PRODUCT_ID: u16 = 0x0ade;

    pub fn open() -> Option<Self> {
        evdev::enumerate()
            .map(|(_, device)| device)
            .find(|device| {
                let id = device.input_id();
                id.vendor() == Self::DEVICE_VENDOR_ID && id.product() == Self::DEVICE_KBD_PRODUCT_ID
            })
            .map(|device| Self { device: device })
    }
    pub fn wait_for(polling_interval: Duration, max_polls: usize) -> Option<Self> {
        for _ in 0..max_polls {
            match Self::open() {
                Some(x) => return Some(x),
                None => thread::sleep(polling_interval),
            };
        }
        None
    }
    pub fn device(&self) -> &Device {
        &self.device
    }
}
