# bqr: API, limits and change rules

bqr is a QR code encoder and renderer for Blood 0.0.22, matching the Rust crate
`fast_qr` 0.15.0. This file is the reference for callers and for changes.

## Install and first use

From an empty directory:

```sh
blood new app
cd app
blood pkg add github:B-Kingston/bqr@v0.2.0 --path bqr
blood pkg add github:B-Kingston/bqr@v0.2.0 --path image --name bqr.image
blood pkg add github:B-Kingston/bqr@v0.2.0 --path io --name bqr.io --caps Env,Fs,Stdio
```

Each companion package fetches `bqr` from the same tag, so any one can be added
alone. Save an example below as `main.blood` in the new app and run its command.

Terminal (`examples/terminal.blood`, save as `main.blood`; run `blood run app.terminal`):

```blood
namespace app.terminal

pub fn main() -> u8 needs { std.sys.Env, std.sys.Stdio } {
    let code = bqr.encode(b"https://example.com/", bqr.Options.default()) catch { bqr.Error.EncodedData | bqr.Error.SpecifiedVersion | bqr.Error.SpecifiedMode | bqr.Error.InvalidSize => return 1u8 }
    bqr.io.print(code) catch { std.sys.IoError { .. } => return 1u8 }
    0u8
}
```

SVG (`examples/svg.blood`, save as `main.blood`; run `blood run app.svg`):

```blood
namespace app.svg

pub fn main() -> u8 needs { std.sys.Fs } {
    let code = bqr.encode(b"https://example.com/", bqr.Options.default()) catch { bqr.Error.EncodedData | bqr.Error.SpecifiedVersion | bqr.Error.SpecifiedMode | bqr.Error.InvalidSize => return 1u8 }
    let svg = bqr.to_svg(code, bqr.SvgOptions.default().with_margin(2u64))
    bqr.io.write_text_file("qr.svg", svg) catch { std.sys.IoError { .. } => return 1u8 }
    0u8
}
```

PNG with a logo (`examples/png_logo.blood`, save as `main.blood`; run `blood run app.png_logo`):

```blood
namespace app.png_logo

pub fn main() -> u8 needs { std.sys.Fs } {
    let code = bqr.encode(b"https://example.com/", bqr.Options.default().with_ecl(.H)) catch { bqr.Error.EncodedData | bqr.Error.SpecifiedVersion | bqr.Error.SpecifiedMode | bqr.Error.InvalidSize => return 1u8 }
    let logo = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'%3E%3Ccircle cx='4' cy='4' r='4' fill='%23e63946'/%3E%3C/svg%3E"
    let svg = bqr.SvgOptions.default()
        .with_image(logo)
        .with_image_background_color(bqr.Color.from_text("#ffffff"))
    let options = bqr.image.Options.default().with_svg(svg).with_fit_width(370u64)
    let png = bqr.image.to_png(code, options) catch { bqr.image.Error.ZeroSize { .. } | bqr.image.Error.TooLarge { .. } | bqr.image.Error.UnsupportedShape | bqr.image.Error.UnsupportedSvgFeature { .. } | bqr.image.Error.NoPainter => return 1u8 }
    std.sys.Fs.write("qr.png", png.into_vec()) catch { std.sys.IoError { .. } => return 1u8 }
    0u8
}
```

## Layout

- `bqr/`: package `bqr` (core, `caps: []`, no dependencies). `code.blood`,
  `types.blood`, `encode*.blood`, `matrix.blood`, `svg*.blood`, `text.blood`,
  `module.blood`, `shape.blood`, `color.blood`; helpers in `encode/` and `matrix/`;
  tests beside the code and in `ported/` (ported fast_qr and qrcode tests).
- `image/`: package `bqr.image`, depending on `bqr`, Blood's `image` and `svg`
  packages; PNG, pixmap and embedded-logo rendering.
- `io/`: package `bqr.io`, depending on `bqr`; terminal printing and file helpers.
- `examples/`: the README and AGENTS examples plus `minimal.blood` for size
  checks; `example_tests.blood` runs them and compares the text in both docs.
