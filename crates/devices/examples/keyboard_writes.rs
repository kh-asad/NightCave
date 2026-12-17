//! Checks every kind of keyboard write on the connected F75, smallest risk first, and puts
//! everything back. Stops at the first thing that isn't as expected.
use devices::{keyboard::Keyboard, HidApi};

fn main() {
    HidApi::disable_device_discovery();
    let mut api = HidApi::new().unwrap();
    let mut k = Keyboard::find(&mut api).expect("keyboard");
    println!("cable: {}", k.cable);
    let (light, colors, palette) = (k.light().unwrap(), k.colors().unwrap(), k.palette().unwrap());
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    println!("light {}\ncolours {colors:?}\npalettes {:?}", hex(light.bytes()), palette.colors());
    if !std::env::args().any(|a| a == "write") {
        return;
    }

    println!("light, unchanged: {}", k.rewrite_unchanged().unwrap());

    let was = light.settings();
    let mut s = was.clone();
    let slot = &mut s.slots[was.effect as usize - 1];
    slot.brightness = if slot.brightness > 4 { slot.brightness - 2 } else { slot.brightness + 2 };
    assert_eq!(k.apply(&s).unwrap().settings(), s);
    assert_eq!(k.apply(&was).unwrap(), light);
    println!("brightness changed and put back");

    let mut p = palette.colors();
    p[1][6] = [255, 122, 26];
    assert_eq!(k.set_palette(&palette.with(&p).unwrap()).unwrap().colors(), p);
    assert_eq!(k.set_palette(&palette).unwrap(), palette);
    println!("effect colour changed and put back");

    let mut c = colors.clone();
    c[0] = if c[0] == [0, 255, 0] { [0, 0, 255] } else { [0, 255, 0] };
    assert_eq!(k.set_colors(&c).unwrap(), c);
    assert_eq!(k.set_colors(&colors).unwrap(), colors);
    println!("key colour changed and put back");

    let same = k.light().unwrap() == light && k.colors().unwrap() == colors && k.palette().unwrap() == palette;
    println!("everything as before: {same}");
}
