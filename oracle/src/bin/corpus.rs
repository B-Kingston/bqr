use std::collections::HashMap;
use std::fs;
use std::path::Path;

use fast_qr::qr::QRCodeError;
use fast_qr::{Mode, QRBuilder, ECL};
use oracle::cases;
use oracle::protocol::{hex_decode, hex_encode, process_line};
use sha2::{Digest, Sha256};

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    hex_encode(&digest)
}

fn hash_field(field: &str) -> String {
    let bytes = hex_decode(field).expect("oracle response field is valid hex");
    format!("sha256:{}", sha256_hex(&bytes))
}

/// Replace the matrix field of a successful `ok ... <matrix>` response by its hash.
fn hash_matrix_response(response: &str) -> String {
    let fields: Vec<&str> = response.split(' ').collect();
    if fields.first() != Some(&"ok") || fields.len() != 7 {
        return response.to_string();
    }
    let hashed = hash_field(fields[6]);
    format!(
        "{} {} {} {} {} {} {}",
        fields[0], fields[1], fields[2], fields[3], fields[4], fields[5], hashed
    )
}

/// Replace the output field of a successful text/svg response (`ok <hex>`).
fn hash_simple_response(response: &str) -> String {
    let fields: Vec<&str> = response.split(' ').collect();
    if fields.first() != Some(&"ok") || fields.len() != 2 {
        return response.to_string();
    }
    format!("ok {}", hash_field(fields[1]))
}

/// Replace the pixel field of a successful png response (`ok <w> <h> <hex>`).
fn hash_png_response(response: &str) -> String {
    let fields: Vec<&str> = response.split(' ').collect();
    if fields.first() != Some(&"ok") || fields.len() != 4 {
        return response.to_string();
    }
    format!("ok {} {} {}", fields[1], fields[2], hash_field(fields[3]))
}

struct Writer {
    out: String,
}

impl Writer {
    fn new(header: &str) -> Self {
        Writer {
            out: format!("{header}\n"),
        }
    }

    fn comment(&mut self, text: &str) {
        self.out.push_str(&format!("# {text}\n"));
    }

    fn pair(&mut self, request: &str, response: &str) {
        self.out.push_str("REQ ");
        self.out.push_str(request);
        self.out.push('\n');
        self.out.push_str("RES ");
        self.out.push_str(response);
        self.out.push('\n');
    }

    fn finish(self, path: &Path) {
        fs::write(path, self.out).expect("write golden file");
    }
}

fn ecl_letter(ecl: ECL) -> &'static str {
    match ecl {
        ECL::L => "L",
        ECL::M => "M",
        ECL::Q => "Q",
        ECL::H => "H",
    }
}

fn mode_letter(mode: Mode) -> &'static str {
    match mode {
        Mode::Numeric => "N",
        Mode::Alphanumeric => "A",
        Mode::Byte => "B",
    }
}

fn mode_input(mode: Mode, len: usize, variant: usize) -> Vec<u8> {
    let alphabet: &[u8] = match mode {
        Mode::Numeric => b"0123456789",
        Mode::Alphanumeric => b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 $%*+-./:",
        Mode::Byte => b"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
    };
    (0..len)
        .map(|i| alphabet[(i + variant) % alphabet.len()])
        .collect()
}

fn qr_fields(input: &[u8], ecl: &str, version: &str, mode: &str, mask: &str) -> String {
    format!(
        "{} {} {} {} {}",
        hex_encode(input),
        ecl,
        version,
        mode,
        mask
    )
}

fn qr_request(input: &[u8], ecl: &str, version: &str, mode: &str, mask: &str) -> String {
    format!("qr {}", qr_fields(input, ecl, version, mode, mask))
}

fn colored(text: &str) -> String {
    hex_encode(text.as_bytes())
}

