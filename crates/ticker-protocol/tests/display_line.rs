use ticker_protocol::DisplayLine;

#[test]
fn display_line_truncates_safely_at_ten_chars() {
    let line = DisplayLine::from_truncated("07:42 +120m DELAYED");
    assert_eq!(line.as_str(), "07:42 +120");
}
