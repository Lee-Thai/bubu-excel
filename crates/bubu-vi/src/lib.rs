//! bubu-vi: see docs/architecture.md. Sprint 0 only sets up the skeleton.

#[cfg(test)]
mod tests {
    #[test]
    fn crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "bubu-vi");
    }
}
