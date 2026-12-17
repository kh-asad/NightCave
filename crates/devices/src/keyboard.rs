//! AULA F75 over its 2.4 GHz receiver or its cable. Protocol facts from whiskey00/lumen75, aula-f75-hub and
//! dellabeneta/Battray (all MIT), see THIRD_PARTY_NOTICES.md.
//!
//! 20-byte packets: 13, command, packet count, packet index, (sub << 4 | length), 14 data
//! bytes, checksum. A read command is the write command with bit 0x40 set.
//!
//! On the cable the same tables travel in 520-byte feature reports: 06, command, 0, 0, 1, 0,
//! length (little endian), data. Nothing is acknowledged, so every write is read back.
//!
//! The light block isn't quite the same on both (byte 14 says which one is live). Writing the
//! cable's version over the radio has stopped an F75 from typing until it was reflashed, so a
//! block is only ever changed on the connection it was just read from. `Light` has no public
//! way in for that reason.

use crate::bluetooth::{self, Connected};
use crate::{sum8, Fault, Result};
use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

const VID: u16 = 0x3554;
const PID_RECEIVER: u16 = 0xFA09;
const CABLE: (u16, u16) = (0x258A, 0x010C);
const PAGE_CABLE: u16 = 0xFF00;
// Over Bluetooth: the receiver's channel and packets, but many of them get lost. Good enough to
// read, since a read can be repeated. Nothing is ever written there.
const PID_BLUETOOTH: u16 = 0xFA07;
const BLUETOOTH_NAME: &str = "AULA-F75";
const PAGE: u16 = 0xFF02;

const REPORT: u8 = 0x13;
const READ: u8 = 0x40;
const CMD_COLORS: u8 = 0x02;
const CMD_LIGHT: u8 = 0x04;
const CMD_PALETTE: u8 = 0x09;
const CMD_PROFILE: u8 = 0x0A;

// The same tables on the cable: (read, write, length to ask for). Other commands there return
// or write firmware, so never try one on a guess.
const CABLE_LIGHT: (u8, u8, usize) = (0x84, 0x04, LIGHT_LEN);
const CABLE_COLORS: (u8, u8, usize) = (0x86, 0x06, KEYS * 3);
const CABLE_PALETTE: (u8, u8, usize) = (0x8A, 0x0A, 512);
const CABLE_REPORT: usize = 520;
// Other AULA keyboards (F87, F108, H108) use the same USB IDs with other layouts. This asks for
// the model, and only the original F75's answer lets anything else happen.
const CABLE_MODEL: [u8; 8] = [6, 0x82, 1, 0, 1, 0, 6, 0];
const F75: [u8; 6] = [3, 0, 0, 0, 0, 0xCD];

const KEYS: usize = 126;
const LIGHT_LEN: usize = 128;
/// 23 palettes of 7 colours (palette n belongs to effect n), then 7 bytes of unknown meaning.
const PALETTE_LEN: usize = 490;
const PALETTES: usize = 23;

// Offsets in the light block.
const EFFECT: usize = 10;
const WIN_LOCK: usize = 15;
const SIDE: usize = 18;
const SLEEP: usize = 24; // 30 s units, 0 = never
const KNOB: usize = 26;
const SLOTS: usize = 58; // two bytes per effect

/// The effects the firmware answers to. 32 shows the per-key colours.
const EFFECTS: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 15, 16, 17, 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    /// 0 to 9
    pub brightness: u8,
    /// 0 to 4
    pub speed: u8,
    /// 0 to 6 from the palette, 7 = many colours
    pub color: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub effect: u8,
    /// One per effect number, 1 to 34.
    pub slots: Vec<Slot>,
    /// 0 off, 1 fill, 2 breathing, 3 static
    pub side: u8,
    /// Half minutes, 0 = never
    pub sleep: u8,
    pub win_lock: bool,
    /// 0 media, 1 lighting
    pub knob: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Light([u8; LIGHT_LEN]);

impl Light {
    fn parse(b: &[u8]) -> Result<Self> {
        match <[u8; LIGHT_LEN]>::try_from(b) {
            Ok(a) if a[126..] == [0x5A, 0xA5] => Ok(Light(a)),
            _ => Err(Fault::Failed("The keyboard sent settings that don't add up.".into())),
        }
    }

