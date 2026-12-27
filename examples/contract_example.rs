// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use fir_filter::{design_lowpass, filter, WindowType};
    let coeffs = design_lowpass(50, 0.25, WindowType::Hamming).unwrap();
    let signal = vec![0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0];
    assert_eq!(filter(&coeffs, &signal).len(), signal.len());
}
