# pssense

An [iced](https://iced.rs/) GUI wrapper around [`dualsensectl`](https://github.com/nowrep/dualsensectl) for configuring DualSense controllers on Linux.

![pssense screenshot](assets/screenshot.png)
![pssense touchpad screenshot](assets/screenshot2.png)

## ⚠️ Fully AI-generated ⚠️

**This entire project was generated using [Claude](https://claude.com/claude-code).** Every line of code was written by Claude Code.
I needed a simple gui for controlling my controller on linux and so I made this in like 2 hours.
I know nothing of gui programming so I didn't review any of it properly. Use at your own risk.

## Features

- Live controller visualization (buttons, sticks, triggers, touchpad)
- Firmware info
- Lightbar color and brightness
- Player LEDs and LED brightness
- Microphone mode and mic LED
- Audio routing and volume
- Rumble and trigger attenuation
- Battery status

## Requirements

- Linux
- [`dualsensectl`](https://github.com/nowrep/dualsensectl) on `PATH`
- A connected DualSense controller (USB or Bluetooth)

## Build

```sh
cargo build --release
```

A `flake.nix` is provided for Nix users.

## License

MIT