    pub fn settings(&self) -> Settings {
        let b = &self.0;
        Settings {
            effect: b[EFFECT],
            slots: (0..34)
                .map(|i| {
                    let (v, sc) = (b[SLOTS + 2 * i], b[SLOTS + 2 * i + 1]);
                    Slot { brightness: v, speed: sc >> 4, color: sc & 0x0F }
                })
                .collect(),
            side: b[SIDE],
            sleep: b[SLEEP],
            win_lock: b[WIN_LOCK] != 0,
            knob: b[KNOB],
        }
    }

    /// The same block with `s` applied. Unchanged fields keep their original bytes.
    pub fn with(&self, s: &Settings) -> Result<Self> {
        let old = self.settings();
        let in_range = s.slots.len() == old.slots.len()
            && (s.effect == old.effect || EFFECTS.contains(&s.effect))
            && (s.side == old.side || s.side <= 3)
            && (s.sleep == old.sleep || s.sleep <= 40)
            && (s.knob == old.knob || s.knob <= 1)
            && s.slots
                .iter()
                .zip(&old.slots)
                .all(|(n, o)| n == o || (n.brightness <= 9 && n.speed <= 4 && n.color <= 7));
        if !in_range {
            return Err(Fault::Invalid("The keyboard can't hold that value.".into()));
        }
        let mut l = self.clone();
        let b = &mut l.0;
        b[EFFECT] = s.effect;
        b[SIDE] = s.side;
        b[SLEEP] = s.sleep;
        b[KNOB] = s.knob;
        if s.win_lock != old.win_lock {
            b[WIN_LOCK] = s.win_lock as u8;
        }
        for (i, n) in s.slots.iter().enumerate() {
            b[SLOTS + 2 * i] = n.brightness;
            b[SLOTS + 2 * i + 1] = n.speed << 4 | n.color;
        }
        Ok(l)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

pub type Rgb = [u8; 3];

const STANDARD: [Rgb; 7] =
    [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [255, 0, 255], [0, 255, 255], [255, 255, 255]];

/// The colours each effect can use, as stored on the keyboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette(Vec<u8>);

impl Palette {
    fn parse(b: Vec<u8>) -> Result<Self> {
        if b.len() != PALETTE_LEN {
            return Err(Fault::Failed("Unexpected palette size.".into()));
        }
        Ok(Palette(b))
    }

    /// Seven colours per effect, by effect number from 0.
    pub fn colors(&self) -> Vec<[Rgb; 7]> {
        let c = |i: usize| [self.0[i], self.0[i + 1], self.0[i + 2]];
        (0..PALETTES).map(|p| std::array::from_fn(|n| c((p * 7 + n) * 3))).collect()
    }

    /// The same table with these colours; the bytes after them stay as they were read.
    pub fn with(&self, colors: &[[Rgb; 7]]) -> Result<Self> {
        if colors.len() != PALETTES {
            return Err(Fault::Invalid("Unexpected number of palettes.".into()));
        }
        let mut p = self.clone();
        for (to, from) in p.0.chunks_exact_mut(3).zip(colors.iter().flatten()) {
            to.copy_from_slice(from);
        }
        Ok(p)
    }

    /// Some keyboards have nothing but black stored for an effect, so choosing a colour for it
    /// leaves the board dark. If `s` is about to show such a colour, the palette with the
    /// standard seven in that effect's place.
    pub fn unblank(&self, s: &Settings) -> Option<Self> {
        let e = s.effect as usize;
        let color = s.slots.get(e.checked_sub(1)?)?.color as usize;
        let mut all = self.colors();
        if color >= 7 || *all.get(e)? != [[0; 3]; 7] {
            return None;
        }
        all[e] = STANDARD;
        self.with(&all).ok()
    }
}

/// The colour table is stored as all reds, then all greens, then all blues.
fn colors_parse(b: &[u8]) -> Result<Vec<Rgb>> {
    if b.len() != KEYS * 3 {
        return Err(Fault::Failed("Unexpected colour table size.".into()));
    }
    Ok((0..KEYS).map(|i| [b[i], b[KEYS + i], b[2 * KEYS + i]]).collect())
}

fn colors_bytes(c: &[Rgb]) -> Vec<u8> {
    (0..3).flat_map(|ch| c.iter().map(move |k| k[ch])).collect()
}

fn packets(cmd: u8, data: &[u8]) -> Vec<[u8; 20]> {
    let total = data.len().div_ceil(14).max(1);
    (0..total)
        .map(|i| {
            let part = &data[(i * 14).min(data.len())..((i + 1) * 14).min(data.len())];
            let mut p = [0u8; 20];
            p[..5].copy_from_slice(&[REPORT, cmd, total as u8, i as u8, part.len() as u8]);
            p[5..5 + part.len()].copy_from_slice(part);
            p[19] = sum8(&p[..19]);
            p
        })
        .collect()
}

/// While it answers us the keyboard can drop a key-up, which leaves that key repeating. So we
/// only talk to it when no key is down. This checks "is anything held", never which key.
fn wait_keys_up() -> Result<()> {
    let end = Instant::now() + Duration::from_secs(5);
    let mut quiet = Instant::now();
    loop {
        let held = (0x08..0xFF)
            .filter(|k| ![0xE5, 0xE7].contains(k))
            .any(|k| unsafe { GetAsyncKeyState(k) } as u16 & 0x8000 != 0);
        if held {
            quiet = Instant::now();
        }
        if quiet.elapsed() >= Duration::from_millis(300) {
            return Ok(());
        }
        if Instant::now() > end {
            return Err(Fault::Failed("Waiting for a pause in typing. Try again.".into()));
        }
        sleep(Duration::from_millis(15));
    }
}

/// What the keyboard says without being asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    /// Sent every 24 seconds or so while the cable charges it.
    Battery { percent: u8, cable: bool },
    /// The cable was just plugged in or pulled out.
    CableMoved,
}

fn parse_news(p: &[u8; 20]) -> Option<News> {
    match (p[1], p[4], p[5]) {
        (0x0A, 0x04, 0x05) if p[6] <= 100 => Some(News::Battery { percent: p[6], cable: p[7] & 0x10 != 0 }),
        (0x0A, 0x04, 0x02) => Some(News::CableMoved),
        _ => None,
    }
}

pub struct Keyboard {
    dev: HidDevice,
    pub cable: bool,
    pub bluetooth: bool,
    /// Said over the cable that it's an F75.
    checked: bool,
    last_write: Option<Instant>,
}

/// Whether it's there on the cable. While it is, the radio is off.
pub fn plugged_in(api: &mut HidApi) -> bool {
    api.reset_devices().and_then(|_| api.add_devices(CABLE.0, CABLE.1)).is_ok()
        && api.device_list().any(|d| (d.vendor_id(), d.product_id()) == CABLE)
}

/// Whether it's connected over Bluetooth, and its battery level there.
pub fn on_bluetooth() -> Option<Connected> {
    bluetooth::connected(BLUETOOTH_NAME)
}

fn cable_report(cmd: u8, len: usize, data: &[u8]) -> [u8; CABLE_REPORT] {
    let mut b = [0u8; CABLE_REPORT];
    b[..8].copy_from_slice(&[6, cmd, 0, 0, 1, 0, len as u8, (len >> 8) as u8]);
    b[8..8 + data.len()].copy_from_slice(data);
    b
}

/// The model a keyboard gives, if this is an answer to that question.
fn cable_model(r: &[u8]) -> Option<[u8; 6]> {
    if r.get(..8)? != CABLE_MODEL {
        return None;
    }
    r.get(8..14)?.try_into().ok()
}

/// The light block and the palette page end in a mark; a busy keyboard can answer without it.
fn cable_reply(r: &[u8], cmd: u8, len: usize) -> Option<Vec<u8>> {
    let d = (r[0] == 6 && r[1] == cmd && r[2] == 0).then(|| r[8..8 + len].to_vec())?;
    let mark = match len {
        LIGHT_LEN => 126,
        512 => 506,
        _ => return Some(d),
    };
    (d[mark..mark + 2] == [0x5A, 0xA5]).then_some(d)
}

impl Keyboard {
    /// Looks only at this keyboard's own IDs, so other devices aren't disturbed.
    pub fn find(api: &mut HidApi) -> Result<Self> {
        api.reset_devices()?;
        api.add_devices(VID, PID_RECEIVER)?;
        api.add_devices(VID, PID_BLUETOOTH)?;
        api.add_devices(CABLE.0, CABLE.1)?;
        Self::open(api)
    }

