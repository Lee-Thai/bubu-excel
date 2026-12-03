//! bubu-xlsx: see docs/architecture.md. Sprint 0 only sets up the skeleton.
use bubu_engine as _;
use bubu_model as _;

#[cfg(test)]
mod tests {
    #[test]
    fn crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "bubu-xlsx");
    }
}