- `tests/traps/`: test-only `bqr.traps` package for trap checks.
- `docs/`: logo, social image, ported test notes and bandage notes.

## Checks

With Blood, Clang/lld and bandage available:

```sh
blood pkg fetch
blood check
blood lint
blood test
bandage --baseline bandage-baseline.json --fail-on error
```

Expected values from fast_qr 0.15.0 are constants in the tests; never change one
to get a pass.

CI also runs `blood test --release`, `--asan` and `--ubsan`, scans codes with
`zbarimg` (install it to run those tests here; without it they pass unscanned), and
runs the tests named `random:` on new seeds. Repeat a failing seed with
`blood test -k "random:" --seed N`.

## Core API (`bqr`)

Types and constructors:

```blood
pub enum Ecl { L, M, Q, H }
pub enum Mode { Numeric, Alphanumeric, Byte }
pub enum Mask { Checkerboard, HorizontalLines, VerticalLines, DiagonalLines,
                LargeCheckerboard, Fields, Diamonds, Meadow }
pub enum Version { V01 ... V40 }
pub fn Mask.number(m: Mask) -> u64
pub fn Mask.from_number(n: u64) -> Option<Mask>
pub fn Version.number(v: Version) -> u64
pub fn Version.from_number(n: u64) -> Option<Version>
pub enum Error { EncodedData, SpecifiedVersion, SpecifiedMode, InvalidSize }
pub fn Error.message(e: Error) -> str
pub const MAX_WIDTH: u64 = 177
pub const ROW_WORDS: u64 = 3
pub const MAX_CODEWORDS: u64 = 3706

pub struct Bits { pub words: [u64; 531] }
pub struct QrCode {
    pub version: Version
    pub ecl: Ecl
    pub mask: Mask
    pub mode: Mode
    // private bits and size
}
pub struct Options {
    pub ecl: Option<Ecl> = .None
    pub mode: Option<Mode> = .None
    pub version: Option<Version> = .None
    pub mask: Option<Mask> = .None
}
pub fn Options.default() -> Options
pub fn Options.with_ecl(o: Options, ecl: Ecl) -> Options
pub fn Options.with_mode(o: Options, mode: Mode) -> Options
pub fn Options.with_version(o: Options, version: Version) -> Options
pub fn Options.with_mask(o: Options, mask: Mask) -> Options
pub fn encode(input: [u8], options: Options) -> QrCode fails { Error }
pub fn QrCode.default(size: u64) -> QrCode fails { Error }
pub fn QrCode.size(q: QrCode) -> u64
pub fn QrCode.is_dark(q: QrCode, y: u64, x: u64) -> bool
pub fn QrCode.module(q: QrCode, y: u64, x: u64) -> Module
pub fn QrCode.get_module(q: QrCode, y: u64, x: u64) -> Option<Module>
pub fn QrCode.row_word(q: QrCode, y: u64, i: u64) -> u64
pub fn QrCode.set(mut q: QrCode, y: u64, x: u64, dark: bool)
pub fn QrCode.toggle(mut q: QrCode, y: u64, x: u64)
pub fn QrCode.to_modules(q: QrCode) -> Vec<u8>
pub fn QrCode.to_text(q: QrCode) -> str
pub fn QrCode.to_text_into(q: QrCode, mut out: std.bytes.Bytes)
pub fn QrCode.to_ascii(q: QrCode) -> str
pub fn QrCode.to_ascii_into(q: QrCode, mut out: std.bytes.Bytes)
```

Modules, shapes and colours:

```blood
pub enum ModuleType { Data, FinderPattern, Alignment, Timing, Format, Version, DarkModule, Empty }
pub fn ModuleType.to_u8(t: ModuleType) -> u8
pub fn ModuleType.from_u8(value: u8) -> Option<ModuleType>
pub struct Module { pub raw: u8 }
pub const Module.DARK: bool = true
pub const Module.LIGHT: bool = false
pub fn Module.new(value: bool, ty: ModuleType) -> Module
pub fn Module.data(value: bool) -> Module
pub fn Module.finder_pattern(value: bool) -> Module
pub fn Module.alignment(value: bool) -> Module
pub fn Module.timing(value: bool) -> Module
pub fn Module.format(value: bool) -> Module
pub fn Module.version(value: bool) -> Module
pub fn Module.dark(value: bool) -> Module
pub fn Module.empty(value: bool) -> Module
pub fn Module.from_bool(value: bool) -> Module
pub fn Module.value(m: Module) -> bool
pub fn Module.module_type(m: Module) -> ModuleType
pub fn Module.set(mut m: Module, value: bool)
pub fn Module.toggle(mut m: Module)

pub enum Shape { Square, Circle, RoundedSquare, Vertical, Horizontal, Diamond,
                 Command(fn(u64, u64, Module) -> str) }
pub enum ImageBackgroundShape { Square, Circle, RoundedSquare }
pub fn Shape.from_text(s: str) -> Shape
pub fn Shape.name(shape: Shape) -> str
pub fn ImageBackgroundShape.from_text(s: str) -> ImageBackgroundShape
pub fn ImageBackgroundShape.name(shape: ImageBackgroundShape) -> str

pub struct Color { /* private text */ }
pub fn Color.from_text(s: str) -> Color
pub fn Color.from_owned(move s: str) -> Color
pub fn Color.from_rgb(r: u8, g: u8, b: u8) -> Color
pub fn Color.from_rgba(r: u8, g: u8, b: u8, a: u8) -> Color
pub fn Color.from_bytes(color: [u8]) -> Color
pub fn Color.text(c: Color) -> view str from { c }
pub fn Color.to_str(c: Color) -> str
pub fn rgba2hex(color: [u8; 4]) -> str
```

SVG:

```blood
pub struct ShapeLayer { pub shape: Shape, pub color: Option<Color> }
pub struct SvgOptions {
    pub margin: u64 = 4
    pub module_color: Color = Color.from_rgb(0, 0, 0)
    pub background_color: Color = Color.from_rgb(255, 255, 255)
    pub shapes: Vec<ShapeLayer> = Vec.new()
    pub image: Option<str> = .None
    pub image_background_color: Color = Color.from_rgb(255, 255, 255)
    pub image_background_shape: ImageBackgroundShape = .Square
    pub image_size: Option<f64> = .None
    pub image_gap: Option<f64> = .None
    pub image_position: Option<(f64, f64)> = .None
}
pub fn SvgOptions.default() -> SvgOptions
pub fn SvgOptions.with_margin(move o: SvgOptions, margin: u64) -> SvgOptions
pub fn SvgOptions.with_module_color(move o: SvgOptions, move color: Color) -> SvgOptions
pub fn SvgOptions.with_background_color(move o: SvgOptions, move color: Color) -> SvgOptions
pub fn SvgOptions.with_shape(move o: SvgOptions, shape: Shape) -> SvgOptions
pub fn SvgOptions.with_shape_color(move o: SvgOptions, shape: Shape, move color: Color) -> SvgOptions
pub fn SvgOptions.with_image(move o: SvgOptions, move image: str) -> SvgOptions
pub fn SvgOptions.with_image_background_color(move o: SvgOptions, move color: Color) -> SvgOptions
pub fn SvgOptions.with_image_background_shape(move o: SvgOptions, shape: ImageBackgroundShape) -> SvgOptions
pub fn SvgOptions.with_image_size(move o: SvgOptions, image_size: f64) -> SvgOptions
pub fn SvgOptions.with_image_gap(move o: SvgOptions, gap: f64) -> SvgOptions
pub fn SvgOptions.with_image_position(move o: SvgOptions, x: f64, y: f64) -> SvgOptions
pub fn image_geometry(options: SvgOptions, n: u64) -> Option<(f64, f64, f64, f64)>
pub fn to_svg(q: QrCode, options: SvgOptions) -> str
pub fn to_svg_into(q: QrCode, options: SvgOptions, mut out: std.bytes.Bytes) -> u64
```

