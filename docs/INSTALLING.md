# Installing Luxel

Luxel is available for 64-bit Intel/AMD and ARM as a Flatpak, an AppImage, or
a native RPM or Debian package. The downloads are on
[luxel.hyprlab.co](https://luxel.hyprlab.co) and on the
[releases page](https://github.com/hyprlab/luxel/releases). To build it
yourself, see [BUILDING.md](BUILDING.md).

## Flatpak

The Flatpak runs on the shared GNOME runtime from Flathub, so Flathub has to
be enabled; installing Luxel pulls the runtime as well. Install from Luxel's
signed repository, which then updates with `flatpak update` or through GNOME
Software:

```sh
flatpak install --from https://luxel.hyprlab.co/flatpak/co.hyprlab.Luxel.flatpakref
```

Bazaar does not install from a `.flatpakref` file yet. Add the Luxel
repository once, then search for Luxel in Bazaar:

```sh
flatpak remote-add --if-not-exists luxel https://luxel.hyprlab.co/flatpak/luxel.flatpakrepo
```

A full `.flatpak` bundle can also be downloaded and installed directly:

```sh
curl -LO https://github.com/hyprlab/luxel/releases/latest/download/Luxel-$(uname -m).flatpak
flatpak install ./Luxel-$(uname -m).flatpak
```

## Fedora (RPM)

```sh
sudo curl -fsSLo /etc/yum.repos.d/luxel.repo https://luxel.hyprlab.co/rpm/luxel.repo
sudo dnf install luxel
```

## Debian and Ubuntu

```sh
sudo curl -fsSLo /etc/apt/sources.list.d/luxel.sources https://luxel.hyprlab.co/deb/luxel.sources
sudo apt update && sudo apt install luxel
```

The RPM and the Debian package add the luxel.hyprlab.co repository
(`/etc/yum.repos.d/luxel.repo`, `/etc/apt/sources.list.d/luxel.sources`)
themselves, so a package installed from a download also updates with the rest
of the system.

## AppImage

Download `Luxel-x86_64.AppImage` or `Luxel-aarch64.AppImage` from the
[website](https://luxel.hyprlab.co). It carries its own GTK and libadwaita, so
it runs on any distribution, and it updates in place through Gear Lever or
AppImageUpdate.