    pub fn open(api: &HidApi) -> Result<Self> {
        // Of the cable's three vendor channels, the one that carries report 6.
        let cable = api
            .device_list()
            .filter(|d| (d.vendor_id(), d.product_id()) == CABLE && d.usage_page() == PAGE_CABLE)
            .filter_map(|d| d.open_device(api).ok())
            .find(|h| {
                let mut b = [0u8; 4096];
                let n = h.get_report_descriptor(&mut b).unwrap_or(0);
                b[..n].windows(2).any(|w| w == [0x85, 0x06])
            });
        if let Some(dev) = cable {
            return Ok(Keyboard { dev, cable: true, bluetooth: false, checked: false, last_write: None });
        }
        let radio = |pid| {
            api.device_list().find(|d| d.vendor_id() == VID && d.product_id() == pid && d.usage_page() == PAGE)
        };
        // The receiver can be plugged in while the keyboard is on Bluetooth, and Windows keeps
        // listing a Bluetooth keyboard that has gone.
        if let (Some(_), Some(d)) = (on_bluetooth(), radio(PID_BLUETOOTH)) {
            return Ok(Keyboard { dev: d.open_device(api)?, cable: false, bluetooth: true, checked: false, last_write: None });
        }
        let d = radio(PID_RECEIVER).ok_or(Fault::Absent)?;
        Ok(Keyboard { dev: d.open_device(api)?, cable: false, bluetooth: false, checked: false, last_write: None })
    }

