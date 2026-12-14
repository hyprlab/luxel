# Building Luxel

Building Luxel from source. To install a released build, see
[INSTALLING.md](INSTALLING.md).

## Development build

Requires `gtk4-devel` and `libadwaita-devel` (Fedora) or equivalent.

```sh
cargo run
```

Outside the Flatpak, settings are kept in `~/.config/luxel/`.

## Flatpak

Requires the GNOME 50 SDK and the Rust extension:

```sh
flatpak install flathub org.gnome.Platform//50 org.gnome.Sdk//50 \
    org.freedesktop.Sdk.Extension.rust-stable//25.08
```

Then build and install:

```sh
flatpak-builder --user --install --force-clean build \
    build-aux/co.hyprlab.Luxel.json
flatpak run co.hyprlab.Luxel
```

The flatpak builds offline from vendored crate sources. After changing
dependencies in `Cargo.toml`, regenerate the list with:

```sh
./build-aux/regenerate-cargo-sources.sh
```

## RPM, Debian package and AppImage

Requires podman. Each package is built in a container of the oldest
distribution it supports, so the host's own libraries never leak in:

```sh
tools/build-packages.sh             # all three
tools/build-packages.sh rpm         # or one of rpm, deb, appimage
```

The results land in `packaging/out/`:

| Package | Built on | Runs on |
| --- | --- | --- |
| `luxel-<version>-1.fc44.<arch>.rpm` | Fedora 44 | Fedora 44 and later |
| `luxel_<version>-1_<arch>.deb` | Ubuntu 24.04 | Ubuntu 24.04 and later, Linux Mint 22, Debian 13 |
| `Luxel-<arch>.AppImage` | Arch | any distribution; it carries its own GTK and libadwaita |

Each is built for the machine's own architecture. The ARM64 builds, the
Flatpak included, are made on GitHub's arm64 runners by
`.github/workflows/build-arm64.yml` on every tag, and
`tools/import-arm64.sh` signs the Flatpak into `repo/` and collects the
packages.

The RPM and the Debian package add the luxel.hyprlab.co repository
(`/etc/yum.repos.d/luxel.repo`, `/etc/apt/sources.list.d/luxel.sources`), so
they update with the rest of the system. The AppImage updates in place
through Gear Lever or AppImageUpdate.
