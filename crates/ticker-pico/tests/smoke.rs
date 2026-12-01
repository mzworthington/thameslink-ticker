#[test]
fn pico_crate_exposes_library_root() {
    assert_eq!(ticker_pico::WORKSPACE_MEMBER, "ticker-pico");
    assert_eq!(
        ticker_pico::DisplayLine::from_truncated("too-long-line!!")
            .as_str()
            .len(),
        10
    );
}
