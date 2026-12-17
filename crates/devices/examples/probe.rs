//! Reads both devices and prints what they say. Changes nothing unless given `rewrite`,
//! which writes each device's current settings back unchanged and checks they match.
use devices::{keyboard::Keyboard, mouse::Mouse};
use std::time::Duration;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let rewrite = std::env::args().any(|a| a == "rewrite");
    let api = hidapi::HidApi::new().expect("hid");
    println!("== mouse");
    match Mouse::open(&api) {
        Err(e) => println!("open: {e}"),
        Ok(mut m) => {
            println!("cable: {}", m.cable);
            for _ in 0..8 {
                if let Ok(Some(e)) = m.poll(Duration::from_millis(500)) {
                    println!("{e:?}");
                    break;
                }
            }
            if !std::env::args().any(|a| a == "mouse") {
                println!("settings not read (pass `mouse`; the pointer may stutter for a moment)");
            } else { match m.read() {
                Ok(c) => println!("{:?}\n{c:02x?}", c.settings()),
                Err(e) => println!("read: {e}"),
            } }
            if rewrite && std::env::args().any(|a| a == "mouse") {
                println!("rewrite identical: {:?}", m.rewrite_unchanged());
            }
        }
    }
    println!("== keyboard");
    match Keyboard::open(&api) {
        Err(e) => println!("open: {e}"),
        Ok(mut k) => {
            println!("battery (profile): {:?}", k.battery());
            println!("battery (event):   {:?}", k.battery_event());
            match k.light() {
                Ok(l) => {
                    let s = l.settings();
                    println!(
                        "effect {} slot {:?} side {} sleep {} winlock {} knob {}\nraw {}",
                        s.effect,
                        s.slots.get((s.effect as usize).saturating_sub(1)),
                        s.side, s.sleep, s.win_lock, s.knob, hex(l.bytes())
                    );
                }
                Err(e) => println!("light: {e}"),
            }
            match k.light() {
                Ok(l) => println!("slot 17: {:?}", l.settings().slots[16]),
                Err(e) => println!("slot 17: {e}"),
            }
            match k.palette() {
                Ok(p) => {
                    let c = p.colors();
                    for (n, p) in c.iter().enumerate() {
                        println!("palette {n}: {p:?}");
                    }
                    // `unblank`: give the active effect the standard colours if it has only black
                    if std::env::args().any(|a| a == "unblank") {
                        match k.light().map(|l| p.unblank(&l.settings())) {
                            Ok(Some(lit)) => println!("filled: {:?}", k.set_palette(&lit).map(|p| p.colors()[17])),
                            other => println!("nothing to fill: {other:?}"),
                        }
                    }
                }
                Err(e) => println!("palette: {e}"),
            }
            match k.colors() {
                Ok(c) => println!("colours set: {} {:?}", c.iter().filter(|c| **c != [0, 0, 0]).count(), &c[..4]),
                Err(e) => println!("colours: {e}"),
            }
            if rewrite {
                println!("rewrite identical: {:?}", k.rewrite_unchanged());
            }
        }
    }
}
