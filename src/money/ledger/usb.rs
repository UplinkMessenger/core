//! Desktop Ledger USB. Only the Ethereum app interface is opened and only
//! after an explicit user action. No serial, pairing secret or key is kept.
use super::{Fault, Reply, Transport};
use hidapi::{HidApi, HidDevice};
use std::sync::Mutex;
use std::time::{Duration, Instant};

static IN_USE: Mutex<()> = Mutex::new(());
const CHANNEL: [u8; 2] = [1, 1];
const TAG: u8 = 5;
const MAX_REPLY: usize = 512;

pub(super) fn using<T>(run: impl FnOnce(&mut dyn Transport) -> Reply<T>) -> Reply<T> {
    let _guard = IN_USE.try_lock().map_err(|_| Fault::Busy)?;
    let api = HidApi::new().map_err(|_| Fault::Access)?;
    let mut devices = api.device_list().filter(|d| d.vendor_id() == 0x2c97 && d.usage_page() == 0xffa0);
    let only = devices.next().ok_or(Fault::Missing)?;
    if devices.next().is_some() {
        return Err(Fault::Multiple);
    }
    let mut device = only.open_device(&api).map_err(|_| Fault::Access)?;
    run(&mut device)
}

fn frames(command: &[u8]) -> Reply<Vec<[u8; 65]>> {
    let length = u16::try_from(command.len()).map_err(|_| Fault::Invalid)?;
    let body = [&length.to_be_bytes()[..], command].concat();
    Ok(body
        .chunks(59)
        .enumerate()
        .map(|(i, part)| {
            // Report ID 0 is only used when writing.
            let mut frame = [0; 65];
            frame[1..3].copy_from_slice(&CHANNEL);
            frame[3] = TAG;
            frame[4..6].copy_from_slice(&(i as u16).to_be_bytes());
            frame[6..6 + part.len()].copy_from_slice(part);
            frame
        })
        .collect())
}

fn receive(mut read: impl FnMut(&mut [u8; 64]) -> Reply<usize>) -> Reply<Vec<u8>> {
    let mut answer = Vec::new();
    let mut length = 0;
    for i in 0u16..10 {
        let mut report = [0u8; 64];
        let n = read(&mut report)?;
        let header = if i == 0 { 7 } else { 5 };
        if n <= header || n > 64 || report[..2] != CHANNEL || report[2] != TAG || report[3..5] != i.to_be_bytes() {
            return Err(Fault::Invalid);
        }
        if i == 0 {
            length = usize::from(u16::from_be_bytes([report[5], report[6]]));
            if !(2..=MAX_REPLY).contains(&length) {
                return Err(Fault::Invalid);
            }
        }
        answer.extend_from_slice(&report[header..n.min(header + length - answer.len())]);
        if answer.len() == length {
            return Ok(answer);
        }
    }
    Err(Fault::Invalid)
}

impl Transport for HidDevice {
    fn exchange(&mut self, command: &[u8]) -> Reply<Vec<u8>> {
        for frame in frames(command)? {
            if self.write(&frame).map_err(|_| Fault::Disconnected)? != frame.len() {
                return Err(Fault::Disconnected);
            }
        }
        let start = Instant::now();
        receive(|report| {
            let left = Duration::from_secs(90).saturating_sub(start.elapsed());
            match self.read_timeout(report, left.as_millis() as i32) {
                Ok(0) => Err(Fault::Timeout),
                Ok(n) => Ok(n),
                Err(_) => Err(Fault::Disconnected),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hid_checks_the_channel_order_length_and_final_padding() {
        let bytes: Vec<_> = (0..=255).collect();
        let packets = frames(&bytes).unwrap();
        assert_eq!(packets[0][..8], [0, 1, 1, 5, 0, 0, 1, 0]);
        let read = |frames: Vec<[u8; 65]>| {
            let mut iter = frames.into_iter();
            receive(|dst| {
                dst.copy_from_slice(&iter.next().ok_or(Fault::Disconnected)?[1..]);
                Ok(64)
            })
        };
        assert_eq!(read(packets.clone()), Ok(bytes));
        for (i, offset) in [(0, 1), (1, 3), (2, 5), (0, 6)] {
            let mut wrong = packets.clone();
            wrong[i][offset] = 9;
            assert_eq!(read(wrong), Err(Fault::Invalid));
        }
        assert_eq!(read(packets[..2].to_vec()), Err(Fault::Disconnected));
        assert_eq!(receive(|_| Ok(3)), Err(Fault::Invalid));
    }
}