fn optional_field(value: Option<&str>) -> String {
    match value {
        Some(text) => colored(text),
        None => "-".to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_fields(
    margin: Option<usize>,
    module_color: Option<&str>,
    background: Option<&str>,
    shapes: &str,
    image: Option<&str>,
    image_bg: Option<&str>,
    image_shape: Option<&str>,
    size: Option<&str>,
    gap: Option<&str>,
    position: Option<&str>,
) -> String {
    format!(
        "{} {} {} {} {} {} {} {} {} {}",
        margin.map_or("-".to_string(), |m| m.to_string()),
        optional_field(module_color),
        optional_field(background),
        shapes,
        optional_field(image),
        optional_field(image_bg),
        image_shape.unwrap_or("-"),
        size.unwrap_or("-"),
        gap.unwrap_or("-"),
        position.unwrap_or("-"),
    )
}

fn requested_version(mode: Mode, ecl: ECL, len: usize) -> Option<u8> {
    let data = mode_input(mode, len, 0);
    let mut builder = QRBuilder::new(data);
    builder.mode(mode);
    builder.ecl(ecl);
    match builder.build() {
        Ok(qr) => Some(qr.version.expect("version set") as usize as u8 + 1),
        Err(QRCodeError::EncodedData) => None,
        Err(other) => panic!("unexpected encoding error: {other}"),
    }
}

/// Threshold T[v] = first length whose automatic version is >= v (v in 1..=41;
/// T[41] is the first length that does not fit version 40 at all).
fn version_thresholds(mode: Mode, ecl: ECL) -> Vec<usize> {
    const MAX_TEST_LEN: usize = 8000;
    let mut cache: HashMap<usize, Option<u8>> = HashMap::new();
    let mut get = |len: usize| -> Option<u8> {
        *cache
            .entry(len)
            .or_insert_with(|| requested_version(mode, ecl, len))
    };
    let mut thresholds = Vec::with_capacity(42);
    for target in 1..=41u8 {
        let mut lo = 0usize;
        let mut hi = MAX_TEST_LEN;
        while lo < hi {
            let mid = (lo + hi) / 2;
            let ok = match get(mid) {
                None => true,
                Some(version) => version >= target,
            };
            if ok {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        assert!(get(lo).is_none_or(|v| v >= target));
        thresholds.push(lo);
    }
    thresholds
}

fn generate_matrix(path: &Path, thresholds: &[Vec<usize>; 12]) {
    let mut w = Writer::new(
        "# fast_qr 0.15.0 oracle golden matrices (sha256)\n\
         # Format: pairs of lines REQ <request> / RES <response>.\n\
         # The matrix field of an `ok` response is `sha256:<hex>`: SHA-256 of the raw\n\
         # size*size Module.0 bytes (not of the hex text).",
    );
    let ecls = [ECL::L, ECL::M, ECL::Q, ECL::H];
    let modes = [Mode::Numeric, Mode::Alphanumeric, Mode::Byte];

    w.comment("shortest input that needs version v, v=1..40");
    for (ei, &ecl) in ecls.iter().enumerate() {
        for (mi, &mode) in modes.iter().enumerate() {
            let t = &thresholds[ei * 3 + mi];
            for v in 1..=40usize {
                let len = t[v - 1];
                let input = mode_input(mode, len, 0);
                let req = qr_request(&input, ecl_letter(ecl), "-", mode_letter(mode), "-");
                let resp = hash_matrix_response(&process_line(&req));
                assert!(resp.starts_with("ok "), "shortest failed: {req}");
                w.pair(&req, &resp);
            }
        }
    }

    w.comment("longest input that fits version v, v=1..40");
    for (ei, &ecl) in ecls.iter().enumerate() {
        for (mi, &mode) in modes.iter().enumerate() {
            let t = &thresholds[ei * 3 + mi];
            for &next_threshold in t.iter().skip(1).take(40) {
                let len = next_threshold - 1;
                let input = mode_input(mode, len, 0);
                let req = qr_request(&input, ecl_letter(ecl), "-", mode_letter(mode), "-");
                let resp = hash_matrix_response(&process_line(&req));
                assert!(resp.starts_with("ok "), "longest failed: {req}");
                w.pair(&req, &resp);
            }
        }
    }

    w.comment(
        "forced masks 0..7 and automatic on a well-spread subset (6-byte inputs, forced version)",
    );
    let spread: [(usize, ECL, Mode); 15] = [
        (1, ECL::L, Mode::Numeric),
        (2, ECL::M, Mode::Alphanumeric),
        (3, ECL::Q, Mode::Byte),
        (5, ECL::H, Mode::Numeric),
        (7, ECL::L, Mode::Alphanumeric),
        (10, ECL::M, Mode::Byte),
        (12, ECL::Q, Mode::Numeric),
        (15, ECL::H, Mode::Alphanumeric),
        (20, ECL::L, Mode::Byte),
        (25, ECL::M, Mode::Numeric),
        (30, ECL::Q, Mode::Alphanumeric),
        (35, ECL::H, Mode::Byte),
        (38, ECL::L, Mode::Numeric),
        (39, ECL::M, Mode::Alphanumeric),
        (40, ECL::H, Mode::Byte),
    ];
    for (version, ecl, mode) in spread {
        let input = mode_input(mode, 6, 0);
        for mask in ["-", "0", "1", "2", "3", "4", "5", "6", "7"] {
            let req = qr_request(
                &input,
                ecl_letter(ecl),
                &version.to_string(),
                mode_letter(mode),
                mask,
            );
            let resp = hash_matrix_response(&process_line(&req));
            assert!(resp.starts_with("ok "), "mask subset failed: {req}");
            w.pair(&req, &resp);
        }
    }

    w.comment("one-too-long at version 40 (forced version 40, mask auto)");
    for (ei, &ecl) in ecls.iter().enumerate() {
        for (mi, &mode) in modes.iter().enumerate() {
            let t = &thresholds[ei * 3 + mi];
            let len = t[40];
            let input = mode_input(mode, len, 0);
            let req = qr_request(&input, ecl_letter(ecl), "40", mode_letter(mode), "-");
            let resp = process_line(&req);
            assert_eq!(resp, "err EncodedData", "one-too-long failed: {req}");
            w.pair(&req, &hash_matrix_response(&resp));
        }
    }

    w.comment("other errors (tiny inputs)");
    let small_errors: [(&[u8], &str, &str, &str, &str); 5] = [
        (b"A", "M", "-", "N", "-"),
        (b"a", "M", "-", "A", "-"),
        (&[b'a'; 100], "M", "1", "B", "-"),
        (&[b'A'; 11], "H", "1", "A", "-"),
        (b"fast_qr bench fast_qr bench", "M", "1", "B", "0"),
    ];
    for (input, ecl, version, mode, mask) in small_errors {
        let req = qr_request(input, ecl, version, mode, mask);
        let resp = process_line(&req);
        w.pair(&req, &resp);
    }

    w.finish(path);
}

fn generate_full(path: &Path, thresholds: &[Vec<usize>; 12]) {
    let mut w = Writer::new(
        "# fast_qr 0.15.0 oracle golden full matrices\n\
         # Format: pairs of lines REQ <request> / RES <response> (full matrix hex).",
    );
    let ecls = [ECL::L, ECL::M, ECL::Q, ECL::H];
    let modes = [Mode::Numeric, Mode::Alphanumeric, Mode::Byte];

    w.comment("one forced-version case per version 1..40");
    for v in 1..=40usize {
        let ecl = ecls[(v - 1) % 4];
        let mode = modes[(v - 1) % 3];
        let len = 3 + (v % 4);
        let input = mode_input(mode, len, v);
        let mask = if v % 2 == 0 {
            ((v / 2) % 8).to_string()
        } else {
            "-".to_string()
        };
        let req = qr_request(
            &input,
            ecl_letter(ecl),
            &v.to_string(),
            mode_letter(mode),
            &mask,
        );
        let resp = process_line(&req);
        assert!(resp.starts_with("ok "), "full forced failed: {req}");
        w.pair(&req, &resp);
    }

    w.comment("automatic version cases spread over the range");
    // Pick thresholds that land on a spread of versions.
    let picks: [(usize, usize, usize); 12] = [
        (0, 2, 5),
        (1, 0, 8),
        (2, 1, 11),
        (3, 2, 14),
        (0, 0, 17),
        (1, 1, 20),
        (2, 2, 23),
        (3, 0, 27),
        (0, 1, 31),
        (1, 2, 34),
        (2, 0, 37),
        (3, 1, 39),
    ];
    for (ei, mi, target_version) in picks {
        let ecl = ecls[ei];
        let mode = modes[mi];
        // Threshold index ei*3+mi; t[v-1] is first length needing version v.
        let len = thresholds[ei * 3 + mi][target_version - 1];
        let input = mode_input(mode, len, target_version);
        let req = qr_request(&input, ecl_letter(ecl), "-", mode_letter(mode), "-");
        let resp = process_line(&req);
        assert!(resp.starts_with("ok "), "full auto failed: {req}");
        let fields: Vec<&str> = resp.split(' ').collect();
        assert_eq!(
            fields[2],
            target_version.to_string(),
            "unexpected version for {target_version}: {req}"
        );
        w.pair(&req, &resp);
    }

    let extras: Vec<(Vec<u8>, &str, &str, &str, &str)> = vec![
        (cases::PAYLOAD.as_bytes().to_vec(), "-", "-", "-", "-"),
        (cases::PAYLOAD.as_bytes().to_vec(), "M", "-", "-", "-"),
        (
            cases::FIXED_PAYLOADS[1].as_bytes().to_vec(),
            "M",
            "-",
            "-",
            "0",
        ),
        (cases::full_v40(), "M", "-", "-", "-"),
        (cases::full_v40(), "M", "-", "-", "0"),
        (cases::numeric_1000(), "M", "-", "-", "-"),
        (cases::numeric_1000(), "M", "-", "-", "0"),
        (cases::alphanumeric_1000(), "M", "-", "-", "-"),
        (cases::alphanumeric_1000(), "M", "-", "-", "0"),
    ];
    for (input, ecl, version, mode, mask) in extras {
        let req = qr_request(&input, ecl, version, mode, mask);
        let resp = process_line(&req);
        assert!(resp.starts_with("ok "), "full extra failed: {req}");
        w.pair(&req, &resp);
    }

    w.finish(path);
}

fn generate_payloads(path: &Path) {
    let mut w = Writer::new(
        "# fast_qr 0.15.0 oracle golden payload matrices\n\
         # Format: pairs of lines REQ <request> / RES <response> (full matrix hex).\n\
         # All requests use default options (ecl -, version -, mode -, mask -).",
    );
    let mut payloads: Vec<Vec<u8>> = Vec::new();
    for fixed in cases::FIXED_PAYLOADS {
        payloads.push(fixed.as_bytes().to_vec());
    }
    w.comment("URL-style payloads with base length 10..=200 (http:// + 'a' repeated)");
    for len in 10..=200usize {
        let mut payload = String::from("bench:1:");
        payload.push_str(&cases::padded_base_url(len));
        payload.push_str("#0042");
        assert_eq!(cases::padded_base_url(len).len(), len);
        payloads.push(payload.into_bytes());
    }
    w.comment("token:1: + 43 base64url characters (three fixed tokens)");
    for key in cases::TOKEN_KEYS {
        assert_eq!(key.len(), 43);
        let mut payload = String::from("token:1:");
        payload.push_str(key);
        payloads.push(payload.into_bytes());
    }
    for payload in &payloads {
        let req = qr_request(payload, "-", "-", "-", "-");
        let resp = process_line(&req);
        assert!(resp.starts_with("ok "), "payload failed: {req}");
        w.pair(&req, &resp);
    }
    w.finish(path);
}

fn generate_text(path: &Path) {
    let mut w = Writer::new(
        "# fast_qr 0.15.0 oracle golden terminal text\n\
         # Format: pairs of lines REQ <request> / RES <response>.\n\
         # Output field `sha256:<hex>` is SHA-256 of the raw UTF-8 bytes of to_str();\n\
         # full hex output appears on a few cases for debugging.",
    );
    let payload = b"Hello, World!";
    let long = b"bench:1:http://192.0.2.200:30000#0042";
    let numeric: Vec<u8> = (0..25).map(|i| b'0' + (i % 10) as u8).collect();
    let alnum: Vec<u8> = cases::alphanumeric_1000().into_iter().take(25).collect();

    type TextCase<'a> = (Vec<u8>, &'a str, &'a str, &'a str, &'a str, &'a str, bool);
    let cases_list: Vec<TextCase<'_>> = vec![
        (payload.to_vec(), "-", "-", "-", "-", "unicode", false),
        (payload.to_vec(), "-", "-", "-", "-", "ascii", false),
        (
            b"fast_qr bench".to_vec(),
            "M",
            "1",
            "B",
            "0",
            "unicode",
            true,
        ),
        (b"fast_qr bench".to_vec(), "M", "1", "B", "0", "ascii", true),
        (b"fast_qr".to_vec(), "L", "3", "B", "-", "unicode", false),
        (b"fast_qr".to_vec(), "H", "10", "B", "3", "unicode", false),
        (b"fast_qr".to_vec(), "H", "10", "B", "3", "ascii", false),
        (b"fast_qr".to_vec(), "M", "25", "B", "-", "unicode", false),
        (b"fast_qr".to_vec(), "M", "40", "B", "-", "unicode", false),
        (long.to_vec(), "M", "-", "-", "-", "unicode", false),
        (long.to_vec(), "M", "-", "-", "-", "ascii", false),
        (numeric, "M", "-", "N", "-", "unicode", false),
        (alnum, "Q", "-", "A", "-", "unicode", false),
        (b"".to_vec(), "-", "-", "-", "-", "unicode", false),
        (b"A".to_vec(), "M", "-", "N", "-", "unicode", false),
    ];
    for (input, ecl, version, mode, mask, style, full) in cases_list {
        let req = format!(
            "text {} {}",
            qr_fields(&input, ecl, version, mode, mask),
            style
        );
        let resp = process_line(&req);
        let resp = if full {
            resp
        } else if resp.starts_with("ok ") {
            hash_simple_response(&resp)
        } else {
            resp
        };
        w.pair(&req, &resp);
    }
    w.finish(path);
}

fn generate_svg(path: &Path) {
    let mut w = Writer::new(
        "# fast_qr 0.15.0 oracle golden SVG and PNG output\n\
         # Format: pairs of lines REQ <request> / RES <response>.\n\
         # Text/SVG output field `sha256:<hex>` is SHA-256 of the raw UTF-8 bytes.\n\
         # PNG field `sha256:<hex>` is SHA-256 of the straight RGBA8 pixels in\n\
         # row-major order (width*height*4 bytes), after tiny_skia demultiply().\n\
         # A few cases keep full hex for debugging.\n\
         # Colour fields are hex-encoded UTF-8 strings passed to Color::from(String).",
    );
    let v1 = cases::PAYLOAD.as_bytes();
    let v3 = b"fast_qr bench";
    let v10 = b"fast_qr bench";
    let v40 = b"fast_qr bench";

    let svg_req =
        |input: &[u8], ecl: &str, ver: &str, mode: &str, mask: &str, tail: &str| -> String {
            format!("svg {} {}", qr_fields(input, ecl, ver, mode, mask), tail)
        };
    let png_req = |input: &[u8],
                   ecl: &str,
                   ver: &str,
                   mode: &str,
                   mask: &str,
                   tail: &str,
                   fit_w: &str,
                   fit_h: &str|
     -> String {
        format!(
            "png {} {} {} {}",
            qr_fields(input, ecl, ver, mode, mask),
            tail,
            fit_w,
            fit_h
        )
    };

    fn add_svg_hash(w: &mut Writer, req: &str, full: bool) {
        let resp = process_line(req);
        assert!(resp.starts_with("ok "), "svg case failed: {req}");
        let resp = if full {
            resp
        } else {
            hash_simple_response(&resp)
        };
        w.pair(req, &resp);
    }
    fn add_png_hash(w: &mut Writer, req: &str, full: bool) {
        let resp = process_line(req);
        assert!(
            resp.starts_with("ok ") || resp.starts_with("err "),
            "png case bad: {req} -> {resp}"
        );
        let resp = if full {
            resp
        } else if resp.starts_with("ok ") {
            hash_png_response(&resp)
        } else {
            resp
        };
        w.pair(req, &resp);
    }

    // Default options and full baseline outputs.
    let default_tail = render_fields(None, None, None, "-", None, None, None, None, None, None);
    let baseline = svg_req(v1, "-", "-", "-", "-", &default_tail);
    add_svg_hash(&mut w, &baseline, true);

    // Every margin, with default and explicit.
    for margin in [0usize, 1, 4, 10] {
        let tail = render_fields(
            Some(margin),
            None,
            None,
            "-",
            None,
            None,
            None,
            None,
            None,
            None,
        );
        let req = svg_req(v1, "M", "-", "-", "-", &tail);
        add_svg_hash(&mut w, &req, margin == 0);
    }

    // All six shapes.
    w.comment("all six shapes");
    for shape in 0..6 {
        let tail = render_fields(
            Some(4),
            None,
            None,
            &shape.to_string(),
            None,
            None,
            None,
            None,
            None,
            None,
        );
        let req = svg_req(v3, "M", "3", "B", "-", &tail);
        add_svg_hash(&mut w, &req, shape == 2);
    }

    // All 15 two-shape combinations.
    w.comment("two-shape combinations");
    for a in 0..6 {
        for b in (a + 1)..6 {
            let shapes = format!("{a},{b}");
            let tail = render_fields(
                Some(1),
                None,
                None,
                &shapes,
                None,
                None,
                None,
                None,
                None,
                None,
            );
            let req = svg_req(v1, "M", "-", "-", "-", &tail);
            add_svg_hash(&mut w, &req, false);
        }
    }

    // Per-shape colors and alpha colors.
    w.comment("colors, alpha, and XML escaping");
    let module_alpha = Some("#11223344");
    let bg_alpha = Some("#aabbcc80");
    let tail = render_fields(
        Some(4),
        module_alpha,
        bg_alpha,
        "2,5",
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let req = svg_req(v3, "M", "3", "B", "-", &tail);
    add_svg_hash(&mut w, &req, true);

    let rounded_color = format!("2:{}", colored("#334455cc"));
    let square_color = format!("0:{}", colored("#ff000080"));
    let shapes = format!("{square_color},{rounded_color}");
    let tail = render_fields(
        Some(4),
        None,
        None,
        &shapes,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let req = svg_req(v3, "M", "3", "B", "-", &tail);
    add_svg_hash(&mut w, &req, false);

    let weird_module = Some("red&\"<>'");
    let weird_bg = Some("bg<&>\"'");
    let tail = render_fields(
        Some(4),
        weird_module,
        weird_bg,
        "0,2",
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let req = svg_req(v1, "M", "-", "-", "-", &tail);
    add_svg_hash(&mut w, &req, true);

    let tail = render_fields(
        Some(4),
        Some("#010203"),
        Some("#fefdfc00"),
        "1",
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let req = svg_req(v10, "M", "10", "B", "5", &tail);
    add_svg_hash(&mut w, &req, false);

    // Image options: each one individually and combined.
    w.comment("image options");
    let image = Some("data:image/png;base64,AAAA");
    let image_weird = Some("pic&<>\"'x.png");
    let image_tails: Vec<(&str, String)> = vec![
        (
            "image only",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                None,
                None,
                None,
                None,
            ),
        ),
        (
            "image background color",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                Some("#00ff0080"),
                None,
                None,
                None,
                None,
            ),
        ),
        (
            "image shape square",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                Some("S"),
                None,
                None,
                None,
            ),
        ),
        (
            "image shape circle",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                Some("C"),
                None,
                None,
                None,
            ),
        ),
        (
            "image shape rounded",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                Some("R"),
                None,
                None,
                None,
            ),
        ),
        (
            "image size",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                None,
                Some("2.5"),
                None,
                None,
            ),
        ),
        (
            "image gap",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                None,
                None,
                Some("1.5"),
                None,
            ),
        ),
        (
            "image position",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image,
                None,
                None,
                None,
                None,
                Some("10.5,20.25"),
            ),
        ),
        (
            "image escaped href",
            render_fields(
                Some(4),
                None,
                None,
                "-",
                image_weird,
                None,
                None,
                None,
                None,
                None,
            ),
        ),
        (
            "image all options",
            render_fields(
                Some(1),
                Some("#102030"),
                Some("#ffffff00"),
                "0,2",
                image,
                Some("#abcdef80"),
                Some("C"),
                Some("8"),
                Some("2"),
                Some("15.5,16"),
            ),
        ),
    ];
    for (idx, (_label, tail)) in image_tails.iter().enumerate() {
        let version = if idx == 9 { "10" } else { "3" };
        let req = svg_req(v3, "M", version, "B", "-", tail);
        add_svg_hash(&mut w, &req, idx == 0);
    }
    // Shapes with per-shape colors followed by an image.
    let shapes = format!("0:{},2:{}", colored("#112233"), colored("#445566cc"));
    let tail = render_fields(
        Some(4),
        None,
        None,
        &shapes,
        image,
        Some("#ffffff"),
        Some("R"),
        Some("6"),
        Some("1"),
        None,
    );
    let req = svg_req(v3, "M", "3", "B", "0", &tail);
    add_svg_hash(&mut w, &req, false);

    // Image placement across versions (version table boundaries).
    for ver in [1usize, 5, 10, 25, 40] {
        let tail = render_fields(
            Some(4),
            None,
            None,
            "-",
            image,
            None,
            Some("R"),
            None,
            None,
            None,
        );
        let req = svg_req(v40, "M", &ver.to_string(), "B", "-", &tail);
        add_svg_hash(&mut w, &req, false);
    }

    // Encoding errors on svg.
    let req = svg_req(b"A", "M", "-", "N", "-", &default_tail);
    let resp = process_line(&req);
    assert_eq!(resp, "err SpecifiedMode");
    w.pair(&req, &resp);

    // PNG cases.
    w.comment("PNG rendering (fit width/height, shapes, transparency)");
    let tail = default_tail.clone();
    let req = png_req(v1, "M", "-", "-", "-", &tail, "-", "-");
    add_png_hash(&mut w, &req, true);
    let tail0 = render_fields(Some(0), None, None, "-", None, None, None, None, None, None);
    let req = png_req(v1, "M", "-", "-", "-", &tail0, "-", "-");
    add_png_hash(&mut w, &req, true);
    let req = png_req(v3, "M", "3", "B", "-", &default_tail, "100", "-");
    add_png_hash(&mut w, &req, false);
    let req = png_req(v3, "M", "3", "B", "-", &default_tail, "-", "100");
    add_png_hash(&mut w, &req, false);
    let req = png_req(v3, "M", "3", "B", "-", &default_tail, "100", "200");
    add_png_hash(&mut w, &req, false);
    let tail = render_fields(
        Some(2),
        Some("#112233"),
        Some("#ffffff00"),
        "2",
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let req = png_req(v3, "M", "3", "B", "2", &tail, "200", "-");
    add_png_hash(&mut w, &req, false);
    let req = png_req(v10, "M", "10", "B", "-", &default_tail, "-", "-");
    add_png_hash(&mut w, &req, false);
    let req = png_req(v40, "M", "40", "B", "-", &default_tail, "-", "-");
    add_png_hash(&mut w, &req, false);
    // Render errors (zero size).
    let req = png_req(v1, "M", "-", "-", "-", &default_tail, "0", "-");
    add_png_hash(&mut w, &req, false);
    let req = png_req(v1, "M", "-", "-", "-", &default_tail, "-", "0");
    add_png_hash(&mut w, &req, false);

    w.finish(path);
}

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "golden".to_string());
    let out_dir = Path::new(&out_dir);
    fs::create_dir_all(out_dir).expect("create golden directory");

    let ecls = [ECL::L, ECL::M, ECL::Q, ECL::H];
    let modes = [Mode::Numeric, Mode::Alphanumeric, Mode::Byte];
    let mut thresholds: Vec<Vec<usize>> = Vec::with_capacity(12);
    for &ecl in &ecls {
        for &mode in &modes {
            thresholds.push(version_thresholds(mode, ecl));
        }
    }
    let thresholds: &[Vec<usize>; 12] = thresholds.as_slice().try_into().unwrap();

    generate_matrix(&out_dir.join("matrix.txt"), thresholds);
    generate_full(&out_dir.join("full.txt"), thresholds);
    generate_payloads(&out_dir.join("payloads.txt"));
    generate_text(&out_dir.join("text.txt"));
    generate_svg(&out_dir.join("svg.txt"));
    println!("wrote golden files to {}", out_dir.display());
}
