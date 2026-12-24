//! Protocol-level tests for PNG size limits and error replies.

use oracle::protocol::{hex_decode, process_line};

fn png_request(input: &str, margin: &str, fit_width: &str, fit_height: &str) -> String {
    format!("png {input} M - - - {margin} - - - - - - - - - {fit_width} {fit_height}")
}

fn err_text(response: &str) -> String {
    let hex = response.strip_prefix("err ").expect("err response");
    String::from_utf8(hex_decode(hex).expect("valid hex")).expect("utf8 error text")
}

#[test]
fn png_margin_100000_is_rejected_without_huge_allocation() {
    let response = process_line(&png_request("41", "100000", "-", "-"));
    let text = err_text(&response);
    assert_eq!(
        text,
        "image dimensions 200021x200021 exceed pixel limit 64000000"
    );
}

#[test]
fn png_just_above_pixel_limit_is_rejected() {
    // V1 is 21 modules; margin 3990 gives 8001x8001 = 64,016,001 pixels.
    let response = process_line(&png_request("41", "3990", "-", "-"));
    assert_eq!(
        err_text(&response),
        "image dimensions 8001x8001 exceed pixel limit 64000000"
    );
}

#[test]
fn png_zero_fit_keeps_fast_qr_error_text() {
    let response = process_line(&png_request("41", "4", "0", "-"));
    assert_eq!(err_text(&response), "Failed to create a 0x0 pixmap");
}

#[test]
fn png_small_fit_is_ok() {
    let response = process_line(&png_request("41", "4", "21", "21"));
    assert!(response.starts_with("ok 21 21 "), "got {response:.60}");
}