    fn recv(&self, ms: i32) -> Result<Option<[u8; 20]>> {
        let mut b = [0u8; 64];
        let n = self.dev.read_timeout(&mut b, ms)?;
        let p: [u8; 20] = b[..20].try_into().unwrap();
        Ok((n >= 20 && p[0] == REPORT && sum8(&p[..19]) == p[19]).then_some(p))
    }

    fn drain(&self) -> Result<()> {
        let mut b = [0u8; 64];
        while self.dev.read_timeout(&mut b, 5)? > 0 {}
        Ok(())
    }

    /// The keyboard is busy saving right after a write.
    fn settle(&self) {
        if let Some(t) = self.last_write {
            sleep(Duration::from_millis(500).saturating_sub(t.elapsed()));
        }
    }

    fn read(&mut self, cmd: u8) -> Result<Vec<u8>> {
        self.settle();
        let mut parts: BTreeMap<u8, Vec<u8>> = BTreeMap::new();
        // Over Bluetooth about every other packet goes missing, so it takes more rounds to collect
        // them all. The uneven pause keeps it from being the same ones each time.
        for round in 0..if self.bluetooth { 15 } else { 4 } {
            wait_keys_up()?;
            self.drain()?;
            if self.bluetooth {
                sleep(Duration::from_millis(round * 17 % 50));
            }
            self.dev.write(&packets(cmd | READ, &[])[0])?;
            let end = Instant::now() + Duration::from_millis(900);
            while Instant::now() < end {
                let Some(p) = self.recv(250)? else {
                    if parts.is_empty() {
                        continue;
                    }
                    break;
                };
                if p[1] != cmd | READ {
                    continue;
                }
                if p[2] & 0x80 != 0 {
                    return Err(Fault::Failed("The keyboard refused the request.".into()));
                }
                parts.insert(p[3], p[5..5 + (p[4] & 0x0F).min(14) as usize].to_vec());
                if parts.len() == p[2] as usize {
                    return Ok(parts.into_values().flatten().collect());
                }
            }
            if parts.is_empty() && round >= 3 {
                break; // not a lost packet: nobody's there
            }
            sleep(Duration::from_millis(120));
        }
        Err(if parts.is_empty() {
            Fault::Asleep
        } else {
            Fault::Failed("Weak signal from the keyboard. Try again.".into())
        })
    }

