# Eight experiments

Drag a project from assets/examples/alpha into the desktop window. Saved readings are historical. Run a fresh experiment before comparing. Record the input, expected result, measured value and units.

| Project | Procedure | Check |
| --- | --- | --- |
| dc | Run DC with 6 V and 1 kΩ | 6 mA and 36 mW |
| rc | Select C1 and run Transient with zero initial charge | 1 ms time constant, about 3.79 V at 1 ms |
| rlc | Plot C1 after the step | 10 mH, 1 µF and 20 Ω give an underdamped response |
| rectifier | Plot R1 in Transient at 50 Hz for 0.04 s | Positive half cycles and reverse blocking |
| amplifier | Sweep V1 from 0.6 to 1.5 V, measure Q1 collector to emitter | Common-emitter stage, observe inversion and the nonlinear range |
| transformer | Run the embedded lab 16 workbook | Inspect the secondary current of the coupled winding model. This is a separate protocol from DC MNA |
| counter | Open the digital analyzer and run the stored stimuli | 1 MHz clock, reset released after 100 ns, four counter outputs |
| thermal | Start the physical model and inspect R1 on the graph | At 5 V and 82 Ω the initial dissipation is about 0.305 W. Suppress DC to see cooling |

For a graded exercise open Lab → VoltSpace Laboratory, choose a variant, run the experiment and enter your measurements. Save the workbook to resume. Credit VoltSpace contributors under CC BY 4.0 when sharing adapted teaching material.
