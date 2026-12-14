# Features

Everything Luxel does. The [README](../README.md) has the short version, and
[DOCUMENTATION.md](DOCUMENTATION.md) covers setting things up.

## LIFX lights

- Local control, no cloud needed: bulbs are discovered directly on your
  Wi-Fi or LAN using the LIFX UDP protocol (port 56700) and controlled with
  millisecond latency.
- Isolated IoT networks are supported: if your bulbs live on a separate
  subnet or VLAN where broadcast discovery can't reach them, list their
  subnets in Settings (see [Isolated networks](DOCUMENTATION.md#isolated-networks)).
- Optional LIFX Cloud support: add a personal access token in Settings to
  list and control lights through the cloud, for example when you're on a
  different network. When a bulb is reachable both ways, local control is
  always preferred (see [LIFX Cloud](DOCUMENTATION.md#lifx-cloud)).
- Per-bulb power switch, brightness slider, and a Colors/Whites mode toggle.
  Colors shows a LIFX-style hue and saturation wheel (white at the center,
  colors toward the rim) plus an RGB hex entry (`#RRGGBB`). Whites shows a
  color temperature (warmth) slider with a typed kelvin entry (1500 to
  9000 K) and the live LIFX shade name (Incandescent, Daylight and so on).
- Live state polling, so changes made elsewhere (the phone app, a physical
  switch) show up automatically.
- Bulbs go insensitive when unreachable.

## SmartLife plugs

- SmartLife/Tuya smart plugs that use the Tuya local protocol are controlled
  locally over TCP port 6668, including across subnets and VLANs.
- The built-in SmartLife Setup wizard (in Settings) fetches the per-device
  local key Tuya requires once from the Tuya cloud, then finds the devices on
  your network automatically. No terminal is needed (see
  [SmartLife plugs](DOCUMENTATION.md#smartlife-plugs)).
- Importing a [tinytuya](https://github.com/jasonacox/tinytuya)
  `devices.json` remains as a fallback, and devices can also be entered by
  hand in Settings.
- Protocol versions 3.3, 3.4 and 3.5 are supported, with automatic
  detection.
- Plugs show a power switch (no color controls), join rooms and scenes, and
  count into the room and All Lights switches.
- A plug that gets a new IP address from the router is found again on its
  own, including on another subnet, and reconnects without a manual rescan.

## Rooms

- Bulbs are grouped into room sections, from their LIFX group by default.
  Any bulb can be assigned to a different or new room from its Room field.
- Every room header has a color button (wheel and warmth), a power switch
  and a brightness slider. The color controls slide down inside the card.
- An All Lights row applies the same controls to the whole house at once.
- Rooms collapse and expand, and a room's color chip blends the colors of the
  lights in it.

## Scenes

- Save the current state of your lights under a name and restore it with
  one click, choosing exactly which lights each scene includes.
- Scenes can be updated, renamed and deleted.
- Scenes are stored locally, so they work without any cloud account.
- Scenes can be exported to a JSON file and imported back, to share them
  between machines or keep a backup. Importing replaces scenes with matching
  names and adds the rest.

## Interface

- Each device's subtitle shows how it is connected and by which vendor (for
  example "Local · LIFX"). It can be turned off in Settings, Interface;
  offline devices always say so.
- An info button next to each device's power switch shows its details: MAC
  address, IP, product and firmware for LIFX, and device ID, protocol, state
  and raw data points for SmartLife plugs. Everything is copyable.
- Keyboard shortcuts:

  | Action | Shortcut |
  | --- | --- |
  | Rescan for lights | Ctrl+R |
  | Settings | Ctrl+, |
  | Keyboard shortcuts | Ctrl+? |
  | Quit | Ctrl+Q |
