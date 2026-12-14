# Documentation

Setting Luxel up for your network and devices. What the app does is in
[FEATURES.md](FEATURES.md), and installing it is in
[INSTALLING.md](INSTALLING.md).

- [LIFX lights on the local network](#lifx-lights-on-the-local-network)
- [Isolated networks](#isolated-networks)
- [LIFX Cloud](#lifx-cloud)
- [SmartLife plugs](#smartlife-plugs)
- [Where settings are kept](#where-settings-are-kept)
- [Sandbox permissions](#sandbox-permissions)
- [Privacy](#privacy)

## LIFX lights on the local network

LIFX bulbs on the same network as your computer need no setup. Luxel
broadcasts a discovery probe on UDP port 56700 every 10 seconds and polls
each bulb's state every 3 seconds, so bulbs appear on their own and changes
made elsewhere show up. Ctrl+R rescans straight away.

## Isolated networks

If your bulbs live on a separate subnet or VLAN where broadcast discovery
can't reach them, list their subnets in Settings (for example
`192.168.20.0/24`). Each configured subnet gets a directed-broadcast probe
plus a unicast sweep of every host address (up to a /22), which routes across
VLANs. Your router's firewall must allow traffic from this machine to the IoT
network on UDP port 56700.

## LIFX Cloud

Add a personal access token (from <https://cloud.lifx.com/settings>) in
Settings to list and control lights through the cloud, for example when
you're on a different network. Both backends report bulbs keyed by serial
number, so a bulb seen both ways is one row, and commands go over the LAN
whenever the bulb is locally reachable, falling back to the cloud.

## SmartLife plugs

Plugs that use the Tuya local protocol (the SmartLife app) are controlled
locally over TCP port 6668, including across subnets and VLANs. Tuya encrypts
local control with a per-device local key that has to be fetched once from
the Tuya cloud.

The SmartLife Setup wizard in Settings walks through the whole process:

1. Creating a free Tuya developer account.
2. Linking the SmartLife app to it.
3. Fetching every device's ID and local key straight from the Tuya Cloud API,
   in the app.
4. Locating the devices on your network. Each device is identified by its own
   key, so the scan works across routed subnets where broadcasts can't.

After setup, control never touches the cloud again. Importing a
[tinytuya](https://github.com/jasonacox/tinytuya) `devices.json` remains as a
fallback, and devices can also be entered by hand in Settings. Protocol
versions 3.3, 3.4 and 3.5 are supported, with automatic detection; the
protocol itself is described in [tuya-protocol.md](tuya-protocol.md).

## Where settings are kept

Settings, rooms, scenes and devices are kept in one file, `config.json`:

- In the Flatpak: `~/.var/app/co.hyprlab.Luxel/config/luxel/config.json`.
- Outside the Flatpak: `~/.config/luxel/config.json`.

## Sandbox permissions

The Flatpak asks for:

- `--share=network`: required both for LAN UDP discovery and control and for
  the optional cloud APIs.
- Wayland (with X11 fallback) and DRI for rendering.

Nothing else: no host filesystem access.

## Privacy

Luxel sends no telemetry or analytics. It talks to your lights and plugs on
the local network, to the LIFX HTTP API (`api.lifx.com`) only when LIFX Cloud
is turned on, and to the Tuya Cloud API only while the SmartLife Setup wizard
fetches device keys. The LIFX token, the Tuya credentials and the device keys
are stored in the settings file above.
