# Mathematical methods

## Electrical network

Collapse explicitly connected ideal wires into nets. Fix the reference voltage at zero. Modified nodal analysis solves node voltages and auxiliary branch currents. A resistor contributes +1/R to each incident diagonal and −1/R to the two cross terms. Check the current sum at each node and signed power sum over all ports. For DC, a capacitor is open and an ideal inductor constrains its voltage to zero.

Nonlinear devices are linearized about successive operating points. Check convergence before reporting a value. Small-signal AC uses the converged bias and RMS phasors. For angular frequency ω, capacitor admittance is jωC and inductor impedance is jωL. Complex power is V times conjugate(I). The voltage plot uses 20 log10(|V| / 1 V) in dBV.

## Dynamics and error

Backward Euler approximates capacitor current by C(Vₙ − Vₙ₋₁)/Δt. Trapezoidal integration uses both endpoint derivatives. Halve the step and check the whole trajectory, especially around switching events. Adaptive traces can use different sample times. Tests interpolate the native trace at ngspice times without extrapolation.

For constant dissipation P and ambient temperature Ta, a single isolated thermal body follows T(t) = Ta + P Rth + (T₀ − Ta − P Rth) exp(−t/(Rth Cth)). Temperatures are lumped. A coloured body does not imply a volumetric solution.
