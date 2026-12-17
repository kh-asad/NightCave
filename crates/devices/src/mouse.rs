//! Attack Shark R1 with 0x10xx firmware. Protocol facts from 4mrco/attack-shark-r1-rs,
//! HiTAF001/r1-control and redyabigboss/attack-shark-r1-linux (all MIT), checked against a
//! real mouse; see THIRD_PARTY_NOTICES.md.
//!
//! Settings live in four blocks: DPI (04), power (05), polling (06) and buttons (08). We keep
//! the blocks as they were read and edit single bytes in them, so anything we don't understand
//! goes back exactly as it came.
//!
//! Requests share the radio with the mouse's movement and can make the pointer stutter. So:
//! the battery comes from listening only, settings are read when someone asks to see them and
//! never on a timer, and a change sends just the block it's in.

use crate::bluetooth::{self, Connected};
use crate::{Fault, Result};
use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::thread::sleep;
use std::time::{Duration, Instant};

const VID: u16 = 0x1D57;
const PID_RECEIVER: [u16; 2] = [0xFA60, 0xFA65];
const PID_CABLE: u16 = 0xFA61;
const PAGE_CONFIG: u16 = 0x000B;
const PAGE_STATUS: u16 = 0x000A;
/// The same receiver ships with 17 other mice. This is the R1's code.
const MODEL_R1: u8 = 0x10;

const DPI: u8 = 0x04;
const POWER: u8 = 0x05;
const POLLING: u8 = 0x06;
const BUTTONS: u8 = 0x08;
const FIRMWARE: u8 = 0x0B;

// DPI block
const ANGLE_SNAP: usize = 3;
const RIPPLE: usize = 4;
const STAGE_MASK: usize = 5;
const HIGH_MASK: usize = 6; // stored twice
const STAGE_CODE: usize = 8;
const STAGE_MID: usize = 16;
const ACTIVE: usize = 24;
// Power block
const SLEEP: usize = 9;
const DEBOUNCE: usize = 10;

pub const MAX_STAGES: usize = 8;
/// Physical buttons in the order the UI shows them -> slot in the button table:
/// left, right, middle, front side, rear side, DPI.
const BUTTON_SLOTS: [usize; 6] = [0, 1, 2, 6, 7, 3];
const WHEEL_SLOTS: usize = 16; // up and down
const LEFT_CLICK: u8 = 0x02;
/// off; left, right, middle, back, forward, double click; DPI cycle, up, down;
/// previous, next, play/pause; mute, volume up, volume down
const ACTIONS: [u8; 16] =
    [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x0D, 0x0E, 0x0F, 0x16, 0x17, 0x18, 0x1A, 0x1B, 0x1C];

/// What the PAW3311 sensor calls each DPI: 50 to 10,000 in steps of 50. 10,100 to 12,000 in
/// steps of 100 follow in `MID`. Above that, entry n of this table stands for twice the DPI.
#[rustfmt::skip]
const LOW: [u8; 200] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0e, 0x0f, 0x10, 0x11, 0x12,
    0x13, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x22, 0x23, 0x24, 0x25,
    0x26, 0x27, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x36, 0x37, 0x38,
    0x39, 0x3a, 0x3b, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x4a, 0x4b,
    0x4c, 0x4d, 0x4e, 0x4f, 0x51, 0x52, 0x53, 0x54, 0x55, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5e,
    0x5f, 0x60, 0x61, 0x62, 0x63, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70,
    0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7f, 0x80, 0x81, 0x82, 0x83,
    0x84, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x93, 0x94, 0x95, 0x96,
    0x97, 0x98, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa7, 0xa8, 0xa9,
    0xaa, 0xab, 0xac, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xbb, 0xbc,
    0xbd, 0xbe, 0xbf, 0xc0, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xcf,
    0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdd, 0xde, 0xdf, 0xe0, 0xe1,
    0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xea, 0xeb,
];
#[rustfmt::skip]
const MID: [u8; 20] = [
    0x76, 0x77, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x86, 0x87, 0x88,
    0x89, 0x8a, 0x8b, 0x8d,
];

