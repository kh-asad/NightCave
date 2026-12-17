//! One thread per device owns its connection. The window sends jobs and hears about changes
//! through the `mouse` and `keyboard` events.

use devices::keyboard::{self, Keyboard, News, Palette};
use devices::mouse::{self, Event, Mouse};
use devices::{Fault, HidApi};
use serde::Serialize;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    #[default]
    Searching,
    Ready,
    Asleep,
    Absent,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MouseState {
    pub link: Link,
    pub cable: bool,
    /// Only the battery level is available there.
    pub bluetooth: bool,
    pub battery: Option<u8>,
    pub charging: bool,
    pub settings: Option<mouse::Settings>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct KeyboardState {
    pub link: Link,
    pub cable: bool,
    /// Settings can be read there, not changed.
    pub bluetooth: bool,
    /// Unknown on the cable: there it doesn't say.
    pub battery: Option<u8>,
    pub charging: bool,
    pub settings: Option<keyboard::Settings>,
    pub colors: Option<Vec<keyboard::Rgb>>,
    /// Seven colours per effect, by effect number from 0.
    pub palettes: Option<Vec<[keyboard::Rgb; 7]>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Snapshot {
    pub mouse: MouseState,
    pub keyboard: KeyboardState,
}

type Reply<T> = Sender<Result<T, String>>;

pub enum MouseJob {
    Load,
    Set(mouse::Settings),
}
pub enum KeyboardJob {
    Set(keyboard::Settings),
    Colors(Vec<keyboard::Rgb>),
    Palettes(Vec<[keyboard::Rgb; 7]>),
}

/// State shared with the window and the tray.
#[derive(Clone)]
struct Board {
    app: AppHandle,
    now: Arc<Mutex<Snapshot>>,
}

impl Board {
    fn mouse(&self, f: impl FnOnce(&mut MouseState)) {
        if let Some(s) = self.change(|s| &mut s.mouse, f) {
            let _ = self.app.emit("mouse", &s.mouse);
            self.tooltip(&s);
        }
    }

    fn keyboard(&self, f: impl FnOnce(&mut KeyboardState)) {
        if let Some(s) = self.change(|s| &mut s.keyboard, f) {
            let _ = self.app.emit("keyboard", &s.keyboard);
            self.tooltip(&s);
        }
    }

    /// The new state, if `f` changed it. The lock is released before anyone is told: telling
    /// waits for the window's thread, which may itself be waiting for the lock.
    fn change<T: Clone + PartialEq>(&self, part: fn(&mut Snapshot) -> &mut T, f: impl FnOnce(&mut T)) -> Option<Snapshot> {
        let mut now = self.now.lock().unwrap();
        let before = part(&mut now).clone();
        f(part(&mut now));
        (*part(&mut now) != before).then(|| now.clone())
    }

    fn tooltip(&self, s: &Snapshot) {
        let level = |b: Option<u8>, charging: bool| match b {
            Some(p) if charging => format!("{p}%, charging"),
            None if charging => "charging".into(),
            Some(p) => format!("{p}%"),
            None => "not connected".into(),
        };
        if let Some(t) = self.app.tray_by_id("tray") {
            let _ = t.set_tooltip(Some(format!(
                "Keyboard {}\nMouse {}",
                level(s.keyboard.battery, s.keyboard.charging),
                level(s.mouse.battery, s.mouse.charging)
            )));
        }
    }
}

pub struct Service {
    board: Board,
    mouse: Mutex<Sender<(MouseJob, Reply<mouse::Settings>)>>,
    keyboard: Mutex<Sender<(KeyboardJob, Reply<()>)>>,
}

impl Service {
    pub fn start(app: AppHandle) -> Self {
        HidApi::disable_device_discovery(); // each thread looks up its own device by ID
        let board = Board { app, now: Default::default() };
        let (mouse, mouse_jobs) = channel();
        let (keyboard, keyboard_jobs) = channel();
        let (a, b) = (board.clone(), board.clone());
        std::thread::spawn(move || mouse_thread(a, mouse_jobs));
        std::thread::spawn(move || keyboard_thread(b, keyboard_jobs));
        Service { board, mouse: Mutex::new(mouse), keyboard: Mutex::new(keyboard) }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.board.now.lock().unwrap().clone()
    }
    pub async fn mouse(&self, job: MouseJob) -> Result<mouse::Settings, String> {
        ask(&self.mouse, job).await
    }
    pub async fn keyboard(&self, job: KeyboardJob) -> Result<(), String> {
        ask(&self.keyboard, job).await
    }
}

async fn ask<J, T: Send + 'static>(to: &Mutex<Sender<(J, Reply<T>)>>, job: J) -> Result<T, String> {
    let gone = || "NightCave lost its device service. Restart the app.".to_string();
    let (tx, rx) = channel();
    to.lock().unwrap().send((job, tx)).map_err(|_| gone())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv()).await.map_err(|_| gone())?.map_err(|_| gone())?
}