`to_svg` matches `fast_qr::convert::svg::SvgBuilder::to_str`. Default render
options match fast_qr: 4-module margin, black modules, white background, square
shape. Layer colours are painted in list order. `image_geometry` returns None
unless `n` is 21..177 in steps of 4. `to_path` and `format_decimal_2` are private
package helpers. `Shape.Command` callbacks are invoked layer by layer, unlike
fast_qr's module-interleaved order; observable call order can differ for
side-effecting callbacks.

## `bqr.image` API

```blood
pub const MAX_PIXELS: u64 = 134_217_728       // 128 Mi pixels
pub const MAX_MODULE_SIDE: u64 = 4_000_000    // margin*2 + module width guard
pub const MAX_IMAGE_BYTES: u64 = 16_777_216   // encoded picture limit
pub const MAX_IMAGE_PIXELS: u64 = 16_777_216  // decoded picture pixels

pub struct Options {
    pub svg: bqr.SvgOptions = bqr.SvgOptions.default()
    pub fit_width: Option<u64> = .None
    pub fit_height: Option<u64> = .None
    pub image_bytes: Option<Vec<u8>> = .None
    pub painter: Option<Painter> = all_pictures()   // .None from Options.default()
}
pub struct Painter { /* private */ }
pub fn all_pictures() -> Option<Painter>
pub fn Options.default() -> Options
pub fn Options.with_svg(move o: Options, move svg: bqr.SvgOptions) -> Options
pub fn Options.with_fit_width(move o: Options, width: u64) -> Options
pub fn Options.with_fit_height(move o: Options, height: u64) -> Options
pub fn Options.with_image_bytes(move o: Options, move bytes: Vec<u8>) -> Options
pub fn Options.with_image_file(move o: Options, move href: str, move bytes: Vec<u8>) -> Options

pub struct Pixmap { pub width: u64, pub height: u64, pub pixels: Vec<u8> }
pub struct PixmapReport { pub pixmap: Pixmap, pub notices: Vec<ImageNotice> }
pub struct PngReport { pub png: std.bytes.Bytes, pub notices: Vec<ImageNotice> }
pub fn to_pixmap(q: bqr.QrCode, options: Options) -> Pixmap fails { Error }
pub fn to_png(q: bqr.QrCode, options: Options) -> std.bytes.Bytes fails { Error }
pub fn to_pixmap_report(q: bqr.QrCode, options: Options) -> PixmapReport fails { Error }
pub fn to_png_report(q: bqr.QrCode, options: Options) -> PngReport fails { Error }

// Square modules in two straight RGBA colours, and no decoder in the program
pub struct PlainOptions {
    pub margin: u64 = 4
    pub dark: [u8; 4] = [0, 0, 0, 255]
    pub light: [u8; 4] = [255, 255, 255, 255]
    pub fit_width: Option<u64> = .None
    pub fit_height: Option<u64> = .None
}
pub fn PlainOptions.default() -> PlainOptions
pub fn PlainOptions.with_margin(o: PlainOptions, margin: u64) -> PlainOptions
pub fn PlainOptions.with_colors(o: PlainOptions, dark: [u8; 4], light: [u8; 4]) -> PlainOptions
pub fn PlainOptions.with_fit_width(o: PlainOptions, width: u64) -> PlainOptions
pub fn PlainOptions.with_fit_height(o: PlainOptions, height: u64) -> PlainOptions
pub fn plain_png(q: bqr.QrCode, options: PlainOptions) -> std.bytes.Bytes fails { Error }
pub fn plain_pixmap(q: bqr.QrCode, options: PlainOptions) -> Pixmap fails { Error }

pub enum Error { ZeroSize { width: u64, height: u64 },
                 TooLarge { width: u64, height: u64 },
                 UnsupportedShape,
                 UnsupportedSvgFeature { feature: SvgFeature },
                 NoPainter }
pub fn Error.message(e: Error) -> str
pub enum SvgFeature { StyleSheet, Text, Mask, Filter, ClipPath, RadialGradient,
    Pattern, Marker, Animation, Script, Switch, StrokeDash, BlendMode,
    ShapeRendering, ColorInterpolation, NestedSvg, ImageElement, RootTransform,
    TooLarge, ForeignObject, Doctype, TransformOrigin, PaintOrder,
    BackgroundColor, CssColorFunction, VectorEffect }
pub enum ImageNotice { NotAPath, InvalidDataUri, InvalidBase64,
    UnsupportedMediaType, NotAnImage, TooLarge, PixelLimit, InvalidSize,
    DecodeFailed, SvgMalformed, SvgTooLarge }
```

