//! bubu-vi: xem docs/architecture.md. Sprint 0 chỉ dựng khung.

#[cfg(test)]
mod tests {
    #[test]
    fn crate_builds() {
        assert_eq!(env!("CARGO_PKG_NAME"), "bubu-vi");
    }
}
