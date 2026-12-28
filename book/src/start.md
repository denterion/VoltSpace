# User guide

Run the application from a writable folder with a graphics driver supporting Vulkan or DirectX 12. On Windows open VoltSpace.exe. On Linux start ./voltspace under X11 or XWayland. Select EN or RU at the top. Lesson text is in Russian.

## Measure a divider

1. Open the voltage divider. Start simulation. Select R2 and inspect the voltage between its terminals.
2. Enter 1000 Ω for R2 and apply. A 9 V ideal supply feeding two equal resistors should give 4.5 V across each.
3. Switch between 2D and 3D. Move a component with M and rotate with R. Use W to connect pins. Wire intersections do not create junctions. Press F1 for the shortcut list.
4. Save As using a simple name such as divider_test. Reopen with Ctrl+O from the same directory. Check both the resistance and the connections.

## Recover a session

Use File → Recovery in the original working directory. Save a recovered tab under a new name. A .bak may hold the previous valid document. Keep backups before upgrading. An opened archive starts stopped. For fresh measurements run the calculation again.

See [eight experiments](labs.md) for time and frequency examples.
