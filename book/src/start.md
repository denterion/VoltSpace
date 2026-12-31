# User guide

<video controls preload="metadata" width="100%" src="voltspace-intro.mp4"></video>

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

Run the application from a writable folder with a graphics driver supporting Vulkan or DirectX 12. On Windows open VoltSpace.exe. On Linux start ./voltspace under X11 or XWayland. Select EN or RU at the top. Lesson text is in Russian.

## Measure a divider

On first start, follow **First experiment**. The highlighted resistor is R2. Click Next, then choose 1 kΩ below the live diagram. Check that the calculated OUT voltage is 4.5 V. Choose Open circuit to take that value into the editor. Skip or Esc hides the walkthrough. To repeat it use Help → First experiment.

1. Open the voltage divider. Start simulation. Select R2 and inspect the voltage between its terminals.
2. Enter 1000 Ω for R2 and apply. A 9 V ideal supply feeding two equal resistors should give 4.5 V across each.
3. Switch between 2D and 3D. Move a component with M and rotate with R. Use W to connect pins. Wire intersections do not create junctions. Press F1 for the shortcut list.
4. Save As using a simple name such as divider_test. Reopen with Ctrl+O from the same directory. Check both the resistance and the connections.

## Recover a session

In builds after Alpha 3, choose **Reopen previous tabs** on the welcome screen to open up to ten local projects from the last normal exit. Start in the same working directory. VoltSpace restores the saved files in tab order and selects the previously active file when available. It skips missing or damaged files and lists their names. Save imported copies locally to include them. Alpha 5 loads the batch on a background thread. The counter includes skipped files. Choose Cancel or press **Esc** to discard the entire batch after the current file finishes. Your saved files remain unchanged.

Use File → Recovery in the original working directory. Alpha 7 searches in the background. Choose **Refresh list** to rescan. The menu shows up to 64 snapshots ordered by modification time with the newest first. The age comes from the file timestamp. Hover over a disabled read error to inspect the reason. Save a recovered tab under a new name. A .bak may hold the previous valid document. Keep backups before upgrading. An opened archive starts stopped. For fresh measurements run the calculation again.

See [eight experiments](labs.md) for time and frequency examples.

## Open project copies

Drop up to ten `.voltspace` files on the welcome screen or editor in Alpha 6. Uppercase extensions work too. Each file opens as a copy. Save the tabs you want to keep. A damaged archive is reported by filename. If the batch exceeds ten projects, split it into smaller groups. Opening an individual archive, backup or recovery snapshot uses the same cancellable background loader.

## Find a part

Try `ceramic 100nF`, `shunt` or `Schottky` in the library. Toggle DC for parts with a supported operating-point model. Combine this with Favorites. Clear filters if nothing matches. Part ratings are teaching values. For the two threshold diodes the forward slope corresponds to 10 Ω above the knee and the reverse branch has a small leakage conductance.
