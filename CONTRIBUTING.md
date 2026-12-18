# Working on NightCave

- `crates/devices` talks to the hardware. `cargo run --example probe` prints what it reads; add
  `mouse` to include the mouse's settings.
- `src-tauri` is the app: one thread per device, and the tray.
- `src` is the interface (Svelte). `npm run dev` shows it with simulated devices; `src/lib/bridge.ts`
  lists the states to try, such as `?state=bluetooth`.

## Rules that keep the devices safe

**The mouse shares its radio with its settings,** so asking it things can make the pointer stutter.
The battery comes from listening only, settings are read once when the mouse page is opened, and
nothing polls the mouse. Keep it that way.

**Never write the keyboard a light block that was read on another connection.** The cable's and the
radio's differ, and mixing them has stopped an F75 from typing. `keyboard.rs` explains.

**Never write to the keyboard over Bluetooth.** Too many packets get lost.

**Check the model first.** Other devices use the same USB IDs. The keyboard's receiver offers no
known way to ask.

**Don't try commands on a guess.** Some of them reset the device or write its firmware. There are no
firmware commands here, and there shouldn't be.

`cargo run --example keyboard_writes write` checks every kind of keyboard write and puts it all back.

## The logo

[BRAND.md](BRAND.md) has the logo, colours and wording. `npm run icons` makes the icon files.

## Releasing

Set the version in `package.json` and `src-tauri/tauri.conf.json`, then run `npm run release`. It
prints where the installer is and its SHA-256, and makes sure your Windows user name isn't in it.
