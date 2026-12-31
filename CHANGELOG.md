# Changelog

## 0.1.0-alpha.19

- Protect 3D probe placement from clicks through jumpers, leads and labels. Keep wire endpoints accessible.
- Toggle component names in both assembly views. Label backgrounds now use measured text dimensions.

## 0.1.0-alpha.18

- Block 3D probe clicks when a component covers the pointer or the selected socket center.
- Highlight a visible, unoccupied socket on the same physical net without changing the measurement.

## 0.1.0-alpha.17

- Place voltage probes on rotated socket boards without leaving 3D. Reject gaps and ambiguous clicks between holes.
- Move + or COM independently in either view and invalidate the cached DC reading.

## 0.1.0-alpha.16

- Keep DC probe markers and readings visible during mounting preview rotation. Separate overlapping probe labels.
- Separate middle-button pan from left-button rotation in mounting preview.
- Draw value bands, NTC bodies and photoresistor tracks on the board.
- Add native camera orbit capture and a 32-second Russian trailer as a separate download.

## 0.1.0-alpha.15 · Saved DC probes

- Restore both DC probes and the ideal or 10 MΩ input in desktop projects. The assembly panel recomputes voltage on opening.
- Reject probe coordinates outside the board. Omit incomplete pairs for compatibility with older files.

## 0.1.0-alpha.14 · Sensor dividers and DC probes

- Four static resistive sensor presets and two editable 5 V labs. Original uncalibrated sensor entries remain unchanged.
- Click two sockets to measure physical DC voltage. Compare an ideal meter with a 10 MΩ input, reverse leads and detect isolated sockets.

## 0.1.0-alpha.13 · Guided jumper repair

- Follow physical nets across jumpers. Hover a socket to see connected holes, including paths around strip cuts.
- Repair a broken supply rail in a new editable lab. The board can suggest free sockets for reconnecting matching schematic nets. Wiring different nets triggers an advisory.
- Localized assembly diagnostics in Russian and English. Limited the pin hit radius on dense boards to avoid selecting a pin from an adjacent socket.

## 0.1.0-alpha.12 · Split power rails and tri-state inverters

- Choose a split-rail 830 board or rail-free 300 and 630 boards. The existing 830 profile retains continuous rails.
- Diagnose a missing jumper with the editable 9 V divider. Assembly DC follows actual contacts.
- Four additional digital output stages with high-impedance states. Corrected catalog coverage counts in the guide.

## 0.1.0-alpha.11 · Stripboard cuts and digital pulls

- Cut and reconnect individual copper strips on both stripboard sizes. Assembly DC uses the resulting segments. Project storage and history preserve cuts.
- Four digital parts and two editable laboratory circuits. Active drivers take priority over weak pulls. Opposing pulls on a released bus report a conflict.

## 0.1.0-alpha.10 · ESP32, instruments and digital logic

**Alpha 10** · 130 catalog entries, 18 virtual instruments and 18 mounting profiles. New additions include 22 event-driven logic devices and 13 analog presets.

- Open **Laboratory → ESP32 · IO34 · 3.3 V** and run the physical DC check. Expect 2.2 V across R2 with an external 3.3 V supply.
- Choose the true RMS voltmeter under **Laboratory → Instruments** for a generator example. Add the same instrument to your own project from **Tools**.
- ESP32, Mega 2560 and Pi 26 are passive teaching adapters. Firmware execution and MCU input circuits are outside this model.

Added total RMS, peak-to-peak, period, duty cycle, crest factor and dBV readouts with CSV summaries. The generator supports rising and falling ramps.

## 0.1.0-alpha.9 · First circuit, symbols and boards

**Build your first circuit** · [Watch the 95-second lesson](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.9/voltspace-intro.mp4). Open **Help → Video tutorial** and select **Try it** to start a blank 2D sheet.

1. Drag a 5 V DC source and a 1 kΩ resistor onto the sheet. Leave space between the pins.
2. Press W and connect V1 positive to the first pin of R1. Use W twice more to connect V1 negative and the other end of R1 to the same GND node.
3. Choose **Tools → Instruments → Voltmeter**, select V DC and **Measure across… → R1**. Press F5. Expect 5 V across R1 and 5 mA through it.

