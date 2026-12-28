# Develop extensions

Start with crates/voltspace-api/examples/extension.rs. Run `cargo run --locked -p voltspace-api --example extension` from the source checkout. It registers a trusted instrument, creates a 2 kΩ resistor and evaluates conductance. The expected value is 0.0005 S.

Implement Extension with a stable ID, API_VERSION, kind and evaluate. Read the selected UUID through Context. Check the component type and validate units before returning Output. Reject unsupported inputs. Register trusted code explicitly when building the host.

Use JSON component definitions or laboratory tasks for data exchange. Native modules do not load from projects. The registry does not provide process isolation, a stable dynamic library ABI or a WASM runtime.
