use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    thread,
    time::Duration,
};

type KeyState = ();

pub struct Hidg {
    file: File,
    host_ok: bool,
}

fn test() {
}