    /// Nothing is read or written over the cable until this has passed once.
    fn require_f75(&mut self) -> Result<()> {
        for _ in 0..4 {
            if self.checked {
                return Ok(());
            }
            wait_keys_up()?;
            let mut ask = [0u8; CABLE_REPORT];
            ask[..8].copy_from_slice(&CABLE_MODEL);
            self.dev.send_feature_report(&ask)?;
            sleep(Duration::from_millis(20));
            let mut r = [0u8; CABLE_REPORT];
            r[0] = 6;
            self.dev.get_feature_report(&mut r)?;
            match cable_model(&r) {
                Some(F75) => self.checked = true,
                // a busy keyboard can answer with zeros
                Some(m) if m != [0; 6] => {
                    return Err(Fault::Invalid("This isn't an AULA F75, so NightCave leaves it alone.".into()))
                }
                _ => sleep(Duration::from_millis(120)),
            }
        }
        if self.checked { Ok(()) } else { Err(Fault::Failed("The keyboard didn't say which model it is.".into())) }
    }

    fn cable_read(&mut self, (cmd, _, len): (u8, u8, usize)) -> Result<Vec<u8>> {
        self.require_f75()?;
        self.settle();
        for _ in 0..4 {
            wait_keys_up()?;
            self.dev.send_feature_report(&cable_report(cmd, len, &[]))?;
            sleep(Duration::from_millis(20));
            let mut r = [0u8; CABLE_REPORT];
            r[0] = 6;
            self.dev.get_feature_report(&mut r)?;
            if let Some(d) = cable_reply(&r, cmd, len) {
                return Ok(d);
            }
            sleep(Duration::from_millis(120));
        }
        Err(Fault::Failed("The keyboard didn't answer over the cable. Try again.".into()))
    }

    /// Stores a table and checks that it was kept, byte for byte.
    fn cable_write(&mut self, table: (u8, u8, usize), data: &[u8]) -> Result<()> {
        assert_eq!(data.len(), table.2);
        self.require_f75()?;
        self.settle();
        wait_keys_up()?;
        self.dev.send_feature_report(&cable_report(table.1, table.2, data))?;
        self.last_write = Some(Instant::now());
        if self.cable_read(table)? != data {
            return Err(Fault::Failed("The keyboard didn't keep the change. Try again.".into()));
        }
        Ok(())
    }

    /// Every packet is echoed back as its acknowledgement.
    fn write(&mut self, cmd: u8, data: &[u8]) -> Result<()> {
        if self.bluetooth {
            return Err(Fault::Failed("Settings can't be changed over Bluetooth.".into()));
        }
        self.settle();
        wait_keys_up()?;
        self.drain()?;
        for p in packets(cmd, data) {
            let mut done = false;
            for attempt in 0..5 {
                sleep(Duration::from_millis(100 * attempt));
                self.dev.write(&p)?;
                let end = Instant::now() + Duration::from_millis(800);
                while !done && Instant::now() < end {
                    if let Some(r) = self.recv(250)? {
                        if r[1] == cmd && r[3] == p[3] {
                            if r[2] & 0x80 != 0 {
                                return Err(Fault::Failed("The keyboard refused that value.".into()));
                            }
                            done = true;
                        }
                    }
                }
                if done {
                    break;
                }
            }
            if !done {
                return Err(Fault::Asleep);
            }
            sleep(Duration::from_millis(15));
        }
        self.last_write = Some(Instant::now());
        Ok(())
    }

    pub fn battery(&mut self) -> Result<u8> {
        match self.read(CMD_PROFILE)?.first() {
            Some(&p) if p <= 100 => Ok(p),
            _ => Err(Fault::Failed("The keyboard sent an impossible battery level.".into())),
        }
    }

    /// The other way to ask, as the official driver does: level and "cable plugged in".
    pub fn battery_event(&mut self) -> Result<(u8, bool)> {
        self.settle();
        wait_keys_up()?;
        self.drain()?;
        self.dev.write(&packets(0x05, &[])[0])?;
        let end = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < end {
            if let Some(p) = self.recv(250)? {
                if let Some(News::Battery { percent, cable }) = parse_news(&p) {
                    return Ok((percent, cable));
                }
            }
        }
        Err(Fault::Asleep)
    }

    /// Sends nothing; fails once the receiver is unplugged.
    pub fn listen(&self, ms: i32) -> Result<Option<News>> {
        Ok(self.recv(ms)?.as_ref().and_then(parse_news))
    }

    pub fn light(&mut self) -> Result<Light> {
        Light::parse(&if self.cable { self.cable_read(CABLE_LIGHT)? } else { self.read(CMD_LIGHT)? })
    }

