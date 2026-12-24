//! Line protocol used for differential testing against the Blood library.
//!
//! One request per input line, one response per line. Every request is total:
//! malformed input never panics, it answers `bad <reason>`.

use fast_qr::convert::image::ImageBuilder;
use fast_qr::convert::svg::SvgBuilder;
use fast_qr::convert::{Builder, Color, ImageBackgroundShape, Shape};
use fast_qr::qr::QRCodeError;
use fast_qr::{Mask, Mode, QRBuilder, QRCode, Version, ECL};
use resvg::tiny_skia::Pixmap;
use resvg::usvg::{self, Transform};

/// All 40 versions, indexed by `version - 1`.
const VERSIONS: [Version; 40] = [
    Version::V01,
    Version::V02,
    Version::V03,
    Version::V04,
    Version::V05,
    Version::V06,
    Version::V07,
    Version::V08,
    Version::V09,
    Version::V10,
    Version::V11,
    Version::V12,
    Version::V13,
    Version::V14,
    Version::V15,
    Version::V16,
    Version::V17,
    Version::V18,
    Version::V19,
    Version::V20,
    Version::V21,
    Version::V22,
    Version::V23,
    Version::V24,
    Version::V25,
    Version::V26,
    Version::V27,
    Version::V28,
    Version::V29,
    Version::V30,
    Version::V31,
    Version::V32,
    Version::V33,
    Version::V34,
    Version::V35,
    Version::V36,
    Version::V37,
    Version::V38,
    Version::V39,
    Version::V40,
];

const MASKS: [Mask; 8] = [
    Mask::Checkerboard,
    Mask::HorizontalLines,
    Mask::VerticalLines,
    Mask::DiagonalLines,
    Mask::LargeCheckerboard,
    Mask::Fields,
    Mask::Diamonds,
    Mask::Meadow,
];

const SHAPES: [Shape; 6] = [
    Shape::Square,
    Shape::Circle,
    Shape::RoundedSquare,
    Shape::Vertical,
    Shape::Horizontal,
    Shape::Diamond,
];

/// Maximum margin accepted by the protocol (keeps coordinate arithmetic sane).
const MAX_MARGIN: usize = 1_000_000;
/// Maximum rendered PNG area in pixels (64 million). Requests whose computed
/// output dimensions exceed this are rejected before any allocation.
pub const MAX_PIXELS: u64 = 64_000_000;

/// QR construction parameters parsed from the five common fields.
#[derive(Clone, Debug)]
pub struct QrParams {
    pub input: Vec<u8>,
    pub ecl: Option<ECL>,
    pub version: Option<Version>,
    pub mode: Option<Mode>,
    pub mask: Option<Mask>,
}

/// Encode a byte string as lowercase hex; the empty slice is written `.`.
pub fn hex_encode(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return ".".to_string();
    }
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decode a hex field into bytes; `.` (and only `.`) denotes the empty slice.
pub fn hex_decode(field: &str) -> Result<Vec<u8>, &'static str> {
    if field == "." {
        return Ok(Vec::new());
    }
    if field.is_empty() || field.len() % 2 != 0 {
        return Err("input_hex");
    }
    let raw = field.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.chunks_exact(2) {
        let hi = hex_nibble(pair[0]).ok_or("input_hex")?;
        let lo = hex_nibble(pair[1]).ok_or("input_hex")?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

/// Decode a hex-encoded UTF-8 text field (used for colors and image strings).
fn decode_text(field: &str) -> Result<String, &'static str> {
    let bytes = hex_decode(field)?;
    String::from_utf8(bytes).map_err(|_| "utf8")
}

fn parse_ecl(field: &str) -> Result<Option<ECL>, &'static str> {
    match field {
        "-" => Ok(None),
        "L" => Ok(Some(ECL::L)),
        "M" => Ok(Some(ECL::M)),
        "Q" => Ok(Some(ECL::Q)),
        "H" => Ok(Some(ECL::H)),
        _ => Err("ecl"),
    }
}

