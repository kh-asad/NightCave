<p align="center"><img src="icon.svg" width="88" alt=""></p>
<h1 align="center">NightCave</h1>
<p align="center">One app for your Attack Shark R1 mouse and AULA F75 keyboard.<br>Battery levels, lighting, DPI and buttons, without two separate vendor apps.</p>
<p align="center"><b><a href="https://github.com/kh-asad/NightCave/releases/latest">Download for Windows</a></b></p>

![Both devices with their battery levels](docs/desk.png)

## What it does

**Both batteries at a glance.** See them in the window, or hover over the tray icon.

**Keyboard lighting you can see first.** All 16 effects play on screen as you choose them. Set
brightness and speed, pick any colour by hex or RGB, or paint single keys. You can also set the
knob, the light bar, the sleep timer and the Windows key lock.

![Choosing a lighting effect for the keyboard](docs/keyboard.png)

**Every mouse setting on one page.** Up to eight DPI stages from 50 to 18,000, polling rate, button
actions, angle snapping, ripple control, sleep and click debounce.

![The mouse's buttons, DPI stages and polling rate](docs/mouse.png)

**Undo.** Made a change you don't like? One click, or Ctrl+Z.

**Looks like yours.** Pick the colours your keyboard and mouse came in, and light or dark for the app.

## Install

1. Download `NightCave_…_x64-setup.exe` from the [latest release](https://github.com/kh-asad/NightCave/releases/latest).
2. Run it. It installs for your account only and doesn't need administrator rights.

The installer isn't signed, so Windows may say it protected your PC. If you downloaded it from this
page, choose **More info**, then **Run anyway**. You can compare the file with the SHA-256 in the
release notes first.

You need Windows 10 or 11, 64-bit. If Microsoft's WebView2 is missing (Windows 11 has it), the
installer downloads it. Closing the window keeps NightCave in the tray; right-click the
icon there to quit.

## What works on each connection

| | 2.4 GHz receiver | Cable | Bluetooth |
| --- | --- | --- | --- |
| **AULA F75** battery | Yes | Shows that it's charging | Yes |
| **AULA F75** settings | Yes | Yes | View only |
| **Attack Shark R1** battery | Yes, in steps of 10% | Shows that it's charging | Yes |
| **Attack Shark R1** settings | Yes | Yes | No |

Neither device reports its level over the cable. Over Bluetooth the mouse offers no settings, and
the keyboard loses too many messages to save them safely.

## Before you use it

- **It's only for the original AULA F75 and the Attack Shark R1.** Similar models share some of
  their USB IDs. NightCave checks the model where it can and leaves others alone, but it can't
  check a keyboard through its 2.4 GHz receiver. If you have another AULA keyboard, don't use
  NightCave with its receiver plugged in.
- **It's new,** and has been tested on one of each device. It never touches firmware, and it reads
  changes back to make sure they were saved, but you use it at your own risk.
- **It's unofficial.** NightCave isn't affiliated with Attack Shark or AULA.

## Privacy

NightCave has no accounts, ads or tracking, and no code that goes online. Your settings live on the
devices themselves.

Some antivirus tools may ask about one thing: before talking to the keyboard, NightCave checks
whether any key is held down, because a key release can get lost while it talks. It doesn't look at
which key, and records nothing.

## If something doesn't work

- **A device is missing:** press a key or move the mouse to wake it, and check the switch on the
  device matches how it's connected.
- **The mouse stutters on Bluetooth:** it may be competing with a Bluetooth keyboard. Put the mouse
  on its 2.4 GHz receiver.
- **Anything else:** [open an issue](https://github.com/kh-asad/NightCave/issues) and say which
  device and connection you're using.

## Build it yourself

You need [Node.js](https://nodejs.org), [Rust](https://rustup.rs) and the Microsoft C++ Build Tools.

```
npm install
npm run dev          # the interface in a browser, with simulated devices
npm run tauri dev    # the app, with the real ones
npm run release      # the installer
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains how the code is laid out and the rules that keep the
devices safe. Read it before changing anything that writes to them.

## License

[MIT](LICENSE). NightCave builds on what other projects found out about these devices; they're
credited in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
