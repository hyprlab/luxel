<p align="center">
  <img src="docs/logo.png" width="120" alt="Luxel logo">
</p>

<h1 align="center">Luxel</h1>

<p align="center">
  Control LIFX lights and SmartLife plugs from the Linux desktop.
</p>

<p align="center">
  <a href="https://luxel.hyprlab.co">Website</a> ·
  <a href="docs/FEATURES.md">Features</a> ·
  <a href="docs/DOCUMENTATION.md">Documentation</a> ·
  <a href="https://github.com/hyprlab/luxel/releases">Releases</a>
  <br>
  <img alt="License: AGPL-3.0" src="https://img.shields.io/badge/license-AGPL--3.0-blue">
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="Luxel: the Lights view with rooms, color chips, and SmartLife devices" width="420">
  <img src="docs/screenshot-color.png" alt="Luxel: a room's inline color panel with the hue wheel open" width="420">
</p>

---

Luxel is a GNOME app, built with Rust and libadwaita, for LIFX lights and
SmartLife plugs. It controls them over your local network, with no phone
required, and uses the LIFX or Tuya cloud only where you set it up to. It
sends no telemetry or analytics.

## Features

- LIFX bulbs are discovered on your Wi-Fi or LAN and controlled locally over
  the LIFX UDP protocol, with no cloud account needed.
- Bulbs on an isolated IoT subnet or VLAN are reached by listing their
  subnets in Settings.
- Optional LIFX Cloud control with a personal access token, for when you are
  on a different network. Local control is preferred whenever a bulb is
  reachable both ways.
- SmartLife/Tuya plugs are controlled locally over TCP, across subnets and
  VLANs too, with protocol versions 3.3, 3.4 and 3.5 detected automatically.
- A SmartLife Setup wizard fetches each plug's local key from the Tuya cloud
  once and finds the plugs on your network, with no terminal needed.
- Lights are grouped into rooms, each with its own color, power and
  brightness controls, and an All Lights row controls the whole house.
- Scenes save the current state of chosen lights and restore it with one
  click. They are stored locally and can be exported to a file.
- Each bulb has a hue and saturation wheel, an RGB hex entry, and a warmth
  slider with a kelvin entry and the LIFX shade name.
- Live state polling, so changes from the phone app or a wall switch show
  up on their own.
- Each device's details (address, product, firmware, protocol) are one click
  away, and the main actions have keyboard shortcuts.

**[All features →](docs/FEATURES.md)**

## Installing

Luxel is available for 64-bit Intel/AMD and ARM. The Flatpak installs from
Luxel's signed repository and updates with `flatpak update` or through GNOME
Software (Flathub has to be enabled for the GNOME runtime):

```sh
flatpak install --from https://luxel.hyprlab.co/flatpak/co.hyprlab.Luxel.flatpakref
```

The RPM and Debian packages, the AppImage and direct `.flatpak` downloads are
covered in [docs/INSTALLING.md](docs/INSTALLING.md). To build Luxel yourself,
see [docs/BUILDING.md](docs/BUILDING.md).

## Documentation

| | |
| --- | --- |
| [Features](docs/FEATURES.md) | The full feature list and the keyboard shortcuts |
| [Documentation](docs/DOCUMENTATION.md) | Isolated networks, LIFX Cloud, SmartLife setup, settings, sandbox permissions, privacy |
| [Installing](docs/INSTALLING.md) · [Building](docs/BUILDING.md) | Packages and building from source |
| [Contributing](docs/CONTRIBUTING.md) · [Releasing](docs/RELEASING.md) | How to contribute, the code layout, and how a release is made |
| [Security](docs/SECURITY.md) · [Tuya protocol](docs/tuya-protocol.md) | Reporting a vulnerability, and notes on the SmartLife protocol |
| [Release notes](RELEASE_NOTES.md) · [Changelog](CHANGELOG.md) | What changed in each release |

## Privacy

Luxel talks to your lights and plugs on the local network. It contacts the
LIFX cloud only when you turn on LIFX Cloud, and the Tuya cloud only while the
SmartLife Setup wizard fetches device keys. Settings, tokens and keys stay in
a file in the app's config directory. There is more in
[Documentation](docs/DOCUMENTATION.md#privacy).

## AI notice

Luxel is built by a human maintainer who uses generative AI as a development
tool. The maintainer decides what gets built, reviews the results, tests every
release and signs off on everything that ships. The app itself contains no AI
and makes no requests to AI services.

Bug reports and pull requests are welcome whether or not AI tools were
involved, and everything merged is reviewed by a person.

## Contributing

Luxel is maintained by Hyprlab with the help of the open source community.
Bug reports, feature requests, reports on how particular LIFX models and
SmartLife plugs behave, and code are all welcome, and a clear bug report is
often as useful as a patch. **[How to contribute →](docs/CONTRIBUTING.md)**

## Contact & support

- Website: [luxel.hyprlab.co](https://luxel.hyprlab.co)
- Issues: [github.com/hyprlab/luxel/issues](https://github.com/hyprlab/luxel/issues)
- Email: [hyprlab@proton.me](mailto:hyprlab@proton.me)
- Security issues: see [SECURITY.md](docs/SECURITY.md)
- [Buy me a coffee](https://buymeacoffee.com/hyprlab)

## License

Luxel is free software, licensed under the **GNU Affero General Public
License v3.0 or later** ([AGPL-3.0-or-later](LICENSE)).

© 2026 Hyprlab
