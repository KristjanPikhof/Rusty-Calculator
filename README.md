# <img src="assets/rusty-calculator.png" width="40" alt=""> Rusty Calculator

An unofficial, open-source rebuild of the Windows XP Calculator, written in Rust for fun. Licensed under [MIT](LICENSE). Not affiliated with Microsoft.

<p align="center">
  <img src="assets/standard-mode.png" alt="Rusty Calculator in Standard mode showing 0">
</p>

## Run

With stable Rust and Cargo, from the project directory:

```sh
cargo run --locked
```

The native GUI uses eframe with OpenGL. On Linux it needs a graphical desktop (X11 or Wayland). Run `cargo test --locked` to test the engine and key sequences without a display.

## Desktop icons

Use `cargo build --release --locked` for a native release build on the target OS. Run packaging commands from the repository root.

- **macOS:** With [cargo-bundle](https://github.com/burtonageo/cargo-bundle) available, run `cargo bundle --release --format osx`. Open `target/release/bundle/osx/Rusty Calculator.app` for the Finder and Dock icon. A standalone command-line binary is not a Finder app bundle.
- **Windows:** Build with the MSVC Rust toolchain and the Windows SDK resource compiler. `target/release/rusty-calculator.exe` includes the icon for Explorer and shortcuts.
- **Linux:** Install the launcher and icon alongside the release binary, especially for Wayland. For a single user with `~/.local/bin` on the desktop session’s `PATH`:

```sh
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 target/release/rusty-calculator "$HOME/.local/bin/rusty-calculator"
install -Dm644 packaging/linux/rusty-calculator.desktop "$data/applications/rusty-calculator.desktop"
install -Dm644 assets/rusty-calculator.png "$data/icons/hicolor/256x256/apps/rusty-calculator.png"
```

## Try it

- **View → Standard** evaluates each step immediately. `2 + 3 * 4 =` gives `20`.
- **View → Scientific** respects precedence. The same keys give `14`. Use `Inv` and `x^2` for square root, or `Sta` and `Dat` to collect statistics.
- Whole numbers display without a trailing decimal point. `CE` clears the current entry and `C` resets the calculation. Neither clears memory.
- **F1** opens Help Topics. **Help → About Rusty Calculator** shows the version and license.

| Keys | Action |
| --- | --- |
| Alt+1 / Alt+2 | Standard / Scientific |
| Enter, Esc, Delete, Backspace | Equals, clear, clear entry, remove digit |
| F9 | Change sign |
| Ctrl+L / R / M / P | Clear / recall / store / add to memory |
| F5 / F6 / F7 / F8 | Hex / Dec / Oct / Bin in Scientific |
| S / O / T | Sine / cosine / tangent of the displayed number |

## Compatibility

The display rounds decimal results to 32 significant digits. Some scientific functions, including trigonometry and logarithms, use floating-point math with roughly 15 significant digits. Extreme values, rounding and error cases can differ from XP.

The percentage tests in `tests/sequences.rs` use [Microsoft KB 132984](https://ftp.zx.net.nz/pub/archive/ftp.microsoft.com/MISC/KB/en-us/132/984.HTM) and [Raymond Chen’s explanation](https://devblogs.microsoft.com/oldnewthing/20080110-00/?p=23853). For example, `500 * 5 %` displays `25`, then `=` multiplies 500 by 25 to give `12500`.