Pixels are straight (non-premultiplied) RGBA8, row-major, four bytes per pixel;
this differs from fast_qr's public premultiplied `Pixmap`. `to_png` uses a 1-bit
indexed PNG for the two-colour square case, compressed by `image/deflate.blood`
(repeated rows become copies; pictures up to 1 KB with few repeats are parsed as
`std.compress.deflate` does, without linking it); the `image` package's filtered RGB/RGBA PNG encoder for
other images up to its raster limit (adaptive row filters chosen by sampling),
and an unfiltered fallback for larger images.
Without shapes or a logo, `plain_png` and `plain_pixmap` give the same output as
`to_png` and `to_pixmap` for opaque colours. A program that calls only them is
about 0.2 MB, against 0.6 MB for `to_png` and 1.8 MB with a logo.
`Options.default()` has no `painter`, the code that draws a logo, so a program without
logos does not hold the picture decoders. `with_svg`, `with_image_bytes`,
`with_image_file` and an `Options { .. }` literal add it. Setting `o.svg.image` or `o.svg`
on `Options.default()` directly does not: a logo then fails `NoPainter` until
`o.painter = bqr.image.all_pictures()`. For shapes or colours without the decoders, use
`Options { svg, painter: .None }`.
Notices describe broken or skipped embedded pictures; they never cause failure.
Data URIs and declared SVG decode in-package. Local paths need bytes in
`Options.image_bytes` (use `bqr.io.read_image_file`); the rasterizer never opens
files.

Logo sizing: `image_size` sets the logo width in modules; test decoding after
choosing a size, especially at low error correction levels.

Known pixel differences from fast_qr: JPEG decoding follows
libjpeg-turbo/Pillow rounding while fast_qr uses zune-jpeg, so pixels can
differ; CMYK JPEGs reproduce fast_qr's zune-jpeg row layout. Nested SVG
rendering through Blood's `svg` package is visually close but not byte/pixel
identical to resvg/usvg, and unsupported SVG features fail
`UnsupportedSvgFeature`. Golden PNG tests cover the rendered JPEG, CMYK, WebP,
GIF and nested-SVG cases.

Limits and errors: dimensions use `f32` scale and truncating conversion as
fast_qr; `margin*2 + size` above `MAX_MODULE_SIDE` or output area above
`MAX_PIXELS` fails `TooLarge` before allocation; zero dimensions fail
`ZeroSize`; unsupported SVG features fail `UnsupportedSvgFeature`. Picture
bytes and pixels are bounded by `MAX_IMAGE_BYTES` and `MAX_IMAGE_PIXELS`.
Invalid or non-finite geometry is parsed and skipped as in usvg; tests cover
non-finite positions, huge sizes and overflowing image transforms.

## Differences from fast_qr

- `QrCode` metadata fields are concrete enums, not options. `QrCode.default`
  validates 21..177 in steps of 4 (`Error.InvalidSize`) and sets version, `Ecl.Q`,
  `Mask.Checkerboard` and `Mode.Byte`; fast_qr accepts other sizes and leaves
  those fields `None`.
- `Color.from_bytes` accepts 3 or 4 bytes and returns white for other lengths.
- `QRCode::to_str` is split into `to_text`/`to_ascii`; `bqr.io.TerminalStyle` and
  `bqr.io.print` select the style from `FAST_QR_TERMINAL`.