fn parse_version(field: &str) -> Result<Option<Version>, &'static str> {
    if field == "-" {
        return Ok(None);
    }
    let n = parse_decimal(field).ok_or("version")?;
    if !(1..=40).contains(&n) {
        return Err("version");
    }
    Ok(Some(VERSIONS[n - 1]))
}

fn parse_mode(field: &str) -> Result<Option<Mode>, &'static str> {
    match field {
        "-" => Ok(None),
        "N" => Ok(Some(Mode::Numeric)),
        "A" => Ok(Some(Mode::Alphanumeric)),
        "B" => Ok(Some(Mode::Byte)),
        _ => Err("mode"),
    }
}

fn parse_mask(field: &str) -> Result<Option<Mask>, &'static str> {
    if field == "-" {
        return Ok(None);
    }
    let n = parse_decimal(field).ok_or("mask")?;
    if n > 7 {
        return Err("mask");
    }
    Ok(Some(MASKS[n]))
}

fn parse_decimal(field: &str) -> Option<usize> {
    if field.is_empty() || !field.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    field.parse::<usize>().ok()
}

fn parse_qr(fields: &[&str]) -> Result<QrParams, &'static str> {
    if fields.len() != 5 {
        return Err("arity");
    }
    Ok(QrParams {
        input: hex_decode(fields[0])?,
        ecl: parse_ecl(fields[1])?,
        version: parse_version(fields[2])?,
        mode: parse_mode(fields[3])?,
        mask: parse_mask(fields[4])?,
    })
}

fn build_qr(params: &QrParams) -> Result<QRCode, QRCodeError> {
    let mut builder = QRBuilder::new(params.input.clone());
    if let Some(ecl) = params.ecl {
        builder.ecl(ecl);
    }
    if let Some(version) = params.version {
        builder.version(version);
    }
    if let Some(mode) = params.mode {
        builder.mode(mode);
    }
    if let Some(mask) = params.mask {
        builder.mask(mask);
    }
    builder.build()
}

fn error_name(err: &QRCodeError) -> &'static str {
    match err {
        QRCodeError::EncodedData => "EncodedData",
        QRCodeError::SpecifiedVersion => "SpecifiedVersion",
        QRCodeError::SpecifiedMode => "SpecifiedMode",
    }
}