The release adds passive Uno R3 and Pi 40 breakouts, vector symbols and stacked fractions. The 95 catalog entries include 18 new presets using existing device models.

Fixed the missing pico prefix, case-sensitive MΩ vs mΩ search and the tutorial back button at the end of playback.

## 0.1.0-alpha.8 · Board workbench and video lesson

Choose **Help → Video tutorial** for a one-minute offline lesson with playback controls. [Download MP4](https://github.com/denterion/VoltSpace/releases/download/v0.1.0-alpha.8/voltspace-intro.mp4).

- Press W and enable **Chain wires** in the library. Press Esc to finish.
- In voltage mode, choose **Measure across…** on the voltmeter or DMM to attach both leads to a two-terminal part. Check any branches before disconnecting multiple leads.
- Select Nano or Pico in the mounting window. Changing boards replaces the layout and supports Undo. These passive breakouts supply no power and run no firmware.
- The catalog contains 77 entries including 12 new presets using existing device models.

## 0.1.0-alpha.7 · Recovery snapshots

- Discover recovery snapshots on a background worker at startup and on request.
- Show the 64 most recently modified snapshots, including age and read errors. Previously directory order could hide the newest files.
- Keep the previous list when opening the working directory fails. Recheck the archive when opening a copy.

## 0.1.0-alpha.6 · Multi-file drag and drop

- Open up to ten dropped project files as independent copies, including uppercase extensions. Previously only the first matching file opened.
- Read local archives, backups and recovery snapshots on the cancellable worker in the editor and on the welcome screen.
- Update recent projects only after successfully opening a local file or saving a copy.

## 0.1.0-alpha.5 · Background tab loading

- Reopen previous tabs on a background worker with a file counter, current filename and cancellation via Escape or the Cancel button.
- Discard the whole pending batch on cancellation. Report unreadable files while keeping valid projects on completion.
- Open saved archives stopped without running a DC solve during document creation.

## 0.1.0-alpha.4 · Workspace and wire spacing

- Reopen up to ten local projects from the welcome screen, retaining tab order and the active file. Missing or invalid projects are reported individually.
- Avoid neighboring node labels and prefer a one-grid gap between parallel wire runs. Right-angle crossings remain electrically independent.
- Added six regression tests covering routing, isolation, partial tab recovery, selection and index validation.

## 0.1.0-alpha.3 · Wire routing and measurements

- Added orthogonal routing around symbols, preview on hover and rerouting with undo. Manual bends are preserved when connecting leads.
- Improved RMS, cursor interpolation, frequency stability checks and missing CSV readings. Moved FFT into background acquisition.
- Integrated community branding, contribution guides and Markdown checks (#1).
- Updated export fonts and compression (#3, #4). Use Bevy's mesh topology and check WGSL against wgpu 31 in tests (#2).

## 0.1.0-alpha.2 · Windows offline edition

- Added a bilingual first-run experiment using the live divider solver. Skip it or replay it from Help.
- Added six teaching components, multi-word nominal search, DC filtering and a filter reset.
- Fixed library reload reverting the preview to the first resistor.
- Added a bilingual offline setup with folder selection, an optional shortcut and launch on completion. Windows packages enforce a 1.5 GB installation budget.

## 0.1.0-alpha.1 · First public preview

- Edit one circuit in a schematic and a 3D workspace. Save projects with checked resources, backups and recovery snapshots.
- Run native DC, AC and transient solvers, inspect instrument traces and use an optional ngspice process for comparison.
- Explore event-driven logic, thermal networks, fields and physical mounting in limited teaching scenarios.
- Open eight portable examples and 20 built-in laboratory exercises.
- Reuse the bias point within a frequency sweep. Check transient samples against ngspice throughout the interval.
- Ship offline documentation, dependency notices, packaging scripts and checksum verification.

Project container version 1 carries project schema 5. Keep original files when migrating older JSON projects. This release makes no forward compatibility guarantee.
