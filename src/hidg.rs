use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    thread,
    time::Duration,
};

use evdev::KeyCode;

pub struct Hidg {
    file: File,
    host_ok: bool,
}

impl Hidg {
    pub fn open(path: &str) -> io::Result<Self> {
        OpenOptions::new().read(true).write(true).open(path).map(|file| Self {
            file: file,
            host_ok: true
        })
    }
    pub fn wait_for(
        path: &str,
        poll_interval: Duration,
        max_polls: usize,
    ) -> io::Result<Option<Self>> {
        for _ in 0..max_polls {
            match Self::open(path) {
                Ok(opened) => return Ok(Some(opened)),
                Err(e) => match e.kind() {
                    io::ErrorKind::NotFound => thread::sleep(poll_interval),
                    _ => return Err(e),
                },
            }
        }
        Ok(None)
    }
}
