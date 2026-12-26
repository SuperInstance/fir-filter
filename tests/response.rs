//! Responses checked by evaluating the transform directly at many frequencies.
use fir_filter::*;
use std::f64::consts::PI;

/// |H| at `f`, a fraction of Nyquist.
fn gain(h: &[f64], f: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (n, c) in h.iter().enumerate() {
        re += c * (PI * f * n as f64).cos();
        im += c * (PI * f * n as f64).sin();
    }
    re.hypot(im)
}

/// Window, half transition width in units of 1/order, allowed ripple.
const WINDOWS: [(WindowType, f64, f64); 3] = [
    (WindowType::Hamming, 3.5, 0.004),
    (WindowType::Hann, 3.5, 0.008),
    (WindowType::Blackman, 6.0, 0.001),
];

fn check(h: &[f64], edges: &[f64], passes: impl Fn(f64) -> bool, width: f64, ripple: f64) {
    for &e in edges {
        assert!(
            (gain(h, e) - 0.5).abs() < 0.01,
            "gain at edge {e}: {}",
            gain(h, e)
        );
    }
    for i in 0..=1000 {
        let f = i as f64 / 1000.0;
        if edges.iter().any(|e| (f - e).abs() < width) {
            continue;
        }
        let want = if passes(f) { 1.0 } else { 0.0 };
        assert!(
            (gain(h, f) - want).abs() < ripple,
            "f = {f}: {}",
            gain(h, f)
        );
    }
}

#[test]
fn every_design_has_its_edges_at_the_given_fraction_of_nyquist() {
    let n = 200;
    for (w, half, ripple) in WINDOWS {
        let width = half / n as f64;
        for c in [0.1, 0.25, 0.5, 0.8] {
            check(
                &design_lowpass(n, c, w).unwrap(),
                &[c],
                |f| f < c,
                width,
                ripple,
            );
            check(
                &design_highpass(n, c, w).unwrap(),
                &[c],
                |f| f > c,
                width,
                ripple,
            );
        }
        for (a, b) in [(0.2, 0.4), (0.55, 0.85)] {
            let inside = move |f: f64| f > a && f < b;
            check(
                &design_bandpass(n, a, b, w).unwrap(),
                &[a, b],
                inside,
                width,
                ripple,
            );
            let outside = move |f: f64| !inside(f);
            check(
                &design_bandstop(n, a, b, w).unwrap(),
                &[a, b],
                outside,
                width,
                ripple,
            );
        }
    }
}

#[test]
fn impossible_designs_are_errors() {
    let w = WindowType::Hann;
    for c in [f64::NAN, 0.0, 1.0, -0.1] {
        assert!(design_lowpass(10, c, w).is_err());
    }
    assert!(design_lowpass(11, 0.5, w).is_err());
    assert!(design_highpass(usize::MAX - 1, 0.5, w).is_err());
    assert!(design_bandstop(10, 0.5, 0.5, w).is_err());
    assert!(design_lowpass(0, 0.5, w).unwrap()[0] == 0.5);
}
