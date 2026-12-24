//! Shared deterministic inputs for the corpus and benchmark binaries.

/// The 13-byte input used for forced-version encode cases.
pub const FAST_QR_BENCH: &[u8] = b"fast_qr bench";

/// First fixed payload (used by the `payload` bench case).
pub const PAYLOAD: &str = "bench:1:http://192.0.2.200:30000#0042";

/// 2300 bytes of `a` (used by the `full-v40` bench case).
pub fn full_v40() -> Vec<u8> {
    vec![b'a'; 2300]
}

/// 1000 decimal digits.
pub fn numeric_1000() -> Vec<u8> {
    let unit = b"1234567890";
    let mut out = Vec::with_capacity(1000);
    while out.len() < 1000 {
        let take = (1000 - out.len()).min(unit.len());
        out.extend_from_slice(&unit[..take]);
    }
    out
}

/// 1000 QR alphanumeric characters.
pub fn alphanumeric_1000() -> Vec<u8> {
    let unit = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    let mut out = Vec::with_capacity(1000);
    while out.len() < 1000 {
        let take = (1000 - out.len()).min(unit.len());
        out.extend_from_slice(&unit[..take]);
    }
    out
}

/// The two fixed URL-style payloads.
pub const FIXED_PAYLOADS: [&str; 2] = [
    "bench:1:http://192.0.2.200:30000#0042",
    "bench:1:https://example.com#9999",
];

/// Base URL of exactly `len` characters (10..=200): `http://` then `len - 7` `a`s.
pub fn padded_base_url(len: usize) -> String {
    let mut out = String::from("http://");
    out.extend(std::iter::repeat_n('a', len - 7));
    out
}

/// Three fixed 43-character base64url tokens.
pub const TOKEN_KEYS: [&str; 3] = [
    "gXQJloeiZiH04s3XzAOz2s7bP7liJVsar9Azyr6DFTA",
    "sQJTdkyLIz-zdULiNAHHtFDlpvl1HztaAU9vZ-i8mZ0",
    "9XYQTuvqsJZR2DrP_HfIuMbqpLdnrqsk19qA-D9R2GU",
];
