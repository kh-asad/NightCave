# NightCave

One Windows app for the Attack Shark R1 mouse and the AULA F75 keyboard: battery levels and
settings, over their 2.4 GHz receivers or their cables. Unofficial.

Over Bluetooth it shows both battery levels and the keyboard's settings, but changes nothing: the
mouse has no settings channel there, and the keyboard's loses too many packets to write safely.

**Only for the original AULA F75 and the Attack Shark R1.** Other models share some of their USB
IDs, so NightCave checks the mouse's model on its receiver, and the keyboard's on its cable, before
it reads or changes any setting. The keyboard's 2.4 GHz receiver offers no known way to ask, so don't run NightCave with
another keyboard's `3554:FA09` receiver plugged in.

NightCave has no network code and stores nothing but its window's panel state. Before it talks to
the keyboard it checks whether any key is held down (`GetAsyncKeyState`), because a key release can
get lost in between. It doesn't look at which key, and records nothing.

```
npm install
npm run dev          # the interface in a browser, with simulated devices
npm run tauri dev    # the app, with the real ones
npm run tauri build  # an installer
```

- `crates/devices` talks to the hardware. `cargo run --example probe` prints what it reads;
  add `mouse` to include the mouse's settings.
- `src-tauri` is the app: one thread per device, and the tray.
- `src` is the interface (Svelte).

**The mouse shares its radio with its settings**, so asking it things can make the pointer
stutter. The battery comes from listening only, settings are read once when the mouse page is
opened, and nothing polls the mouse. Keep it that way.

**Never write the keyboard a light block that was read on the other connection.** The cable's and
the radio's differ, and mixing them has stopped an F75 from typing. `keyboard.rs` explains.
`cargo run --example keyboard_writes write` checks every kind of write and puts it all back.

There are no firmware commands, and there shouldn't be.

## License

[MIT](LICENSE). Projects NightCave learned from are credited in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
