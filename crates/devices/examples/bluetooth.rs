//! What each device offers over Bluetooth. Reads only.
use devices::{keyboard::{self, Keyboard}, mouse, HidApi};
use std::time::Instant;

fn main() {
    println!("mouse: {:?}\nkeyboard: {:?}", mouse::on_bluetooth(), keyboard::on_bluetooth());
    HidApi::disable_device_discovery();
    let mut api = HidApi::new().unwrap();
    let t = Instant::now();
    let mut k = match Keyboard::find(&mut api) { Ok(k) => k, Err(e) => return println!("open: {e}") };
    println!("opened over bluetooth: {}", k.bluetooth);
    for round in 0..3 {
        let t = Instant::now();
        println!("{round} light {:?} {:?}", k.light().map(|l| (l.bytes()[14], l.settings().effect)), t.elapsed());
        let t = Instant::now();
        println!("{round} colours {:?} {:?}", k.colors().map(|c| c.len()), t.elapsed());
        let t = Instant::now();
        println!("{round} palettes {:?} {:?}", k.palette().map(|p| p.colors()[12][0]), t.elapsed());
    }
    println!("news: {:?} total {:?}", k.listen(3000), t.elapsed());
}
