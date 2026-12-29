# VoltSpace

**An offline circuit workbench for Windows and Linux.** Draw a schematic, inspect the same circuit in 3D and compare the results with an analytical prediction. Built with Rust, Bevy, wgpu and egui. Free software under GPL-3.0-only. No account, telemetry or network service is required to run it.

[Download 0.1.0-alpha.2](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.2) · [Русский](README.ru.md) · [Handbook](book/src/start.md) · [Examples](assets/examples/alpha) · [Contribute](CONTRIBUTING.md)

![A simulated RLC step response with the capacitor voltage plotted over four milliseconds](docs/ui/alpha-rlc.png)

## Install the alpha

[Download Windows setup](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.2/VoltSpace-0.1.0-alpha.2-windows-x64-setup.exe) · [Linux packages from Alpha 1](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.1)

Alpha 2 for Windows includes an optional first-run experiment, 65 parts, a DC filter and multi-word search. Try `ceramic 100nF`. Setup works offline.

Use the [release assets](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.2). Check the downloaded filename and SHA-256 against the release checksums with `Get-FileHash <file>` in PowerShell or `sha256sum <file>` on Linux. Keep a backup of important work.

- **Windows x64** · Extract the portable ZIP to a writable folder and run `VoltSpace.exe`, or run the unsigned per-user setup program in a new directory. No administrator access is required.
- **Linux x86-64** · Extract the tarball with `tar -xzf VoltSpace-0.1.0-alpha.1-linux-x64.tar.gz`, enter the extracted directory and run `./voltspace`. Use a recent distribution with X11 or XWayland, libxkbcommon-x11 and a working Vulkan driver. See [platform status](RELEASE_NOTES.md).
- **Linux AppImage** · Run `chmod +x VoltSpace-0.1.0-alpha.1-linux-x64.AppImage`, then `./VoltSpace-0.1.0-alpha.1-linux-x64.AppImage`. Without FUSE use `./VoltSpace-0.1.0-alpha.1-linux-x64.AppImage --appimage-extract` followed by `./squashfs-root/AppRun`. This launcher writes projects and settings under `$XDG_DATA_HOME/voltspace`, defaulting to `~/.local/share/voltspace`. For permanent access to the manual and examples use the extracted directory.
- **Offline help** · Open `manual/index.html` in the extracted or installed directory. The working directory holds projects, preferences and recovery snapshots. Save your work before moving or upgrading the application.

## Your first measurement

Click **EN** to switch languages. Open the divider and select R2. With a 9 V supply, R1 = 1 kΩ and R2 = 2 kΩ, OUT should read 6 V. Set R2 to 1 kΩ, apply and run DC again. Both resistors now drop 4.5 V. Use Undo to restore the previous circuit.

For the waveform above choose **Lab → RLC**. For your own project use **Simulation → Circuit analysis**. Drag any of the [eight sample projects](assets/examples/alpha) onto the window and follow the [experiment guide](book/src/labs.md). Press F1 for shortcuts.

## What you can try

| Area | Available in this alpha |
| --- | --- |
| Editing | Linked schematic and 3D views with independent placement, wire routing, undo and redo |
| Electrical analysis | Native f64 modified nodal analysis, DC operating point, DC and parameter sweeps, small-signal AC and transient analysis |
| Experiments | Virtual instruments, four-state digital logic, breadboards, two-layer PCB experiments, thermal and field demonstrations |
| Teaching | 20 Russian-language laboratory exercises with variants and measurement reports |
| Exchange | Versioned .voltspace containers, a documented SPICE subset, CSV and schematic SVG/PNG |

![VoltSpace 3D laboratory with a wired LED circuit](docs/ui/studio-led.png)

## Build from source

Install [Rust](https://rustup.rs/) with Cargo. The project is tested with Rust 1.101.0. On Windows use MinGW-w64 with the GNU toolchain or Visual Studio C++ Build Tools and a Windows SDK with MSVC. On Ubuntu install the X11 development packages first.

```sh
sudo apt-get install g++ pkg-config libx11-dev libxkbcommon-dev libxkbcommon-x11-0 libudev-dev
```

```sh
git clone https://github.com/denterion/VoltSpace.git
cd VoltSpace
git checkout v0.1.0-alpha.2
cargo run --release --locked -p voltspace-app
```

Building initially needs access to the locked crates. With the dependencies cached, add `--offline`. To compare with ngspice set `VOLTSPACE_NGSPICE` to an absolute path to a trusted console binary before running Cargo. External comparisons otherwise appear as ignored tests.

## Scope and next steps

The catalog includes visual models without electrical solvers. Check the [verification matrix](VERIFICATION.md) and [limitations](LIMITATIONS.md) before relying on results. SPICE and KiCad support are partial. Thermal limits are illustrative unless independently characterized. PCB output has no manufacturing qualification. Use independent checks for engineering decisions.

Next priorities include numerical conditioning, switching transients, keyboard accessibility and native Linux testing. See the [roadmap](ROADMAP.md), [known issues](KNOWN_ISSUES.md), [benchmarks](PERFORMANCE.md) and [changelog](CHANGELOG.md). Contributions in English and Russian are welcome.

[Code license](LICENSE) · [Third-party notices and teaching materials](THIRD_PARTY_NOTICES.md) · [Security](SECURITY.md) · [Community guidelines](CODE_OF_CONDUCT.md)
