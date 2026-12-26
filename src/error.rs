//! Why a design was refused.

/// Largest filter order accepted.
pub const MAX_ORDER: usize = 1_000_000;

/// An impossible design request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterError {
    /// The order is odd or above [`MAX_ORDER`].
    Order,
    /// A cutoff is not inside (0, 1), or the band edges are not in order.
    Cutoff,
}

impl std::fmt::Display for FilterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Order => "filter order must be even and at most MAX_ORDER",
            Self::Cutoff => "cutoffs must be in (0, 1) as a fraction of Nyquist, low before high",
        })
    }
}

impl std::error::Error for FilterError {}

pub(crate) fn check(order: usize, cutoffs: &[f64]) -> Result<(), FilterError> {
    if !order.is_multiple_of(2) || order > MAX_ORDER {
        return Err(FilterError::Order);
    }
    let inside = cutoffs.iter().all(|&c| c > 0.0 && c < 1.0);
    if !inside || cutoffs.windows(2).any(|w| w[0] >= w[1]) {
        return Err(FilterError::Cutoff);
    }
    Ok(())
}