fn format_qr_error(err: QRCodeError) -> String {
    format!("err {}", error_name(&err))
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

fn matrix_hex(qr: &QRCode) -> String {
    let len = qr.size * qr.size;
    let mut bytes = Vec::with_capacity(len);
    for module in &qr.data[..len] {
        bytes.push(module.0);
    }
    hex_encode(&bytes)
}

/// Shape + optional color parsed from the `<shapes>` field.
#[derive(Clone, Debug)]
struct ShapeSpec {
    shape: Shape,
    color: Option<String>,
}

#[derive(Clone, Debug)]
struct RenderOptions {
    margin: Option<usize>,
    module_color: Option<String>,
    background_color: Option<String>,
    shapes: Vec<ShapeSpec>,
    image: Option<String>,
    image_background_color: Option<String>,
    image_background_shape: Option<ImageBackgroundShape>,
    image_size: Option<f64>,
    image_gap: Option<f64>,
    image_position: Option<(f64, f64)>,
}

fn parse_usize_field(field: &str, reason: &'static str) -> Result<usize, &'static str> {
    parse_decimal(field).ok_or(reason)
}

fn parse_f64_field(field: &str, reason: &'static str) -> Result<f64, &'static str> {
    let value: f64 = field.parse().map_err(|_| reason)?;
    if !value.is_finite() {
        return Err(reason);
    }
    Ok(value)
}

fn parse_optional_color(field: &str, reason: &'static str) -> Result<Option<String>, &'static str> {
    if field == "-" {
        return Ok(None);
    }
    decode_text(field).map(Some).map_err(|_| reason)
}

fn parse_shapes(field: &str) -> Result<Vec<ShapeSpec>, &'static str> {
    if field == "-" {
        return Ok(Vec::new());
    }
    if field.is_empty() {
        return Err("shapes");
    }
    let mut out = Vec::new();
    for item in field.split(',') {
        if item.is_empty() {
            return Err("shapes");
        }
        let (index_text, color_text) = match item.split_once(':') {
            Some((index, color)) => (index, Some(color)),
            None => (item, None),
        };
        let index = parse_decimal(index_text).ok_or("shapes")?;
        if index >= SHAPES.len() {
            return Err("shapes");
        }
        let color = match color_text {
            Some(text) => Some(decode_text(text).map_err(|_| "shapes")?),
            None => None,
        };
        out.push(ShapeSpec {
            shape: SHAPES[index],
            color,
        });
    }
    Ok(out)
}

fn parse_image_shape(field: &str) -> Result<Option<ImageBackgroundShape>, &'static str> {
    match field {
        "-" => Ok(None),
        "S" => Ok(Some(ImageBackgroundShape::Square)),
        "C" => Ok(Some(ImageBackgroundShape::Circle)),
        "R" => Ok(Some(ImageBackgroundShape::RoundedSquare)),
        _ => Err("image_shape"),
    }
}

fn parse_position(field: &str) -> Result<Option<(f64, f64)>, &'static str> {
    if field == "-" {
        return Ok(None);
    }
    let (x, y) = field.split_once(',').ok_or("position")?;
    if y.contains(',') {
        return Err("position");
    }
    Ok(Some((
        parse_f64_field(x, "position")?,
        parse_f64_field(y, "position")?,
    )))
}

fn parse_render_options(fields: &[&str]) -> Result<RenderOptions, &'static str> {
    if fields.len() != 10 {
        return Err("arity");
    }
    let margin = if fields[0] == "-" {
        None
    } else {
        let value = parse_usize_field(fields[0], "margin")?;
        if value > MAX_MARGIN {
            return Err("margin");
        }
        Some(value)
    };
    let module_color = parse_optional_color(fields[1], "colour")?;
    let background_color = if fields[2] == "-" {
        None
    } else {
        Some(decode_text(fields[2]).map_err(|_| "background")?)
    };
    let shapes = parse_shapes(fields[3])?;
    let image = if fields[4] == "-" {
        None
    } else {
        Some(decode_text(fields[4]).map_err(|_| "image")?)
    };
    let image_background_color = if fields[5] == "-" {
        None
    } else {
        Some(decode_text(fields[5]).map_err(|_| "image_bg")?)
    };
    let image_background_shape = parse_image_shape(fields[6])?;
    let image_size = if fields[7] == "-" {
        None
    } else {
        Some(parse_f64_field(fields[7], "size")?)
    };
    let image_gap = if fields[8] == "-" {
        None
    } else {
        Some(parse_f64_field(fields[8], "gap")?)
    };
    let image_position = parse_position(fields[9])?;

    Ok(RenderOptions {
        margin,
        module_color,
        background_color,
        shapes,
        image,
        image_background_color,
        image_background_shape,
        image_size,
        image_gap,
        image_position,
    })
}

fn make_svg_builder(opts: &RenderOptions) -> SvgBuilder {
    let mut builder = SvgBuilder::default();
    if let Some(margin) = opts.margin {
        builder.margin(margin);
    }
    if let Some(color) = &opts.module_color {
        builder.module_color(Color::from(color.clone()));
    }
    if let Some(color) = &opts.background_color {
        builder.background_color(Color::from(color.clone()));
    }
    for spec in &opts.shapes {
        if let Some(color) = &spec.color {
            builder.shape_color(spec.shape, Color::from(color.clone()));
        } else {
            builder.shape(spec.shape);
        }
    }
    if let Some(image) = &opts.image {
        builder.image(image.clone());
    }
    if let Some(color) = &opts.image_background_color {
        builder.image_background_color(Color::from(color.clone()));
    }
    if let Some(shape) = opts.image_background_shape {
        builder.image_background_shape(shape);
    }
    if let Some(size) = opts.image_size {
        builder.image_size(size);
    }
    if let Some(gap) = opts.image_gap {
        builder.image_gap(gap);
    }
    if let Some((x, y)) = opts.image_position {
        builder.image_position(x, y);
    }
    builder
}

