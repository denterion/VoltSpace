# Architecture

The core and circuit crates define identifiers, terminals, nodes, parameters and results. The project crate owns persistent state and independent 2D and 3D layouts. A view projects domain IDs onto render entities. Wiring belongs to the circuit.

The API Session applies commands and holds undo history. Route an edit through the session, invalidate dependent measurements, then refresh both views. Never keep a Bevy entity ID in a saved circuit.

The application starts Bevy. The editor owns per-tab workbenches. Render produces geometry, diagrams and overlays. The solver works without a window. The SPICE adapter uses a separate process. Instruments can expand a circuit before solving. Labs use the same domain types. The physics crate holds thermal and field models.

A frequency sweep prepares its operating point once. Editing invalidates that preparation. Do not retain it across projects or reuse the numerical LU factors when frequency changes.