- `Color` stores its text privately; use `Color.text` or `Color.to_str`.
- `bqr.image` returns straight RGBA8 `Pixmap`; fast_qr exposes premultiplied
  pixels. `MAX_PIXELS`, `MAX_MODULE_SIDE`, `MAX_IMAGE_BYTES`, `MAX_IMAGE_PIXELS`,
  `ImageNotice`, `SvgFeature`, `Painter`, `all_pictures`, `PlainOptions`, `plain_png`, `plain_pixmap` and the
  typed `bqr.image.Error` messages are bqr additions or limits.
- Local image hrefs are never opened; pass bytes with `Options.image_bytes` or
  `with_image_file`. fast_qr's usvg may read local paths.
- JPEG rounding differs from fast_qr's zune-jpeg; CMYK JPEGs reproduce fast_qr's
  zune-jpeg row layout. Nested SVG rendering is visually close but not
  pixel-identical to resvg/usvg, and unsupported SVG features fail
  `Error.UnsupportedSvgFeature` where fast_qr/usvg may render them.
- Custom `Shape.Command` layers fail `Error.UnsupportedShape` in the rasterizer;
  `bqr.to_svg` supports them.
- `bqr.image` and `bqr` have no `to_file`; use `bqr.io.write_text_file` or
  `std.sys.Fs.write`. `bqr.io` adds `write_text_file`, `read_image_file`,
  `read_image_file_default` and bounds reads.
- PNG encoding uses a 1-bit palette path or Blood's `image` PNG encoder; decoded
  pixels match fast_qr where JPEG/SVG decoding does not differ, but encoded PNG
  bytes and sizes differ.

## `bqr.io` API

```blood
pub const MAX_IMAGE_FILE_BYTES: u64 = 16_777_216
pub enum TerminalStyle { Ascii, Unicode }
pub fn TerminalStyle.from_env_value(value: Option<str>) -> TerminalStyle
pub fn TerminalStyle.from_env_value_or(value: Option<str>, fallback: TerminalStyle) -> TerminalStyle
pub fn TerminalStyle.detect() -> TerminalStyle
pub fn terminal_style() -> TerminalStyle needs { std.sys.Env }
pub fn print(q: bqr.QrCode) needs { std.sys.Env, std.sys.Stdio } fails { std.sys.IoError }
pub fn write_text_file(path: str, text: str) needs { std.sys.Fs } fails { std.sys.IoError }
pub fn read_image_file(path: str, max_bytes: u64) -> Vec<u8> needs { std.sys.Fs } fails { std.sys.IoError }
pub fn read_image_file_default(path: str) -> Vec<u8> needs { std.sys.Fs } fails { std.sys.IoError }
```

`FAST_QR_TERMINAL` selects `ascii` or `unicode`; anything else uses the
platform default (ASCII on Windows, Unicode elsewhere). `print` writes the
code followed by one newline. `write_text_file` replaces the file atomically.
`read_image_file` reads a regular file and refuses files above `max_bytes`
before allocating.

## Rules for changes

- Any input gives a code or an `Error`; a runtime trap on any input is a bug.
  Exceptions are documented accessors (`is_dark`, `module`, `row_word`, `set`,
  `toggle`, `Module.module_type`) that trap outside their valid range.
- Encoding performs no heap allocation beyond the returned value. Constant
  tables that can be derived are derived in a `const` or checked by a test that
  derives them another way.
- Match fast_qr 0.15.0 where observable, quirks included; when the standard
  differs from fast_qr, follow fast_qr and say so in a comment. Record intentional
  differences in this file.
- Do not add dependencies to `bqr`; keep `bqr.image` and `bqr.io` separate.
  Everything in this repository is Blood; no other language is needed to build or
  test it.
- No duplicated helpers inside a package; shared helpers are private and named
  once. Keep `bandage --baseline bandage-baseline.json --fail-on error` clean.
- Never weaken, skip or delete a test to get a pass. Update ported test notes when
  adding or moving tests; every runnable example in README.md and AGENTS.md must be
  the matching file under `examples/`, compared textually and run by
  `examples/example_tests.blood`.
- Keep license notices current when porting or adapting code; see `THIRD_PARTY_NOTICES`.
