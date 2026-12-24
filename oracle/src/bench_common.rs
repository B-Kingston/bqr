//! Shared benchmark inputs and pre-timing metadata verification.
//!
//! Included by the main `bench` binary and by the separate feature-set crates
//! (`bench-nostd`, `bench-qrgen`) so every benchmark measures the same bytes.

#[allow(dead_code)]
pub const BASE_CASES: [&str; 9] = [
    "v1",
    "v3",
    "v10",
    "v25",
    "v40",
    "full-v40",
    "payload",
    "numeric",
    "alphanumeric",
];

#[allow(dead_code)]
pub const RENDER_CASES: [&str; 13] = [
    "render-svg-square-v3",
    "render-svg-rounded-v3",
    "render-terminal-v3",
    "render-svg-square-v10",
    "render-svg-rounded-v10",
    "render-terminal-v10",
    "render-svg-square-v40",
    "render-svg-rounded-v40",
    "render-terminal-v40",
    "render-png-v3",
    "render-png-v40",
    "render-pixmap-v3",
    "render-pixmap-v40",
];

pub const FAST_QR_BENCH: &[u8] = b"fast_qr bench";

pub const PAYLOAD: &[u8] = b"bench:1:http://192.0.2.200:30000#0042";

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

/// 1000 QR alphanumeric characters, all letters: every encoder picks the same
/// single alphanumeric segment and version 21 at ECL M.
pub fn alphanumeric_1000() -> Vec<u8> {
    let unit = b"ALPHANUMERIC";
    let mut out = Vec::with_capacity(1000);
    while out.len() < 1000 {
        let take = (1000 - out.len()).min(unit.len());
        out.extend_from_slice(&unit[..take]);
    }
    out
}

#[derive(Clone, Debug)]
pub struct EncodeCase {
    pub name: &'static str,
    pub input: Vec<u8>,
    pub forced_version: Option<u8>,
    pub mask_zero: bool,
    pub expected_version: u8,
}

fn base_case(name: &str) -> Option<EncodeCase> {
    let make = |name: &'static str,
                input: Vec<u8>,
                forced_version: Option<u8>,
                expected_version: u8| EncodeCase {
        name,
        input,
        forced_version,
        mask_zero: false,
        expected_version,
    };
    match name {
        "v1" => Some(make("v1", FAST_QR_BENCH.to_vec(), Some(1), 1)),
        "v3" => Some(make("v3", FAST_QR_BENCH.to_vec(), Some(3), 3)),
        "v10" => Some(make("v10", FAST_QR_BENCH.to_vec(), Some(10), 10)),
        "v25" => Some(make("v25", FAST_QR_BENCH.to_vec(), Some(25), 25)),
        "v40" => Some(make("v40", FAST_QR_BENCH.to_vec(), Some(40), 40)),
        "full-v40" => Some(make("full-v40", full_v40(), None, 40)),
        "payload" => Some(make("payload", PAYLOAD.to_vec(), None, 3)),
        "numeric" => Some(make("numeric", numeric_1000(), None, 16)),
        "alphanumeric" => Some(make("alphanumeric", alphanumeric_1000(), None, 21)),
        _ => None,
    }
}

pub fn encode_case(case: &str) -> Option<EncodeCase> {
    if let Some(base) = case.strip_suffix("-mask0") {
        let mut c = base_case(base)?;
        c.name = match base {
            "v1" => "v1-mask0",
            "v3" => "v3-mask0",
            "v10" => "v10-mask0",
            "v25" => "v25-mask0",
            "v40" => "v40-mask0",
            "full-v40" => "full-v40-mask0",
            "payload" => "payload-mask0",
            "numeric" => "numeric-mask0",
            "alphanumeric" => "alphanumeric-mask0",
            _ => return None,
        };
        c.mask_zero = true;
        Some(c)
    } else {
        base_case(case)
    }
}

/// Decode one result with independent rqrr and check version, ECL and mask
/// before any timing happens.
pub fn verify_qr<F>(label: &str, expected_version: u8, mask_zero: bool, size: usize, dark: F)
where
    F: Fn(usize, usize) -> bool,
{
    let scale = 4usize;
    let quiet = 4usize;
    let side = size + quiet * 2;
    let pixels = side * scale;
    let mut img = rqrr::PreparedImage::prepare_from_bitmap(pixels, pixels, |x, y| {
        let mx = x / scale;
        let my = y / scale;
        if mx < quiet || my < quiet || mx >= quiet + size || my >= quiet + size {
            return false;
        }
        dark(mx - quiet, my - quiet)
    });
    let grids = img.detect_grids();
    assert_eq!(grids.len(), 1, "{label}: rqrr found {} grids", grids.len());
    let (meta, text) = grids[0]
        .decode()
        .unwrap_or_else(|e| panic!("{label}: rqrr decode failed: {e:?}"));
    assert_eq!(
        meta.version.0, expected_version as usize,
        "{label}: decoded version {} != expected {expected_version}",
        meta.version.0
    );
    assert_eq!(meta.ecc_level, 0, "{label}: decoded ECL is not M");
    if mask_zero {
        assert_eq!(
            meta.mask, 0,
            "{label}: decoded mask {} != forced 0",
            meta.mask
        );
    } else {
        assert!(meta.mask <= 7, "{label}: invalid mask {}", meta.mask);
    }
    if std::env::var_os("BENCH_SHOW_META").is_some() {
        eprintln!(
            "meta {label} version={} ecl={} mask={} text_bytes={}",
            meta.version.0,
            meta.ecc_level,
            meta.mask,
            text.len()
        );
    }
}