/// (code, mid flag, high flag), or None for a DPI the sensor doesn't have.
fn dpi_encode(dpi: u32) -> Option<(u8, bool, bool)> {
    match dpi {
        50..=10_000 if dpi % 50 == 0 => Some((LOW[dpi as usize / 50 - 1], false, false)),
        10_100..=12_000 if dpi % 100 == 0 => Some((MID[(dpi as usize - 10_100) / 100], true, false)),
        12_100..=18_000 if dpi % 100 == 0 => Some((LOW[dpi as usize / 100 - 1], false, true)),
        _ => None,
    }
}

fn dpi_decode(code: u8, mid: bool, high: bool) -> Option<u32> {
    if mid {
        return MID.iter().position(|&c| c == code).map(|i| 10_100 + 100 * i as u32);
    }
    let i = LOW.iter().position(|&c| c == code)? as u32 + 1;
    Some(i * if high { 100 } else { 50 })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub stages: Vec<u32>,
    /// Index into `stages`.
    pub active: usize,
    pub polling: u32,
    /// Idle time before sleep, in half minutes (1 to 60).
    pub sleep: u8,
    /// Milliseconds, even, 4 to 50.
    pub debounce: u8,
    pub angle_snap: bool,
    pub ripple: bool,
    pub buttons: [u8; 6],
    /// The light the mouse shows for each stage. Read only: changes here are ignored.
    pub stage_lights: Vec<[u8; 3]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Battery { percent: u8, charging: bool },
    Ack { ok: bool, report: u8 },
    /// The DPI button was pressed: the stage now in use, from 1.
    Stage(u8),
}

/// id, length, and where the 16-bit checksum over bytes 3.. sits
const BLOCKS: [(u8, usize, usize); 4] = [(DPI, 0x38, 50), (POWER, 0x0F, 11), (POLLING, 0x09, 0), (BUTTONS, 0x3B, 57)];

fn sum16(b: &[u8]) -> [u8; 2] {
    b.iter().map(|&x| x as u16).sum::<u16>().to_be_bytes()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    dpi: Vec<u8>,
    power: Vec<u8>,
    polling: Vec<u8>,
    buttons: Vec<u8>,
}

/// Header, checksum, and a value that can't be zero: an empty answer from the receiver has a
/// zero checksum that "matches", and must never pass for settings.
fn check(b: &[u8]) -> Result<()> {
    let (id, len, sum) = *BLOCKS.iter().find(|x| x.0 == b[0]).ok_or(Fault::Asleep)?;
    if b.len() != len || b[1] as usize != len || b[2] != 0x01 {
        return Err(Fault::Asleep);
    }
    let alive = match id {
        DPI => b[STAGE_MASK] != 0 && b[ACTIVE] != 0,
        POWER => b[DEBOUNCE] != 0,
        POLLING => [1, 2, 4, 8].contains(&b[3]) && b[4] == !b[3],
        _ => b[3] != 0,
    };
    if !alive {
        return Err(Fault::Asleep);
    }
    if id != POLLING && b[sum..sum + 2] != sum16(&b[3..sum]) {
        return Err(Fault::Failed("The mouse sent settings that don't add up.".into()));
    }
    Ok(())
}

fn seal(b: &mut [u8], at: usize) {
    let s = sum16(&b[3..at]);
    b[at..at + 2].copy_from_slice(&s);
}

impl Config {
    fn parse(blocks: [Vec<u8>; 4]) -> Result<Self> {
        for b in &blocks {
            check(b)?;
        }
        let [dpi, power, polling, buttons] = blocks;
        let c = Config { dpi, power, polling, buttons };
        let n = c.stage_count();
        // stages have to be the first n of 8, each with a DPI we can name
        if c.dpi[STAGE_MASK] as u16 != (1u16 << n) - 1 || (0..n).any(|i| c.stage(i).is_none()) {
            return Err(Fault::Failed("The mouse has DPI stages NightCave can't read.".into()));
        }
        Ok(c)
    }

    fn stage_count(&self) -> usize {
        self.dpi[STAGE_MASK].count_ones() as usize
    }
    fn stage(&self, i: usize) -> Option<u32> {
        let d = &self.dpi;
        dpi_decode(d[STAGE_CODE + i], d[STAGE_MID + i] != 0, d[HIGH_MASK] & (1 << i) != 0)
    }

