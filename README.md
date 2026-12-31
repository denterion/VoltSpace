![VoltSpace — Open Source 2D/3D Circuit Simulator. See electricity. Understand physics.](assets/branding/banner.svg)

**Build your first circuit** · [Watch the 95-second lesson](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/voltspace-intro.mp4). Open **Help → Video tutorial** and select **Try it** to start a blank 2D sheet.

1. Drag a 5 V DC source and a 1 kΩ resistor onto the sheet. Leave space between the pins.
2. Press W and connect V1 positive to the first pin of R1. Use W twice more to connect V1 negative and the other end of R1 to the same GND node.
3. Choose **Tools → Instruments → Voltmeter**, select V DC and **Measure across… → R1**. Press F5. Expect 5 V across R1 and 5 mA through it.

**Alpha 19** · 142 catalog entries, 18 virtual instruments and 21 mounting profiles.

[Watch the trailer · Russian titles · 32 s](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.16/VoltSpace-Alpha16-Trailer-RU.mp4)

- Toggle **Labels** to hide component names on the board. Probe tags stay visible.
- In 3D, jumpers, leads and labels block clicks through to unrelated sockets. You can still probe the conductor’s own contacts.
- In 3D, clicking a component body leaves the probes in place. A cyan ring marks the nearest visible free socket on the same electrical net when available. Click that socket or rotate the board.
- Select **Probes · V DC** in Physical assembly. In 3D, click two sockets for + and COM. Drag to rotate and use the wheel to zoom.
- Under **Move**, select **+** or **COM** to move just that lead. **Pair** starts a new pair on the next click. Right-click to reset.
- Clicks in the board gap or halfway between sockets in 3D leave the measurement unchanged.

**Draw a schematic, wire it in 3D and measure the same circuit offline.**

