<div align="center">

<img src="assets/icon.svg" width="96">

# Harmony

scales, chords and voicings on piano and guitar

| <img src="assets/screenshots/piano.jpg" width="420"> | <img src="assets/screenshots/guitar.jpg" width="420"> |
|:---:|:---:|
| *piano* | *guitar* |

</div>

## · audio dependencies

| distro          | command                                      |
| --------------- | -------------------------------------------- |
| arch based      | `sudo pacman -S alsa-lib pkg-config`         |
| debian / ubuntu | `sudo apt install libasound2-dev pkg-config` |
| fedora          | `sudo dnf install alsa-lib-devel pkg-config` |
| opensuse        | `sudo zypper install alsa-devel pkg-config`  |

## · install

grab `harmony.AppImage` from [releases](https://github.com/lorediggia/harmony/releases) 

```bash
chmod +x harmony.AppImage && ./harmony.AppImage
```

## · build from source

```bash
git clone https://github.com/lorediggia/harmony.git
cd harmony
cargo run --release
```