    pub fn settings(&self) -> Settings {
        let n = self.stage_count();
        Settings {
            stages: (0..n).map(|i| self.stage(i).unwrap_or(800)).collect(),
            active: (self.dpi[ACTIVE] as usize - 1).min(n - 1),
            polling: 1000 / self.polling[3] as u32,
            sleep: self.power[SLEEP],
            debounce: self.power[DEBOUNCE].saturating_mul(2),
            angle_snap: self.dpi[ANGLE_SNAP] != 0,
            ripple: self.dpi[RIPPLE] != 0,
            buttons: BUTTON_SLOTS.map(|s| self.buttons[3 + 3 * s]),
            stage_lights: self.dpi[25..49].chunks(3).map(|c| [c[0], c[1], c[2]]).collect(),
        }
    }

    /// The same blocks with `s` applied. Fields that didn't change keep their original bytes.
    pub fn with(&self, s: &Settings) -> Result<Self> {
        let bad = |m: &str| Err(Fault::Invalid(m.into()));
        let old = self.settings();
        let mut c = self.clone();

        if s.stages.is_empty() || s.stages.len() > MAX_STAGES || s.active >= s.stages.len() {
            return bad("The mouse holds one to eight DPI stages.");
        }
        let d = &mut c.dpi;
        if s.stages != old.stages {
            let n = s.stages.len();
            d[STAGE_MASK] = ((1u16 << n) - 1) as u8;
            for i in 0..MAX_STAGES {
                if i < n && s.stages.get(i) == old.stages.get(i) {
                    continue;
                }
                let (code, mid, high) = match s.stages.get(i) {
                    None => (0, false, false),
                    Some(&v) => match dpi_encode(v) {
                        Some(e) => e,
                        None => return bad("DPI goes from 50 to 18,000."),
                    },
                };
                d[STAGE_CODE + i] = code;
                d[STAGE_MID + i] = mid as u8;
                for m in [HIGH_MASK, HIGH_MASK + 1] {
                    d[m] = d[m] & !(1 << i) | (high as u8) << i;
                }
            }
        }
        if s.active != old.active {
            d[ACTIVE] = s.active as u8 + 1;
        }
        if s.angle_snap != old.angle_snap {
            d[ANGLE_SNAP] = s.angle_snap as u8;
        }
        if s.ripple != old.ripple {
            d[RIPPLE] = s.ripple as u8;
        }
        if s.sleep != old.sleep {
            if !(1..=60).contains(&s.sleep) {
                return bad("Sleep goes from 30 seconds to 30 minutes.");
            }
            c.power[SLEEP] = s.sleep;
        }
        if s.debounce != old.debounce {
            if s.debounce % 2 != 0 || !(4..=50).contains(&s.debounce) {
                return bad("Debounce goes from 4 to 50 ms in steps of 2.");
            }
            c.power[DEBOUNCE] = s.debounce / 2;
        }
        if s.polling != old.polling {
            let code = match s.polling {
                1000 => 1,
                500 => 2,
                250 => 4,
                125 => 8,
                _ => return bad("Polling rate is 125, 250, 500 or 1000 Hz."),
            };
            c.polling[3] = code;
            c.polling[4] = !code;
        }
        if s.buttons != old.buttons {
            if !s.buttons.contains(&LEFT_CLICK) {
                return bad("One button has to stay left click.");
            }
            for (i, (&new, &was)) in s.buttons.iter().zip(&old.buttons).enumerate() {
                if new == was {
                    continue;
                }
                if !ACTIONS.contains(&new) {
                    return bad("Unknown button action.");
                }
                let o = 3 + 3 * BUTTON_SLOTS[i];
                c.buttons[o..o + 3].copy_from_slice(&[new, 0, 0]);
            }
        }
        seal(&mut c.dpi, 50);
        seal(&mut c.power, 11);
        seal(&mut c.buttons, 57);
        Ok(c)
    }

    /// Note a stage picked with the mouse's own DPI button, so the next write doesn't undo it.
    pub fn set_active(&mut self, stage: u8) {
        if (1..=self.stage_count() as u8).contains(&stage) {
            self.dpi[ACTIVE] = stage;
            seal(&mut self.dpi, 50);
        }
    }

    fn blocks(&self) -> [&Vec<u8>; 4] {
        [&self.dpi, &self.power, &self.polling, &self.buttons]
    }
}

/// The button block with the wheel's up and down entries exchanged.
fn wheel_swapped(b: &[u8]) -> Vec<u8> {
    let mut b = b.to_vec();
    let o = 3 + 3 * WHEEL_SLOTS;
    for i in 0..3 {
        b.swap(o + i, o + 3 + i);
    }
    b
}

