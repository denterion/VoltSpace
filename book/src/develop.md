# Developer guide

Install Rust 1.101.0 with rustfmt and Clippy, plus a native linker. On Linux install g++, pkg-config, libx11-dev, libxkbcommon-dev, libxkbcommon-x11-0 and libudev-dev. Windows GNU builds need MinGW-w64. Work from the workspace root.

```sh
cargo run --locked -p voltspace-app
cargo test --locked -p voltspace-labs
cargo test --locked -p voltspace-editor release_examples
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p voltspace-app
```

Set VOLTSPACE_NGSPICE to an absolute, trusted console executable before running tests to include external comparisons. To reproduce a numerical failure, isolate a small circuit, list the reference node, source polarity, units, solver configuration and maximum absolute error. Test malformed inputs and cancellation too.

Build the handbook with mdBook 0.5.4 using `mdbook build book`. The output is book/book/index.html.

## Find the right crate

Read the [architecture](architecture.md) and follow a change from the app through the editor to the API session. Run `cargo tree --locked -p voltspace-editor --depth 1` for direct dependencies. Paths below are relative to the repository root. The full crate names under `crates/` start with `voltspace-`.

### Add a component or model

Follow the [680 Ω resistor walkthrough](parts.md) using `assets/components/r470.example.json`. Check the part ID, pin order, units and model in `crates/voltspace-components/src/import.rs`. For a built-in part review `assets/components/catalog.json` and `tests/catalog.rs`. A display formula alone cannot change the equations.

For a new electrical law, document the equations, valid range and reference measurement in the [methods chapter](math.md). Trace the device through `voltspace-circuit/src/model.rs` and `spec.rs`, then the matrix contributions in `voltspace-solver/src/stamp.rs`. Check `ac.rs` and `transient.rs` separately. Reject unsupported modes explicitly. Test both a valid working point and invalid input.

### Change the interface

Start with `voltspace-editor/src/chrome.rs` for menus, `panels.rs` for properties or `sheet.rs` for schematic interaction. Route project edits through the API session so undo and both projections stay consistent. For colors inspect `voltspace-render/src/schematic.rs`. Check keyboard focus, 1280 × 720, both themes and reopening the document.

Add each label to `assets/localization/en.json` and `assets/localization/ru.json` and the matching field in `crates/voltspace-i18n/src/lib.rs`. The typed dictionary rejects unknown fields. Run `cargo test --locked -p voltspace-i18n` and inspect the longer translation in the editor.

### Test a change and measure its cost

For a numerical regression add a small Rust test to `tests/verification.rs`, registered in `crates/voltspace-labs/Cargo.toml`. Check an analytical result with explicit units and tolerances. Run `cargo test --locked -p voltspace-labs --test verification`. For UI behavior use `crates/voltspace-editor/src/tests.rs`. Keep VOLTSPACE_EXPORT_EXAMPLES unset when checking existing examples.

To time the diode sweep, run the following command on the same machine before and after the change. Record the toolchain, hardware and sample spread. Keep previous baselines.

```sh
cargo bench --locked -p voltspace-labs --features profiling --bench performance -- ac_diode_sweep_121
```

### Work with 3D assets

Compare `assets/models/axial.glb` with its part definition and inspect `crates/voltspace-render/src/models.rs`. Use a small static mesh, keep referenced files beside the definition and review the importer limits. Verify scale, terminal alignment and orientation after rotating the part in 3D. Confirm the schematic connections and DC reading are unchanged. Supply the editable source, author and redistribution terms.