    fn write_light(&mut self, l: &Light) -> Result<()> {
        if self.cable { self.cable_write(CABLE_LIGHT, &l.0) } else { self.write(CMD_LIGHT, &l.0) }
    }

    pub fn colors(&mut self) -> Result<Vec<Rgb>> {
        colors_parse(&if self.cable { self.cable_read(CABLE_COLORS)? } else { self.read(CMD_COLORS)? })
    }

    pub fn palette(&mut self) -> Result<Palette> {
        let mut b = if self.cable { self.cable_read(CABLE_PALETTE)? } else { self.read(CMD_PALETTE)? };
        b.truncate(PALETTE_LEN);
        Palette::parse(b)
    }

    /// Write the palettes, then read back what was kept.
    pub fn set_palette(&mut self, next: &Palette) -> Result<Palette> {
        if self.cable {
            // the colours go into the page as it is now; its other bytes stay
            let mut page = self.cable_read(CABLE_PALETTE)?;
            let colors = PALETTES * 21;
            if page[..colors] != next.0[..colors] {
                page[..colors].copy_from_slice(&next.0[..colors]);
                let light = self.light()?;
                self.cable_write(CABLE_PALETTE, &page)?;
                self.write_light(&light)?; // makes it show the new colours
            }
        } else {
            self.write(CMD_PALETTE, &next.0)?;
        }
        let kept = self.palette()?;
        if kept.colors() != next.colors() {
            return Err(Fault::Failed("The keyboard didn't keep the colour. Try again.".into()));
        }
        Ok(kept)
    }

    /// Apply settings to what the keyboard holds right now, then read back what it kept.
    pub fn apply(&mut self, s: &Settings) -> Result<Light> {
        let now = self.light()?;
        let next = now.with(s)?;
        if next == now {
            return Ok(now);
        }
        self.write_light(&next)?;
        let kept = self.light()?;
        if kept != next {
            return Err(Fault::Failed("The keyboard didn't keep the change. Try again.".into()));
        }
        Ok(kept)
    }

    pub fn set_colors(&mut self, c: &[Rgb]) -> Result<Vec<Rgb>> {
        if c.len() != KEYS {
            return Err(Fault::Invalid("Unexpected number of keys.".into()));
        }
        if !self.cable {
            self.write(CMD_COLORS, &colors_bytes(c))?;
        } else if self.colors()? != c {
            self.cable_write(CABLE_COLORS, &colors_bytes(c))?;
        }
        self.colors()
    }