/// Process one protocol line (without its trailing newline) into one response line.
pub fn process_line(line: &str) -> String {
    if line.is_empty() {
        return "bad empty".to_string();
    }
    let fields: Vec<&str> = line.split(' ').collect();
    if fields.iter().any(|f| f.is_empty()) {
        return "bad spacing".to_string();
    }
    match fields[0] {
        "qr" => process_qr(&fields[1..]),
        "text" => process_text(&fields[1..]),
        "svg" => process_svg(&fields[1..]),
        "png" => process_png(&fields[1..]),
        "pngsize" => process_pngsize(&fields[1..]),
        _ => "bad unknown_command".to_string(),
    }
}

fn process_qr(fields: &[&str]) -> String {
    let params = match parse_qr(fields) {
        Ok(params) => params,
        Err(reason) => return format!("bad {reason}"),
    };
    let qr = match build_qr(&params) {
        Ok(qr) => qr,
        Err(err) => return format_qr_error(err),
    };
    let version = qr.version.expect("built QRCode always records version") as usize + 1;
    let ecl = ecl_letter(qr.ecl.expect("built QRCode always records ecl"));
    let mode = mode_letter(qr.mode.expect("built QRCode always records mode"));
    let mask = qr.mask.expect("built QRCode always records mask") as usize;
    format!(
        "ok {} {} {} {} {} {}",
        qr.size,
        version,
        ecl,
        mask,
        mode,
        matrix_hex(&qr)
    )
}

fn parse_qr_and_extra<'a>(
    fields: &'a [&'a str],
    extra: usize,
) -> Result<(QrParams, &'a [&'a str]), &'static str> {
    if fields.len() != 5 + extra {
        return Err("arity");
    }
    let params = parse_qr(&fields[..5])?;
    Ok((params, &fields[5..]))
}

fn process_text(fields: &[&str]) -> String {
    let (params, rest) = match parse_qr_and_extra(fields, 1) {
        Ok(parsed) => parsed,
        Err(reason) => return format!("bad {reason}"),
    };
    let style = match rest[0] {
        "unicode" => "unicode",
        "ascii" => "ascii",
        _ => return "bad style".to_string(),
    };
    let qr = match build_qr(&params) {
        Ok(qr) => qr,
        Err(err) => return format_qr_error(err),
    };
    // `to_str` reads FAST_QR_TERMINAL on every call, so select the style here.
    std::env::set_var("FAST_QR_TERMINAL", style);
    let text = qr.to_str();
    format!("ok {}", hex_encode(text.as_bytes()))
}

fn process_svg(fields: &[&str]) -> String {
    let (params, rest) = match parse_qr_and_extra(fields, 10) {
        Ok(parsed) => parsed,
        Err(reason) => return format!("bad {reason}"),
    };
    let opts = match parse_render_options(rest) {
        Ok(opts) => opts,
        Err(reason) => return format!("bad {reason}"),
    };
    let qr = match build_qr(&params) {
        Ok(qr) => qr,
        Err(err) => return format_qr_error(err),
    };
    let builder = make_svg_builder(&opts);
    let svg = builder.to_str(&qr);
    format!("ok {}", hex_encode(svg.as_bytes()))
}

