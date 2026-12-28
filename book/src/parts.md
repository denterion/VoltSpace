# Create a component

Create a components directory in the working folder. Copy assets/components/r470.example.json and assets/models/axial.glb there. Change the part ID to lab.r680, nominal to 680, and both display names to describe the new value. Keep the model Resistor, unit Ω and two pins. Update the documentation, provenance and license before distribution.

Restart the application. Search for lab.r680, place the part and connect it across a 6.8 V source with a reference node. Check for 10 mA and 68 mW. For a procedural case remove the top-level asset field and its preceding comma.

The catalog model selects implemented equations. A formula string documents the part and cannot introduce a new solver. Validate pin order and supported limits independently of the appearance.
