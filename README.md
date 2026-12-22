<p align="center">
  <img src="assets/rusty-calculator.png" width="80" alt="">
</p>

<h1 align="center">Rusty Calculator</h1>

<p align="center">
  The Windows XP Calculator, rebuilt in Rust for fun.<br>
  Standard and Scientific modes for macOS, Linux and Windows.
</p>

<p align="center">
  <a href="https://rust-lang.org/"><img alt="Rust 2024 edition" src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust&amp;logoColor=white"></a>
  <a href="https://docs.rs/eframe/0.33.3/eframe/"><img alt="egui 0.33" src="https://img.shields.io/badge/egui-0.33-1659b7"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/License-MIT-257044"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#desktop-setup">Desktop setup</a> ·
  <a href="#references">References</a>
</p>

<p align="center">
  <img src="assets/standard-mode.png" alt="Rusty Calculator in Standard mode showing 0">
</p>

## Quick start

Install [stable Rust and Cargo](https://rust-lang.org/tools/install/), then run this from the project directory:

```sh
cargo run --locked
```

The app needs OpenGL and a graphical desktop. On Linux, you can use X11 or Wayland.

**Try `2 + 3 * 4 =` in both modes.** Switch modes from the **View** menu. The same keys give different answers, just like on XP.

| Mode | Result | Why? |
| --- | ---: | --- |
| Standard | `20` | Each operation runs immediately: `(2 + 3) × 4`. |
| Scientific | `14` | Multiplication comes first: `2 + (3 × 4)`. |

## Using the calculator

- **Correct an entry.** Press `CE` to replace the current number or `C` to start over. Both keep the number in memory.
- **Add a percentage.** In Standard mode, `72 + 5 %` shows `3.6`, the amount to add. Press `=` for `75.6`.
- **Take a square root.** Use `sqrt` in Standard mode. In Scientific mode, enter `9`, select `Inv`, then press `x^2` to get `3`.
- **Average a list.** In Scientific mode, press `Sta` to open the Statistics Box. Enter `1 Dat 2 Dat 3 Dat`, then press `Ave` for `2`.

## Shortcuts

| Keys | Action |
| --- | --- |
| <kbd>Alt</kbd> + <kbd>1</kbd> or <kbd>2</kbd> | Switch to Standard or Scientific |
| <kbd>Enter</kbd> | Calculate the result. Press again to repeat the operation. |
| <kbd>Esc</kbd> / <kbd>Delete</kbd> / <kbd>Backspace</kbd> | Clear the calculation / clear the entry / remove one digit |
| <kbd>F9</kbd> | Change the sign |
| <kbd>Ctrl</kbd> + <kbd>L</kbd> / <kbd>R</kbd> / <kbd>M</kbd> / <kbd>P</kbd> | Clear memory / recall / store / add to memory |
| <kbd>F5</kbd> / <kbd>F6</kbd> / <kbd>F7</kbd> / <kbd>F8</kbd> | Select hexadecimal / decimal / octal / binary in Scientific mode |
| <kbd>S</kbd> / <kbd>O</kbd> / <kbd>T</kbd> | Apply sine / cosine / tangent to the displayed number in Scientific mode |
| <kbd>F1</kbd> | Open Help Topics |

## Desktop setup

Build on the target operating system. Expand the instructions below to get the app icon in your desktop’s launcher.

<details>
<summary><strong>macOS · Finder and Dock</strong></summary>

With [cargo-bundle](https://github.com/burtonageo/cargo-bundle) installed, build and open the `.app` bundle:

```sh
cargo bundle --release --format osx
open "target/release/bundle/osx/Rusty Calculator.app"
```

</details>

<details>
<summary><strong>Windows · Explorer and shortcuts</strong></summary>

Use the MSVC Rust toolchain and the Windows SDK resource compiler:

```powershell
cargo build --release --locked
```

The icon is embedded in `target/release/rusty-calculator.exe`.

</details>

<details>
<summary><strong>Linux · X11 and Wayland</strong></summary>

Make sure `~/.local/bin` is on your desktop session’s `PATH`. Build and install the binary, desktop entry and icon for your user:

```sh
cargo build --release --locked
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 target/release/rusty-calculator "$HOME/.local/bin/rusty-calculator"
install -Dm644 packaging/linux/rusty-calculator.desktop "$data/applications/rusty-calculator.desktop"
install -Dm644 assets/rusty-calculator.png "$data/icons/hicolor/256x256/apps/rusty-calculator.png"
```

</details>

## What to read next

| I want to… | Start here |
| --- | --- |
| See how the XP controls are drawn | [Design notes](DESIGN.md) · [Luna controls](src/luna.rs) |
| Follow a keypress through a calculation | [Keyboard input](src/input.rs) · [Calculator state](src/calculator.rs) · [Evaluation](src/operation.rs) |
| Check the scientific formulas | [Scientific functions and tests](src/science.rs) |
| Test a sequence of keys | [Example sequences](tests/sequences.rs) · Run `cargo test --locked` without a display. |

## References

| Source | What it helped reproduce |
| --- | --- |
| [Guidebook Gallery: Windows XP Professional Calculator](https://www.guidebookgallery.org/pics/gui/applications/office/calculator/winxppro.png) | Standard keypad layout, spacing and colors |
| [ReactOS Calculator dialog](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/base/applications/calc/lang/en-US.rc#L5-L147) | A cross-check for the Scientific keypad, not an original XP screenshot |
| [Microsoft KB 132984](https://ftp.zx.net.nz/pub/archive/ftp.microsoft.com/MISC/KB/en-us/132/984.HTM) | Why `500 × 5 % =` gives `12500` on XP |
| [Raymond Chen: How does the calculator percent key work?](https://devblogs.microsoft.com/oldnewthing/20080110-00/?p=23853) | How `%` replaces the second operand before `=` finishes the calculation |

**Differences from XP:** Whole numbers display as `42`, not `42.`. Decimal results show up to 32 significant digits. Some scientific functions use floating-point math with roughly 15 significant digits, so rounding and errors at extreme values can differ.

## License

[MIT](LICENSE) © Rusty Calculator contributors. This is an unofficial project, not affiliated with Microsoft.
