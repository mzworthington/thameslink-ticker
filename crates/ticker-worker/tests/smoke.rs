#[test]
fn worker_crate_exposes_library_root() {
    // Placeholder until fetch adapters land; proves the workspace member links.
    assert_eq!(ticker_worker::WORKSPACE_MEMBER, "ticker-worker");
    assert!(!ticker_worker::TickerPayload::inactive().active);
}