    /// Write the light block back exactly as read. Used to check the write path safely.
    pub fn rewrite_unchanged(&mut self) -> Result<bool> {
        let before = self.light()?;
        self.write_light(&before)?;
        Ok(self.light()? == before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light() -> Light {
        let mut b = [0u8; LIGHT_LEN];
        b[EFFECT] = 1;
        b[SIDE] = 3;
        b[SLEEP] = 2;
        for i in 0..34 {
            b[SLOTS + 2 * i] = 9;
            b[SLOTS + 2 * i + 1] = 0x27;
        }
        b[5] = 0xAB; // something we don't understand
        b[126] = 0x5A;
        b[127] = 0xA5;
        Light::parse(&b).unwrap()
    }

    #[test]
    fn packets_match_captures() {
        let hex = |p: &[u8]| p.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex(&packets(0x44, &[])[0]), "1344010000000000000000000000000000000058");
        assert_eq!(hex(&packets(0x05, &[])[0]), "1305010000000000000000000000000000000019");
        let p = packets(CMD_LIGHT, &light().0);
        assert_eq!(p.len(), 10);
        assert_eq!(hex(&p[9][..7]), "13040a09025aa5");
    }

    #[test]
    fn edits_keep_unknown_bytes() {
        let l = light();
        assert_eq!(l.with(&l.settings()).unwrap(), l);
        let mut s = l.settings();
        s.effect = 6;
        s.slots[5] = Slot { brightness: 4, speed: 1, color: 2 };
        let n = l.with(&s).unwrap();
        assert_eq!(n.settings(), s);
        let changed: Vec<usize> = (0..LIGHT_LEN).filter(|&i| n.0[i] != l.0[i]).collect();
        assert_eq!(changed, [EFFECT, SLOTS + 10, SLOTS + 11]);
    }

    #[test]
    fn refuses_out_of_range() {
        let l = light();
        let refused = |f: &dyn Fn(&mut Settings)| {
            let mut s = l.settings();
            f(&mut s);
            l.with(&s).is_err()
        };
        assert!(refused(&|s| s.effect = 9));
        assert!(refused(&|s| s.slots[0].brightness = 10));
        assert!(refused(&|s| s.side = 4));
        assert!(refused(&|s| s.sleep = 41));
    }

    #[test]
    fn one_palette_colour_changes_three_bytes() {
        let p = Palette::parse((0..PALETTE_LEN).map(|i| i as u8).collect()).unwrap();
        let mut c = p.colors();
        assert_eq!(p.with(&c).unwrap(), p);
        c[2][6] = [0xAA, 0xBB, 0xCC];
        let n = p.with(&c).unwrap();
        let changed: Vec<usize> = (0..PALETTE_LEN).filter(|&i| n.0[i] != p.0[i]).collect();
        assert_eq!(changed, [60, 61, 62]);
        assert!(p.with(&c[1..]).is_err());
    }

    #[test]
    fn a_black_palette_is_filled_only_when_it_would_show() {
        let mut s = light().settings();
        let dark = Palette::parse(vec![0; PALETTE_LEN]).unwrap();
        s.effect = 17;
        assert_eq!(dark.unblank(&s), None); // many colours: no palette involved
        s.slots[16].color = 0;
        let lit = dark.unblank(&s).unwrap();
        assert_eq!((lit.colors()[17], lit.colors()[16]), (STANDARD, [[0; 3]; 7]));
        assert_eq!(lit.unblank(&s), None);
        s.effect = 32; // own colours, no palette
        s.slots[31].color = 0;
        assert_eq!(dark.unblank(&s), None);
    }

    #[test]
    fn only_an_f75_passes_for_one() {
        let answer = |m: [u8; 6]| [&CABLE_MODEL[..], &m].concat();
        assert_eq!(cable_model(&answer(F75)), Some(F75));
        assert_ne!(cable_model(&answer([3, 0, 0, 0, 0, 0x8F])), Some(F75)); // F87
        assert_eq!(cable_model(&cable_report(0x84, 128, &light().0)), None);
        assert_eq!(cable_model(&answer(F75)[..13]), None);
    }

    #[test]
    fn cable_reports_carry_the_same_tables() {
        let b = cable_report(0x84, 128, &[]);
        assert_eq!(b[..10], [6, 0x84, 0, 0, 1, 0, 0x80, 0, 0, 0]);
        assert_eq!(cable_report(0x0A, 512, &[7; 512])[6..9], [0, 2, 7]);
        let r = cable_report(0x84, 128, &light().0);
        assert_eq!(Light::parse(&cable_reply(&r, 0x84, 128).unwrap()).unwrap(), light());
        assert_eq!(cable_reply(&r, 0x8A, 512), None);
        assert_eq!(cable_reply(&cable_report(0x84, 128, &[]), 0x84, 128), None); // still busy
    }

    #[test]
    fn news_about_the_battery_and_cable() {
        let p = |b: &[u8]| {
            let mut a = [0u8; 20];
            a[..b.len()].copy_from_slice(b);
            parse_news(&a)
        };
        assert_eq!(p(&[0x13, 0x0A, 1, 0, 4, 5, 72, 0x11]), Some(News::Battery { percent: 72, cable: true }));
        assert_eq!(p(&[0x13, 0x0A, 1, 0, 4, 5, 60, 0x01]), Some(News::Battery { percent: 60, cable: false }));
        assert_eq!(p(&[0x13, 0x0A, 1, 0, 4, 2, 72, 0x11]), Some(News::CableMoved));
        assert_eq!(p(&[0x13, 0x0A, 1, 0, 4, 5, 200]), None);
    }

    #[test]
    fn colors_round_trip() {
        let mut c = vec![[0u8; 3]; KEYS];
        c[0] = [1, 2, 3];
        c[125] = [4, 5, 6];
        let b = colors_bytes(&c);
        assert_eq!((b[0], b[126], b[252], b[125]), (1, 2, 3, 4));
        assert_eq!(colors_parse(&b).unwrap(), c);
    }
}