**[Download](#download)** · [Documentation](book/src/SUMMARY.md) · [Getting Started](#getting-started) · [Contributing](CONTRIBUTING.md) · [Roadmap](ROADMAP.md) · [Русский](README.ru.md)

[![Alpha](https://img.shields.io/badge/status-Alpha-4285F4)](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.19)
[![Build status](https://github.com/denterion/VoltSpace/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/denterion/VoltSpace/actions/workflows/ci.yml)
[![GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-151D29)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-151D29)](Cargo.toml)
[![Windows x64](https://img.shields.io/badge/Windows-x64-151D29)](RELEASE_NOTES.md)
[![Linux experimental](https://img.shields.io/badge/Linux-experimental-151D29)](RELEASE_NOTES.md)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-23718A)](CONTRIBUTING.md)

![Wired LED circuit in the 3D editor with branch currents, component properties and a measurement trace](docs/ui/studio-flow.png)

## Why VoltSpace?

Engineering knowledge should be accessible to everyone. A student can follow a wire from the schematic to the bench, an instructor can share the experiment and an engineer can check the solver against a hand calculation. The models and lessons are open so you can inspect the assumptions and adapt the experiment for your classroom.

## Features

**Verified** covers the specific cases in the [test matrix](VERIFICATION.md). **Experimental** tools have [model limits](LIMITATIONS.md). **Planned** work appears below.

| Tool | In this alpha |
| --- | --- |
| [2D schematic editor](docs/SCHEMATIC.md) | Verified · Route wires and distinguish crossings from junctions. |
| [Interactive 3D workspace](docs/3D.md) | Verified · Move and rotate parts without disturbing the sheet layout. |
| [Electrical simulation](docs/ANALYSIS.md) | Verified · DC node voltages, small-signal AC and transient response. |
| [Virtual instruments](docs/INSTRUMENTS.md) | Verified · Measure voltage and see how meter loading changes it. |
| [Physical visualization](docs/VISUALIZATION.md) | Experimental · Explore current paths, heating and electromagnetic field sections. |
| [Educational labs](docs/LABORATORY.md) | Verified · 20 Russian-language exercises with three variants each. |
| [Open project format](docs/VOLTSPACE.md) | Verified · Save and reopen versioned `.voltspace` files. |
| [Offline first](book/src/start.md) | Run locally with bundled examples and help. No account required. |

Some parts have geometry only. SPICE and KiCad exchange cover subsets. Check results independently before making engineering decisions.

## Gallery

| Schematic and layout | RLC step response |
| --- | --- |
| ![Voltage divider in linked 2D and 3D views](docs/ui/split.png) | ![Damped oscillation of capacitor voltage](docs/ui/alpha-rlc.png) |
| **Oscilloscope** | **Thermal experiment** |
| ![Four traces on the virtual oscilloscope](docs/ui/bench.png) | ![Resistor temperatures on the board and a heating curve](docs/ui/thermal.png) |

[More captures](docs/ui) · [Руководство на русском](docs/GUIDE.ru.md) · [Interface design](DESIGN.md)

## Download

**[VoltSpace Windows 0.1.0-alpha.19](https://github.com/denterion/VoltSpace/releases/tag/v0.1.0-alpha.19)** · [SHA256SUMS](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/SHA256SUMS) · [Installation and platform checks](RELEASE_NOTES.md)

- **Windows x64 · 0.1.0-alpha.19** · [Portable ZIP](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/VoltSpace-0.1.0-alpha.19-windows-x64-portable.zip) / [Setup](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.19/VoltSpace-0.1.0-alpha.19-windows-x64-setup.exe). Vulkan or DirectX 12. Unsigned. Extract to a writable folder and run `VoltSpace.exe`, or install into an empty directory.
- **Linux x86-64 · 0.1.0-alpha.1 (experimental)** · [SHA256SUMS](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.1/SHA256SUMS) · [tar.gz](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.1/VoltSpace-0.1.0-alpha.1-linux-x64.tar.gz) / [AppImage](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.1/VoltSpace-0.1.0-alpha.1-linux-x64.AppImage). glibc ≥ 2.35, X11/XWayland, libxkbcommon-x11, Vulkan. Run `./voltspace` after extraction. Physical GPUs and direct FUSE mounting remain untested on Linux.

Compare the file digest with SHA256SUMS using PowerShell’s `Get-FileHash` or Linux’s `sha256sum`. Save copies of bundled examples outside the install folder before uninstalling. Offline help lives in `manual/index.html`.

## Getting Started

**First measurement.** In Windows Alpha 19, use **Help → First experiment** to replay the tutorial. In the editor, choose EN and open the voltage divider. With 9 V across 1 kΩ and 2 kΩ, expect 6 V at OUT. Change R2 to 1 kΩ, apply and rerun DC. Did OUT fall to 4.5 V? Try the [eight examples](assets/examples/alpha) with the [experiment guide](book/src/labs.md).

**From source.** Install [Rust and system dependencies](CONTRIBUTING.md#setup) first.

```sh
git clone https://github.com/denterion/VoltSpace.git
cd VoltSpace
cargo run --locked -p voltspace-app
```

## Architecture

The Rust editor uses egui for controls and Bevy with wgpu for rendering. Both views share one project. The native f64 solver uses modified nodal analysis and runs without a window. Arrows show selected crate dependencies.

```mermaid
flowchart TD
    app --> editor
    editor --> render["render · 2D / 3D"]
    editor --> api
    api --> project
    editor --> solver
    project --> circuit
    solver --> circuit
```

[Developer guide](book/src/develop.md) · [Crate map](ARCHITECTURE.md) · [Benchmarks](PERFORMANCE.md)

## Roadmap

**Alpha 19 for Windows** finds recovery snapshots in the background. Choose **File → Recovery → Refresh list** to see the 64 most recent snapshots, newest first. Saved circuits open with simulation stopped. **Planned next** are clean Windows VM and scaling checks and a Linux package with the updated catalog. Longer term, the project aims to validate more device models and thermal profiles against measurements.

[Roadmap](ROADMAP.md) · [Known issues](KNOWN_ISSUES.md) · [Changelog](CHANGELOG.md)

## Help Build VoltSpace

We welcome Rust developers, electrical engineers, numerical methods researchers, 3D artists, technical writers, educators, translators and testers. A clearer lesson or a reproducible measurement is a valuable first contribution.

[Contributing](CONTRIBUTING.md) · [Community](docs/COMMUNITY.md) · [Issues](https://github.com/denterion/VoltSpace/issues) · [Pull requests](https://github.com/denterion/VoltSpace/pulls) · [Good first issues](https://github.com/denterion/VoltSpace/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) · [Task ideas](docs/COMMUNITY_TASKS.md) · [Handbook](book/src/SUMMARY.md)

## License

Code and original graphics — [GPL-3.0-only](LICENSE). VoltSpace Laboratory — [CC BY 4.0](THIRD_PARTY_NOTICES.md). [Security](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md)

---

> Engineering software should be accessible.
>
> Knowledge should be shared.
>
> Anyone should be able to learn, build, and contribute.
