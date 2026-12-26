# fir-filter

Finite impulse response (FIR) filter design in pure Rust.

## Features

- **Windowed sinc design** for lowpass, highpass, bandpass, and bandstop filters
- **Window functions**: Hamming, Hann, Blackman, Rectangular
- **Frequency response** computation and magnitude analysis
- **Pure `std`** — no external dependencies

## Modules

| Module | Description |
|--------|-------------|
| `sinc` | Sinc function, ideal impulse responses |
| `window` | Window function generation and application |
| `lowpass` | Lowpass FIR filter design |
| `highpass` | Highpass FIR filter design |
| `bandpass` | Bandpass and bandstop FIR filter design |

## Cutoffs

A cutoff is a fraction of the Nyquist frequency: 1.0 is half the sample rate.
The gain there is about 0.5 (-6 dB), and the -3 dB point lies a little to the passband side.
A short filter has a wide transition; narrow bands need a high order.

## Install

```toml
[dependencies]
fir-filter = "0.2"
```

## Quick Start

```rust
use fir_filter::{design_lowpass, filter, WindowType};

// 50th-order lowpass; cutoff at a quarter of Nyquist (an eighth of the sample rate)
let coeffs = design_lowpass(50, 0.25, WindowType::Hamming)?;

// Apply to a signal
let signal = vec![0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0];
let filtered = filter(&coeffs, &signal);
# assert_eq!(filtered.len(), signal.len());
# Ok::<(), fir_filter::FilterError>(())
```

## License

MIT

## Version history

See crates.io for releases and CHANGELOG.md for what changed.
