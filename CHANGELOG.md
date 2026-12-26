# Changelog

## 0.2.0

- **Fixed: every cutoff was off by a factor of two.** `design_lowpass(n, 0.25, w)` cut at
  half of Nyquist instead of a quarter. If you halved your cutoffs to work around this,
  undo that. Coefficients from all designs change.
- Breaking: designs return `Result<_, FilterError>` instead of panicking.
- `design_bandstop` is exported at the root.
- `compute_3db_frequency` returns NaN when there is no -3 dB point.
- Licence field is MIT, matching the LICENSE file.