/// Wait for `time`, turning down any job that comes in meanwhile.
fn wait_refusing<J, T>(jobs: &Receiver<(J, Reply<T>)>, time: Duration, why: &str) {
    let end = Instant::now() + time;
    while let Ok((_, reply)) = jobs.recv_timeout(end.saturating_duration_since(Instant::now())) {
        let _ = reply.send(Err(why.into()));
    }
}

fn words(f: &Fault, device: &str) -> String {
    match f {
        Fault::Asleep => format!("The {device} didn't answer. Wake it up, then try again."),
        Fault::Absent => format!("The {device} isn't connected."),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------- mouse

/// Listens. The receiver reports the battery by itself every couple of seconds; nothing goes to
/// the mouse unless a job asks for it.
fn mouse_thread(board: Board, jobs: Receiver<(MouseJob, Reply<mouse::Settings>)>) {
    let Ok(mut api) = HidApi::new() else { return };
    let mut config: Option<mouse::Config> = None;
    let mut was_cable = false;
    loop {
        let found = Mouse::find(&mut api);
        // The receiver may well be plugged in while the mouse is on Bluetooth.
        if !found.as_ref().is_ok_and(|m| m.cable) && mouse::on_bluetooth().is_some() {
            config = None;
            while let Some(b) = mouse::on_bluetooth() {
                if mouse::plugged_in(&mut api) {
                    break;
                }
                board.mouse(|s| *s = MouseState { link: Link::Ready, bluetooth: true, battery: b.battery, ..Default::default() });
                wait_refusing(&jobs, BLUETOOTH_EVERY, "The mouse's settings aren't available over Bluetooth.");
            }
            continue;
        }
        let mut m = match found {
            Ok(m) => m,
            Err(_) => {
                config = None;
                board.mouse(|s| *s = MouseState { link: Link::Absent, ..Default::default() });
                wait_refusing(&jobs, Duration::from_millis(1500), "The mouse isn't connected.");
                continue;
            }
        };
        if m.cable != was_cable {
            config = None; // read afresh over the new connection before changing anything
            was_cable = m.cable;
        }
        // On the cable it's awake and charging, whether or not it says so.
        // It doesn't report its level there, except once it's full.
        board.mouse(|s| {
            if m.cable != s.cable || s.bluetooth {
                *s = MouseState { charging: m.cable, ..Default::default() };
            }
            if m.cable {
                s.link = Link::Ready;
            }
            s.cable = m.cable;
        });
        let mut heard = Instant::now();
        let mut cable_check = Duration::from_secs(3);
        loop {
            while let Ok((job, reply)) = jobs.try_recv() {
                let done = mouse_job(&mut m, &mut config, job);
                if let Ok(c) = &done {
                    board.mouse(|s| s.settings = Some(c.clone()));
                }
                let _ = reply.send(done.map_err(|f| words(&f, "mouse")));
                heard = Instant::now();
            }
            match m.poll(Duration::from_millis(150)) {
                Ok(Some(Event::Battery { percent, charging })) => {
                    heard = Instant::now();
                    board.mouse(|s| {
                        s.link = Link::Ready;
                        s.battery = Some(percent);
                        s.charging = charging || m.cable;
                    });
                }
                Ok(Some(Event::Stage(n))) => {
                    heard = Instant::now();
                    if let Some(c) = &mut config {
                        c.set_active(n);
                        board.mouse(|s| s.settings = Some(c.settings()));
                    }
                }
                Ok(_) => {}
                Err(_) => break, // unplugged
            }
            if m.cable {
                continue; // unplugging ends this through the error above
            }
            // Silence means it moved to the cable or Bluetooth, fell asleep or was switched off.
            let quiet = heard.elapsed();
            if quiet < Duration::from_secs(3) {
                cable_check = Duration::from_secs(3);
            } else if quiet > cable_check {
                cable_check = quiet + Duration::from_secs(3);
                if mouse::plugged_in(&mut api) || mouse::on_bluetooth().is_some() {
                    break;
                }
            }
            if quiet > Duration::from_secs(10) {
                board.mouse(|s| s.link = Link::Asleep);
                break;
            }
        }
    }
}

fn mouse_job(m: &mut Mouse, config: &mut Option<mouse::Config>, job: MouseJob) -> devices::Result<mouse::Settings> {
    let now = match config {
        Some(c) => c.clone(),
        None => m.read()?,
    };
    let next = match job {
        MouseJob::Load => now,
        MouseJob::Set(s) => match m.apply(&now, &s) {
            Ok(c) => c,
            Err(f) => {
                // a write may have half landed: read afresh next time
                *config = None;
                return Err(f);
            }
        },
    };
    let s = next.settings();
    *config = Some(next);
    Ok(s)
}

// ---------------------------------------------------------------- keyboard

/// How often to look whether a device is still on Bluetooth. Asks Windows, not the device.
const BLUETOOTH_EVERY: Duration = Duration::from_secs(2);
const BATTERY_EVERY: Duration = Duration::from_secs(120);
/// On the cable it reports by itself about every 24 s; ask only if that stops.
const CHARGING_EVERY: Duration = Duration::from_secs(35);

fn keyboard_thread(board: Board, jobs: Receiver<(KeyboardJob, Reply<()>)>) {
    let Ok(mut api) = HidApi::new() else { return };
    loop {
        let mut k = match Keyboard::find(&mut api) {
            Ok(k) => k,
            Err(_) => {
                board.keyboard(|s| *s = KeyboardState { link: Link::Absent, ..Default::default() });
                wait_refusing(&jobs, Duration::from_millis(1500), "The keyboard isn't connected.");
                continue;
            }
        };
        // Nothing read over one connection is kept for another.
        board.keyboard(|s| {
            if (s.cable, s.bluetooth) != (k.cable, k.bluetooth) {
                *s = KeyboardState { cable: k.cable, charging: k.cable, bluetooth: k.bluetooth, ..Default::default() };
            }
        });
        if k.bluetooth {
            bluetooth_keyboard(&mut k, &mut api, &board, &jobs);
            continue;
        }
        let mut palette = match load(&mut k, &board) {
            Ok(p) => p,
            Err(f) => {
                let (link, pause) = match f {
                    Fault::Asleep => (Link::Asleep, 8),
                    Fault::Invalid(_) => (Link::Absent, 8), // another keyboard
                    _ => (Link::Searching, 1),
                };
                board.keyboard(|s| *s = KeyboardState { link, ..s.clone() });
                let pause = Duration::from_secs(pause);
                wait_refusing(&jobs, pause, "The keyboard didn't answer. Press a key to wake it, then try again.");
                continue;
            }
        };
        let mut ask_at = Instant::now() + BATTERY_EVERY;
        let mut look_at = Instant::now();
        loop {
            match jobs.try_recv() {
                Ok((job, reply)) => {
                    let done = keyboard_job(&mut k, &mut palette, &board, job);
                    let _ = reply.send(done.map_err(|f| words(&f, "keyboard")));
                    continue;
                }
                Err(TryRecvError::Disconnected) => return,
                Err(TryRecvError::Empty) => {}
            }
            let every = |charging| Instant::now() + if charging { CHARGING_EVERY } else { BATTERY_EVERY };
            match k.listen(120) {
                Ok(Some(News::Battery { percent, cable })) => {
                    level(&board, percent, cable);
                    ask_at = every(cable);
                }
                Ok(Some(News::CableMoved)) => ask_at = Instant::now() + Duration::from_secs(1),
                Ok(None) => {}
                Err(_) => break, // unplugged
            }
            if k.cable {
                continue; // nothing to ask there, and unplugging ends this through the error above
            }
            if Instant::now() >= look_at {
                if keyboard::plugged_in(&mut api) || keyboard::on_bluetooth().is_some() {
                    break; // it left the receiver
                }
                look_at = Instant::now() + Duration::from_secs(3);
            }
            if Instant::now() >= ask_at {
                match battery(&mut k, &board) {
                    Ok(cable) => ask_at = every(cable),
                    Err(Fault::Asleep) => break, // or switched off: start over
                    Err(_) => ask_at = Instant::now() + Duration::from_secs(5), // someone's typing
                }
            }
        }
    }
}

/// Shows the level and the settings for as long as it stays on Bluetooth. Reading them takes some
/// ten seconds, so the level is shown first. It also keeps the radio busy, which the mouse may be
/// sharing: once read it's left alone, and after a failure each try waits longer.
fn bluetooth_keyboard(k: &mut Keyboard, api: &mut HidApi, board: &Board, jobs: &Receiver<(KeyboardJob, Reply<()>)>) {
    let mut read_at = Some(Instant::now());
    let mut pause = Duration::from_secs(10);
    while let Some(b) = keyboard::on_bluetooth() {
        if keyboard::plugged_in(api) {
            return;
        }
        board.keyboard(|s| {
            s.link = Link::Ready;
            s.battery = b.battery;
        });
        if read_at.is_some_and(|t| Instant::now() >= t) {
            read_at = load(k, board).err().map(|_| Instant::now() + pause);
            pause *= 2;
        }
        wait_refusing(jobs, BLUETOOTH_EVERY, "Settings can't be changed over Bluetooth.");
    }
}

fn keyboard_job(k: &mut Keyboard, palette: &mut Palette, board: &Board, job: KeyboardJob) -> devices::Result<()> {
    match job {
        KeyboardJob::Set(s) => {
            if let Some(lit) = palette.unblank(&s) {
                *palette = k.set_palette(&lit)?;
            }
            let kept = k.apply(&s)?.settings();
            board.keyboard(|b| b.settings = Some(kept));
        }
        KeyboardJob::Colors(c) => {
            let kept = k.set_colors(&c)?;
            board.keyboard(|b| b.colors = Some(kept));
        }
        KeyboardJob::Palettes(c) => {
            *palette = k.set_palette(&palette.with(&c)?)?;
        }
    }
    board.keyboard(|b| b.palettes = Some(palette.colors()));
    Ok(())
}

fn level(board: &Board, percent: u8, cable: bool) {
    board.keyboard(|s| {
        s.link = Link::Ready;
        s.battery = Some(percent);
        s.charging = cable;
    });
}

/// Asks for the level; true while on the cable.
fn battery(k: &mut Keyboard, board: &Board) -> devices::Result<bool> {
    let (percent, cable) = match k.battery_event() {
        Err(Fault::Asleep) => (k.battery()?, false),
        other => other?,
    };
    level(board, percent, cable);
    Ok(cable)
}

fn load(k: &mut Keyboard, board: &Board) -> devices::Result<Palette> {
    if !k.cable && !k.bluetooth {
        battery(k, board)?;
    }
    let light = k.light()?.settings();
    let colors = k.colors()?;
    let palette = k.palette()?;
    board.keyboard(|s| {
        s.link = Link::Ready;
        s.settings = Some(light);
        s.colors = Some(colors);
        s.palettes = Some(palette.colors());
    });
    Ok(palette)
}