fn parse_event(b: &[u8]) -> Option<(u8, Event)> {
    if b.len() < 5 || b[0] != 0x03 {
        return None;
    }
    let e = match (b[2], b[3]) {
        (0x40, 0x02) => Event::Battery { percent: 100, charging: true },
        (0x40, f) => Event::Battery { percent: b[4].min(10) * 10, charging: matches!(f, 0x03 | 0x80) },
        (0x50, code) => Event::Ack { ok: code == 0, report: b[4] },
        (0x10, stage @ 1..=8) => Event::Stage(stage),
        _ => return None,
    };
    Some((b[1], e))
}

pub struct Mouse {
    config: HidDevice,
    status: HidDevice,
    pub cable: bool,
    model: Option<u8>,
    firmware_ok: bool,
}

/// On the cable the mouse shows up by itself and its receiver goes quiet, so the cable wins.
pub fn on_cable(api: &HidApi) -> bool {
    api.device_list().any(|d| d.vendor_id() == VID && d.product_id() == PID_CABLE)
}

/// Look for the cable only, leaving the receiver alone.
pub fn plugged_in(api: &mut HidApi) -> bool {
    api.reset_devices().and_then(|_| api.add_devices(VID, PID_CABLE)).is_ok() && on_cable(api)
}

/// Whether it's connected over Bluetooth, and its battery level there. It has no settings channel
/// on Bluetooth, and goes by a borrowed USB ID, so the name is what tells it apart.
pub fn on_bluetooth() -> Option<Connected> {
    bluetooth::connected("R1mouse")
}

impl Mouse {
    /// Looks only at this mouse's own IDs, so other devices aren't disturbed.
    pub fn find(api: &mut HidApi) -> Result<Self> {
        api.reset_devices()?;
        for pid in PID_RECEIVER.into_iter().chain([PID_CABLE]) {
            api.add_devices(VID, pid)?;
        }
        Self::open(api)
    }

    pub fn open(api: &HidApi) -> Result<Self> {
        let cable = on_cable(api);
        let find = |page| {
            api.device_list().find(|d| {
                d.vendor_id() == VID
                    && d.usage_page() == page
                    && if cable { d.product_id() == PID_CABLE } else { PID_RECEIVER.contains(&d.product_id()) }
            })
        };
        let (Some(c), Some(s)) = (find(PAGE_CONFIG), find(PAGE_STATUS)) else {
            return Err(Fault::Absent);
        };
        Ok(Mouse {
            config: c.open_device(api)?,
            status: s.open_device(api)?,
            cable,
            model: cable.then_some(MODEL_R1),
            firmware_ok: false,
        })
    }

    /// The next status message, if one comes in time. Listening only.
    pub fn poll(&mut self, timeout: Duration) -> Result<Option<Event>> {
        let mut b = [0u8; 64];
        let n = self.status.read_timeout(&mut b, timeout.as_millis() as i32)?;
        Ok(parse_event(&b[..n]).map(|(model, e)| {
            self.model = Some(model);
            e
        }))
    }

