//! Shared, platform-neutral domain primitives.
//!
//! This crate deliberately contains no persistence or UI concerns. Future application,
//! API and synchronisation crates will depend on these types so business rules remain
//! consistent across desktop, Android and browser-connected deployments.

/// The product's current foundation release.
pub const FOUNDATION_VERSION: &str = "0.10.0";

/// The supported stock valuation policies planned for the first inventory slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockValuationPolicy {
    /// Identify the actual acquisition cost of a tracked stock unit.
    SpecificIdentification,
    /// Calculate the cost of interchangeable stock using weighted average cost.
    WeightedAverage,
}

/// The initial policy is explicit so persistence and reporting cannot silently diverge.
pub const INITIAL_STOCK_VALUATION: StockValuationPolicy = StockValuationPolicy::WeightedAverage;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foundation_policy_is_explicit() {
        assert_eq!(FOUNDATION_VERSION, "0.10.0");
        assert_eq!(
            INITIAL_STOCK_VALUATION,
            StockValuationPolicy::WeightedAverage
        );
    }
}
