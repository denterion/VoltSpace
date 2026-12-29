---
name: Numerical accuracy issue · Расхождение расчётов
labels: bug
about: Compare a solver, model or instrument with a reference
title: "[Numerics] "
---

## Circuit and conventions

Attach a minimal synthetic circuit. Identify ground, probe polarity, current direction and SI units.

## Analysis

Mathematical model, version, backend, device parameters, initial conditions, time or frequency range, integration method and tolerances.

## Comparison

| Quantity and units | Reference | VoltSpace | Absolute error | Relative error if defined |
| --- | --- | --- | --- | --- |

Use absolute error |actual − reference| and divide by |reference| for relative error. Mark relative error undefined for a zero reference. Provide a derivation or a public reference, and the exact ngspice version if applicable.
