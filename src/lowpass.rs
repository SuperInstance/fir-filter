//! Lowpass FIR filter design using windowed sinc method.

use crate::error::{check, FilterError};
use crate::sinc::ideal_lowpass_impulse;
use crate::window::{apply_window, generate_window, WindowType};

/// Design a lowpass FIR filter.
///
/// # Arguments
/// * `order` - Filter order (must be even), produces `order + 1` coefficients
/// * `cutoff` - Fraction of the Nyquist frequency, in (0, 1); the gain there is about 0.5
/// * `window_type` - Window function to apply
///
/// # Returns
/// Vector of FIR filter coefficients
pub fn design_lowpass(
    order: usize,
    cutoff: f64,
    window_type: WindowType,
) -> Result<Vec<f64>, FilterError> {
    check(order, &[cutoff])?;
    let ideal = ideal_lowpass_impulse(order, cutoff);
    let window = generate_window(window_type, ideal.len());
    Ok(apply_window(&ideal, &window))
}

/// The first frequency, in radians per sample, where the gain of a lowpass
/// falls below 1/sqrt(2) (-3 dB). This is a little below the design cutoff,
/// which is the -6 dB point. NaN if the gain starts below it or never falls.
pub fn compute_3db_frequency(coeffs: &[f64]) -> f64 {
    let steps = 1000;
    let target = 1.0 / std::f64::consts::SQRT_2;
    let at = |i: usize| std::f64::consts::PI * i as f64 / steps as f64;
    let mut last = crate::magnitude_response(coeffs, 0.0);
    if last.is_nan() || last < target {
        return f64::NAN;
    }
    for i in 1..=steps {
        let mag = crate::magnitude_response(coeffs, at(i));
        if mag < target {
            let part = (last - target) / (last - mag);
            return at(i - 1) + part * (at(i) - at(i - 1));
        }
        last = mag;
    }
    f64::NAN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::magnitude_response;
    use std::f64::consts::PI;

    #[test]
    fn test_lowpass_dc_gain() {
        // DC gain should be approximately 1.0 (unified by sinc integral)
        let coeffs = design_lowpass(50, 0.25, WindowType::Hamming).unwrap();
        let dc = coeffs.iter().sum::<f64>();
        assert!((dc - 1.0).abs() < 0.1, "DC gain {} expected near 1.0", dc);
    }

    #[test]
    fn test_lowpass_stopband_attenuation() {
        let coeffs = design_lowpass(50, 0.25, WindowType::Hamming).unwrap();
        // At high frequency (near π), magnitude should be very small
        let mag = magnitude_response(&coeffs, PI * 0.9);
        assert!(mag < 0.05, "Stopband magnitude too high: {}", mag);
    }

    #[test]
    fn test_lowpass_passband_unity() {
        let coeffs = design_lowpass(50, 0.25, WindowType::Hamming).unwrap();
        // Normalize to unit DC gain
        let dc: f64 = coeffs.iter().sum();
        let norm_coeffs: Vec<f64> = coeffs.iter().map(|&c| c / dc).collect();
        let passband = magnitude_response(&norm_coeffs, PI * 0.1);
        assert!(
            (passband - 1.0).abs() < 0.1,
            "Passband not near unity: {}",
            passband
        );
    }

    #[test]
    fn test_lowpass_symmetry() {
        let coeffs = design_lowpass(50, 0.25, WindowType::Blackman).unwrap();
        for i in 0..coeffs.len() / 2 {
            assert!((coeffs[i] - coeffs[coeffs.len() - 1 - i]).abs() < 1e-14);
        }
    }

    #[test]
    fn test_lowpass_length() {
        let coeffs = design_lowpass(30, 0.5, WindowType::Hann).unwrap();
        assert_eq!(coeffs.len(), 31);
    }

    #[test]
    fn test_lowpass_odd_order_is_an_error() {
        assert!(design_lowpass(31, 0.5, WindowType::Hamming).is_err());
    }

    #[test]
    fn test_lowpass_invalid_cutoff_is_an_error() {
        assert!(design_lowpass(20, 1.5, WindowType::Hamming).is_err());
    }

    #[test]
    fn test_lowpass_different_windows() {
        let cutoff = 0.3;
        for wt in [WindowType::Hamming, WindowType::Hann, WindowType::Blackman] {
            let coeffs = design_lowpass(40, cutoff, wt).unwrap();
            assert_eq!(coeffs.len(), 41);
        }
    }
}