fn fit_field(field: &str, reason: &'static str) -> Result<Option<u32>, &'static str> {
    if field == "-" {
        return Ok(None);
    }
    let value = parse_decimal(field).ok_or(reason)?;
    if value > u32::MAX as usize {
        return Err(reason);
    }
    Ok(Some(value as u32))
}

fn png_error(message: &str) -> String {
    format!("err {}", hex_encode(message.as_bytes()))
}

/// Output dimensions for a square SVG of `tree_size` modules, matching
/// `fast_qr`'s `ImageBuilder::fit` (f32 arithmetic and truncating casts).
fn output_dimensions(
    tree_size: usize,
    fit_width: Option<u32>,
    fit_height: Option<u32>,
) -> (u32, u32, f32) {
    let tree = tree_size as f32;
    let factor = match (fit_width, fit_height) {
        (Some(width), Some(height)) => (width as f32 / tree).min(height as f32 / tree),
        (Some(width), None) => width as f32 / tree,
        (None, Some(height)) => height as f32 / tree,
        (None, None) => 1.0_f32,
    };
    ((tree * factor) as u32, (tree * factor) as u32, factor)
}

fn pixels_over_limit(width: u32, height: u32) -> bool {
    (width as u64).saturating_mul(height as u64) > MAX_PIXELS
}


fn apply_image_builder(
    mut builder: ImageBuilder,
    opts: &RenderOptions,
    fit_width: Option<u32>,
    fit_height: Option<u32>,
) -> ImageBuilder {
    if let Some(margin) = opts.margin {
        builder.margin(margin);
    }
    if let Some(color) = &opts.module_color {
        builder.module_color(Color::from(color.clone()));
    }
    if let Some(color) = &opts.background_color {
        builder.background_color(Color::from(color.clone()));
    }
    for spec in &opts.shapes {
        if let Some(color) = &spec.color {
            builder.shape_color(spec.shape, Color::from(color.clone()));
        } else {
            builder.shape(spec.shape);
        }
    }
    if let Some(image) = &opts.image {
        builder.image(image.clone());
    }
    if let Some(color) = &opts.image_background_color {
        builder.image_background_color(Color::from(color.clone()));
    }
    if let Some(shape) = opts.image_background_shape {
        builder.image_background_shape(shape);
    }
    if let Some(size) = opts.image_size {
        builder.image_size(size);
    }
    if let Some(gap) = opts.image_gap {
        builder.image_gap(gap);
    }
    if let Some((x, y)) = opts.image_position {
        builder.image_position(x, y);
    }
    if let Some(width) = fit_width {
        builder.fit_width(width);
    }
    if let Some(height) = fit_height {
        builder.fit_height(height);
    }
    builder
}

fn process_pngsize(fields: &[&str]) -> String {
    let (params, rest) = match parse_qr_and_extra(fields, 12) {
        Ok(parsed) => parsed,
        Err(reason) => return format!("bad {reason}"),
    };
    let opts = match parse_render_options(&rest[..10]) {
        Ok(opts) => opts,
        Err(reason) => return format!("bad {reason}"),
    };
    let fit_width = match fit_field(rest[10], "fit_width") {
        Ok(value) => value,
        Err(reason) => return format!("bad {reason}"),
    };
    let fit_height = match fit_field(rest[11], "fit_height") {
        Ok(value) => value,
        Err(reason) => return format!("bad {reason}"),
    };
    let qr = match build_qr(&params) {
        Ok(qr) => qr,
        Err(err) => return png_error(&err.to_string()),
    };
    let builder = apply_image_builder(ImageBuilder::default(), &opts, fit_width, fit_height);
    match builder.to_bytes(&qr) {
        Ok(bytes) => format!("ok {}", bytes.len()),
        Err(err) => png_error(&err.to_string()),
    }
}

fn process_png(fields: &[&str]) -> String {
    let (params, rest) = match parse_qr_and_extra(fields, 12) {
        Ok(parsed) => parsed,
        Err(reason) => return format!("bad {reason}"),
    };
    let opts = match parse_render_options(&rest[..10]) {
        Ok(opts) => opts,
        Err(reason) => return format!("bad {reason}"),
    };
    let fit_width = match fit_field(rest[10], "fit_width") {
        Ok(value) => value,
        Err(reason) => return format!("bad {reason}"),
    };
    let fit_height = match fit_field(rest[11], "fit_height") {
        Ok(value) => value,
        Err(reason) => return format!("bad {reason}"),
    };
    let qr = match build_qr(&params) {
        Ok(qr) => qr,
        Err(err) => return png_error(&err.to_string()),
    };

    // Compute output dimensions before parsing or allocating anything, so an
    // absurd margin or fit cannot trigger a huge allocation.
    let margin = opts.margin.unwrap_or(4);
    let tree_size = qr.size + margin * 2;
    let (mut width, mut height, mut factor) = output_dimensions(tree_size, fit_width, fit_height);
    if pixels_over_limit(width, height) {
        return png_error(&format!(
            "image dimensions {width}x{height} exceed pixel limit {MAX_PIXELS}"
        ));
    }
    if width == 0 || height == 0 {
        return png_error(&format!("Failed to create a {width}x{height} pixmap"));
    }

    // Build the same SVG `ImageBuilder` would build and render it once.
    let svg_builder = make_svg_builder(&opts);
    let svg = svg_builder.to_str(&qr);
    let opt = usvg::Options::default();
    let tree = match usvg::Tree::from_str(&svg, &opt) {
        Ok(tree) => tree,
        Err(err) => return png_error(&format!("Failed to parse SVG: {err}")),
    };
    // Use the parsed tree's size for the final fit, as ImageBuilder does.
    let parsed_width = tree.size().width();
    if (parsed_width - tree_size as f32).abs() > f32::EPSILON {
        // Should never happen; still re-check dimensions from the real tree.
        let (w, h, f) = output_dimensions(parsed_width as usize, fit_width, fit_height);
        width = w;
        height = h;
        factor = f;
        if pixels_over_limit(width, height) {
            return png_error(&format!(
                "image dimensions {width}x{height} exceed pixel limit {MAX_PIXELS}"
            ));
        }
        if width == 0 || height == 0 {
            return png_error(&format!("Failed to create a {width}x{height} pixmap"));
        }
    }
    let mut pixmap = match Pixmap::new(width, height) {
        Some(pixmap) => pixmap,
        None => {
            return png_error(&format!("Failed to create a {width}x{height} pixmap"));
        }
    };
    resvg::render(
        &tree,
        Transform::from_scale(factor, factor),
        &mut pixmap.as_mut(),
    );
    let mut rgba = Vec::with_capacity(pixmap.pixels().len() * 4);
    for pixel in pixmap.pixels() {
        // Pixmap stores premultiplied RGBA8. tiny_skia's demultiply() divides
        // by alpha with round-half-up and returns (0, 0, 0, 0) for alpha 0.
        let straight = pixel.demultiply();
        rgba.extend_from_slice(&[
            straight.red(),
            straight.green(),
            straight.blue(),
            straight.alpha(),
        ]);
    }
    format!("ok {} {} {}", width, height, hex_encode(&rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_limit_boundary() {
        assert_eq!(MAX_PIXELS, 64_000_000);
        assert!(!pixels_over_limit(8000, 8000));
        assert!(pixels_over_limit(8000, 8001));
        assert!(pixels_over_limit(100_000, 100_000));
        // V1 size 21 + margin 52 on both sides = 125; 8000/125 = 64 exactly.
        let (w, h, f) = output_dimensions(21 + 2 * 52, Some(8000), Some(8000));
        assert_eq!((w, h), (8000, 8000));
        assert_eq!(f, 64.0);
        assert!(!pixels_over_limit(w, h));
        // 7999^2 is below, 8001^2 above.
        assert!(!pixels_over_limit(7999, 7999));
        assert!(pixels_over_limit(8001, 8001));
    }
}
