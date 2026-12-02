//! bubu-functions: xem docs/architecture.md. Sprint 0 chỉ dựng khung.
use bubu_engine as _;
use bubu_vi as _;

#[cfg(test)]
mod tests {
    #[test]
    fn crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "bubu-functions");
    }
}
