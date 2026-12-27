use crate::{CancellationToken, ports};
use std::{
    io::{ErrorKind, Read, Write},
    sync::mpsc::{Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};

pub struct SerialMonitor(Box<dyn serialport::SerialPort>);

pub struct SerialMessage {
    pub data: Vec<u8>,
    pub reply: SyncSender<Result<(), String>>,
}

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

    pub fn run(
        mut self,
        cancel: &CancellationToken,
        messages: Receiver<SerialMessage>,
        mut on_text: impl FnMut(String),
    ) -> Result<(), String> {
        let baud_rate = self.0.baud_rate().map_err(|error| error.to_string())?;
        let write_chunk = (baud_rate / 200).clamp(1, 256) as usize;
        let mut outgoing = None;
        let mut buffer = [0; 4096];
        let mut pending = Vec::new();
        let mut text = String::new();
        let mut last_emit = Instant::now();
        let result = loop {
            if cancel.is_cancelled() {
                break Ok(());
            }
            if outgoing.is_none() {
                outgoing = messages.try_recv().ok().map(|message| (message, 0));
            }
            if let Err(error) = self.write_pending(&mut outgoing, write_chunk) {
                break Err(error);
            }
            let should_read = if outgoing.is_some() {
                match self.0.bytes_to_read() {
                    Ok(count) => count > 0,
                    Err(error) => break Err(format!("Cannot read serial port: {error}")),
                }
            } else {
                true
            };
            match if should_read {
                self.0.read(&mut buffer)
            } else {
                Ok(0)
            } {
                Ok(0) if should_read => thread::sleep(Duration::from_millis(10)),
                Ok(0) => {}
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

    fn write_pending(
        &mut self,
        outgoing: &mut Option<(SerialMessage, usize)>,
        chunk: usize,
    ) -> Result<(), String> {
        let Some((message, offset)) = outgoing.as_mut() else {
            return Ok(());
        };
        let end = (*offset + chunk).min(message.data.len());
        let result = if *offset == message.data.len() {
            Ok(0)
        } else {
            match self.0.write(&message.data[*offset..end]) {
                Ok(0) => Err("Cannot write serial port: no bytes were written".to_owned()),
                Ok(length) => Ok(length),
                Err(error) if error.kind() == ErrorKind::Interrupted => return Ok(()),
                Err(error) => Err(format!("Cannot write serial port: {error}")),
            }
        };
        match result {
            Ok(length) => {
                *offset += length;
                if *offset == message.data.len() {
                    let (message, _) = outgoing.take().unwrap();
                    let _ = message.reply.send(Ok(()));
                }
                Ok(())
            }
            Err(error) => {
                let (message, _) = outgoing.take().unwrap();
                let _ = message.reply.send(Err(error.clone()));
                Err(error)
            }
        }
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
