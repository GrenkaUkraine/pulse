use crate::{CancellationToken, ports};
use std::{
    io::{ErrorKind, Read},
    thread,
    time::{Duration, Instant},
};

pub struct SerialMonitor(Box<dyn serialport::SerialPort>);

impl SerialMonitor {
    pub fn open(port: &str, baud_rate: u32) -> Result<Self, String> {
        if baud_rate == 0 {
            return Err("Serial baud rate must be greater than zero".to_owned());
        }
        ports::validate(port)?;
        serialport::new(port, baud_rate)
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None)
            .timeout(Duration::from_millis(100))
            .dtr_on_open(true)
            .open()
            .map(Self)
            .map_err(|error| format!("Cannot open serial port {port}: {error}"))
    }

    pub fn read(
        mut self,
        cancel: &CancellationToken,
        mut on_text: impl FnMut(String),
    ) -> Result<(), String> {
        let mut buffer = [0; 4096];
        let mut pending = Vec::new();
        let mut text = String::new();
        let mut last_emit = Instant::now();
        let result = loop {
            if cancel.is_cancelled() {
                break Ok(());
            }
            match self.0.read(&mut buffer) {
                Ok(0) => thread::sleep(Duration::from_millis(10)),
                Ok(length) => {
                    pending.extend_from_slice(&buffer[..length]);
                    text.push_str(&decode(&mut pending));
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
                    ) => {}
                Err(error) => break Err(format!("Cannot read serial port: {error}")),
            }
            if !text.is_empty()
                && (last_emit.elapsed() >= Duration::from_millis(50) || text.len() >= 8192)
            {
                on_text(std::mem::take(&mut text));
                last_emit = Instant::now();
            }
        };
        text.push_str(&String::from_utf8_lossy(&pending));
        if !text.is_empty() {
            on_text(text);
        }
        result
    }
}

fn decode(pending: &mut Vec<u8>) -> String {
    let mut text = String::new();
    let mut consumed = 0;
    while consumed < pending.len() {
        match std::str::from_utf8(&pending[consumed..]) {
            Ok(value) => {
                text.push_str(value);
                consumed = pending.len();
            }
            Err(error) => {
                let end = consumed + error.valid_up_to();
                text.push_str(
                    std::str::from_utf8(&pending[consumed..end]).expect("valid UTF-8 prefix"),
                );
                consumed = end;
                let Some(length) = error.error_len() else {
                    break;
                };
                text.push('\u{fffd}');
                consumed += length;
            }
        }
    }
    pending.drain(..consumed);
    text
}