    /// Nothing is sent until a status message has said this is an R1.
    fn require_r1(&mut self) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(3);
        while self.model.is_none() && Instant::now() < end {
            self.poll(Duration::from_millis(300))?;
        }
        match self.model {
            Some(MODEL_R1) => Ok(()),
            Some(m) => Err(Fault::Invalid(format!(
                "This receiver belongs to another mouse (model {m:02X}), so NightCave leaves it alone."
            ))),
            None => Err(Fault::Asleep),
        }
    }

    fn send(&self, data: &[u8]) -> std::result::Result<(), hidapi::HidError> {
        let mut b = [0u8; 64];
        b[..data.len()].copy_from_slice(data);
        self.config.send_feature_report(&b)
    }

    fn get(&self, id: u8) -> Result<Vec<u8>> {
        let mut b = vec![0u8; 64];
        b[0] = id;
        self.config.get_feature_report(&mut b)?;
        Ok(b)
    }

    /// Ask for a block, give the receiver time to fetch it, then collect it. A request can get
    /// lost on the radio, so it's repeated with a longer wait each time.
    fn read_block(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        self.require_r1()?;
        for wait in [300, 500, 500] {
            if self.send(&[0xA0, id, len as u8, 0, (id != FIRMWARE) as u8]).is_ok() {
                sleep(Duration::from_millis(wait));
                if self.get(0xA0)?[1] == 0x01 {
                    let mut b = self.get(id)?;
                    b.truncate(len);
                    if b[0] == id && b[1] as usize == len && (id == FIRMWARE || check(&b).is_ok()) {
                        return Ok(b);
                    }
                }
            }
            sleep(Duration::from_millis(60));
        }
        Err(Fault::Asleep)
    }

    pub fn read(&mut self) -> Result<Config> {
        if !self.firmware_ok {
            let f = self.read_block(FIRMWARE, 8)?;
            if f[2] != 0x10 {
                return Err(Fault::Invalid(format!(
                    "This R1 has firmware {:02X}{:02X}, which NightCave doesn't know yet.",
                    f[2], f[3]
                )));
            }
            self.firmware_ok = true;
        }
        let mut blocks: [Vec<u8>; 4] = Default::default();
        for (b, (id, len, _)) in blocks.iter_mut().zip(BLOCKS) {
            *b = self.read_block(id, len)?;
        }
        Config::parse(blocks)
    }

    fn write(&mut self, block: &[u8]) -> Result<()> {
        self.require_r1()?;
        for _ in 0..3 {
            while self.poll(Duration::from_millis(1))?.is_some() {}
            if self.send(block).is_err() {
                sleep(Duration::from_millis(100));
                continue;
            }
            let end = Instant::now() + Duration::from_millis(800);
            while Instant::now() < end {
                match self.poll(Duration::from_millis(200))? {
                    Some(Event::Ack { ok: true, report }) if report == block[0] => return Ok(()),
                    Some(Event::Ack { ok: false, report }) if report == block[0] => {
                        return Err(Fault::Failed("The mouse refused that value.".into()))
                    }
                    _ => {}
                }
            }
        }
        Err(Fault::Asleep)
    }

    /// Some R1s swap the two wheel entries when the button block is written, which would turn
    /// scrolling upside down. Read it back, and if that happened write it pre-swapped.
    fn write_buttons(&mut self, want: &[u8]) -> Result<()> {
        self.write(want)?;
        let (id, len, _) = BLOCKS[3];
        if self.read_block(id, len)? == wheel_swapped(want) && wheel_swapped(want) != want {
            self.write(&wheel_swapped(want))?;
        }
        if self.read_block(id, len)? != want {
            return Err(Fault::Failed("The mouse didn't keep the button change. Try again.".into()));
        }
        Ok(())
    }

    /// Apply settings on top of `now`, the last config read. Sends only the blocks that differ,
    /// and reads back only those.
    pub fn apply(&mut self, now: &Config, s: &Settings) -> Result<Config> {
        let next = now.with(s)?;
        let mut kept = next.clone();
        for (i, (id, len, _)) in BLOCKS.into_iter().enumerate() {
            let new = next.blocks()[i];
            if new == now.blocks()[i] {
                continue;
            }
            if id == BUTTONS {
                self.write_buttons(new)?;
                continue; // already read back
            }
            self.write(new)?;
            let b = self.read_block(id, len)?;
            match id {
                DPI => kept.dpi = b,
                POWER => kept.power = b,
                _ => kept.polling = b,
            }
        }
        if kept.settings() != *s {
            return Err(Fault::Failed("The mouse didn't keep the change. Try again.".into()));
        }
        Ok(kept)
    }

    /// Write every block back exactly as read. Used to check the write path safely.
    pub fn rewrite_unchanged(&mut self) -> Result<bool> {
        let before = self.read()?;
        for b in [&before.dpi, &before.power, &before.polling] {
            self.write(b)?;
        }
        self.write_buttons(&before.buttons)?;
        Ok(self.read()? == before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str, len: usize) -> Vec<u8> {
        let mut v: Vec<u8> = s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
        v.resize(len, 0);
        v
    }

    /// Read from a real R1.
    fn config() -> Config {
        Config::parse([
            hex("04 38 01 00 00 3f 20 20 12 25 38 4d 75 d3 00 00 00 00 00 00 00 00 00 00 02 ff 00 00 00 ff 00 \
                 00 00 ff ff ff 00 00 ff ff ff 00 ff ff 40 00 ff ff ff 02 0f ba", 56),
            hex("05 0f 01 00 03 e8 00 00 ff 01 02 01 ed", 15),
            hex("06 09 01 01 fe", 9),
            hex("08 3b 01 02 00 00 03 00 00 04 00 00 0d 00 00 3c 00 00 0f 00 00 06 00 00 05 00 00 01 00 00 01 \
                 00 00 01 00 00 01 00 00 01 00 00 01 00 00 01 00 00 01 00 00 09 00 00 0a 00 00 00 87", 59),
        ])
        .unwrap()
    }

    #[test]
    fn reads_a_real_mouse() {
        let s = config().settings();
        assert_eq!(s.stages, [800, 1600, 2400, 3300, 5000, 18000]);
        assert_eq!((s.active, s.polling, s.sleep, s.debounce), (1, 1000, 1, 4));
        assert_eq!(s.buttons, [2, 3, 4, 6, 5, 0x0D]);
    }

    #[test]
    fn an_empty_answer_is_never_taken_for_settings() {
        for (id, len, _) in BLOCKS {
            let mut b = vec![0u8; len];
            b[..3].copy_from_slice(&[id, len as u8, 1]);
            assert_eq!(check(&b), Err(Fault::Asleep), "{id:02x}");
        }
    }

    #[test]
    fn unchanged_settings_change_nothing() {
        let c = config();
        assert_eq!(c.with(&c.settings()).unwrap(), c);
    }

    #[test]
    fn each_change_touches_only_its_block() {
        let c = config();
        let mut s = c.settings();
        s.sleep = 20;
        let n = c.with(&s).unwrap();
        assert_eq!((&n.dpi, &n.polling, &n.buttons), (&c.dpi, &c.polling, &c.buttons));
        let diff: Vec<usize> = (0..15).filter(|&i| n.power[i] != c.power[i]).collect();
        assert_eq!(diff, [SLEEP, 11, 12]);
        let mut s = c.settings();
        s.polling = 500;
        assert_eq!(c.with(&s).unwrap().polling[3..5], [2, 0xFD]);
    }

    #[test]
    fn every_dpi_round_trips() {
        for dpi in (50..=10_000).step_by(50).chain((10_100..=18_000).step_by(100)) {
            let (c, m, h) = dpi_encode(dpi).unwrap();
            assert_eq!(dpi_decode(c, m, h), Some(dpi));
        }
        assert_eq!(dpi_encode(18_000), Some((0xD3, false, true))); // what the real mouse holds
        assert_eq!((dpi_encode(0), dpi_encode(10_050), dpi_encode(18_100)), (None, None, None));
    }

    #[test]
    fn stages_can_shrink_and_grow() {
        let c = config();
        let mut s = c.settings();
        s.stages = vec![400, 11_000];
        s.active = 1;
        let two = c.with(&s).unwrap();
        assert_eq!(two.settings(), s);
        s.stages.push(16_000);
        assert_eq!(two.with(&s).unwrap().settings(), s);
    }

    #[test]
    fn refuses_what_would_hurt() {
        let c = config();
        let refused = |f: &dyn Fn(&mut Settings)| {
            let mut s = c.settings();
            f(&mut s);
            c.with(&s).is_err()
        };
        assert!(refused(&|s| s.buttons[0] = 3)); // no left click left
        assert!(refused(&|s| s.buttons[3] = 0x77));
        assert!(refused(&|s| s.sleep = 0));
        assert!(refused(&|s| s.stages[0] = 20_000));
        assert!(refused(&|s| s.polling = 2000));
        assert!(refused(&|s| s.active = 6));
    }

    #[test]
    fn swapping_the_wheel_twice_is_nothing() {
        let b = config().buttons;
        assert_eq!(wheel_swapped(&b)[51..57], [0x0A, 0, 0, 0x09, 0, 0]);
        assert_eq!(wheel_swapped(&wheel_swapped(&b)), b);
    }

    #[test]
    fn status_messages() {
        let e = |b: &[u8]| parse_event(b).unwrap().1;
        assert_eq!(e(&[3, 0x10, 0x40, 1, 8]), Event::Battery { percent: 80, charging: false });
        assert_eq!(e(&[3, 0x10, 0x40, 3, 9]), Event::Battery { percent: 90, charging: true });
        assert_eq!(e(&[3, 0x10, 0x50, 0, 5]), Event::Ack { ok: true, report: 5 });
        assert_eq!(e(&[3, 0x10, 0x10, 2, 0]), Event::Stage(2));
    }
}
