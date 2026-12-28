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
