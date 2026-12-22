# Cliq

<div align="center">
  <img src="./assets/logo.png" width="400" />
</div>

Cliq is a tiny (~2.9 MB) cross-platform Rust autoclicker with global hotkey, right-click, and always on top support. I couldn't find any good autoclickers for Mac (without unnecessary features), so I decided to make my own with the features I needed

Cliq is inherently feature-limited, and is not intended to be a "full-featured" autoclicker—it's designed to be lean. Unless someone requests a feature, then I might add it.

Thanks to [egui](https://github.com/emilk/egui) for the GUI, it looks good on all platforms and respects the system theme.

## Screenshots

I'm too lazy to take screenshots on all platforms, so here's what it looks like on macOS (light/dark mode):

| Light                        | Dark                       |
| ---------------------------- | -------------------------- |
| ![light](./assets/light.png) | ![dark](./assets/dark.png) |

## Installation

### Homebrew (macOS)

```bash
brew install durocodes/tap/cliq
```

This compiles from source and installs `Cliq.app` into `/Applications` (along with the `cliq` CLI binary).

### From source

```bash
git clone https://github.com/DuroCodes/cliq
cd cliq
cargo build --release
```

Then you'll find the binary in `./target/release/cliq`.
