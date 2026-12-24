# Oracle line protocol (fast_qr 0.15.0)

`oracle` reads requests from stdin and writes exactly one response line per
request line to stdout, flushing after every line. It runs until EOF and never
panics or aborts on malformed input. The process writes nothing else to stdout
or stderr in normal operation.

## Framing and tokens

- A request is one line terminated by `\n`. A trailing `\r` immediately before
  the `\n` is stripped (so CRLF works). A final line without `\n` is processed.
- Lines are read as bytes. A line that is not valid UTF-8 gets `bad utf8`.
- Tokens are separated by exactly one ASCII space (`0x20`). A leading,
  trailing, or consecutive space produces an empty token and is rejected with
  `bad spacing`. Tabs are not separators (they stay in a token and fail that
  field's parser). Empty lines get `bad empty`.
- Commands and fixed keywords are case-sensitive: `qr`, `text`, `svg`, `png`.
- An unknown first token gets `bad unknown_command`.
- Every malformed request gets a response beginning with `bad ` followed by a
  single reason token (lowercase snake_case, no spaces). The reasons are listed
  at the end of this file; clients should treat any `bad ...` as a protocol
  error rather than relying on the reason text.
- **Bytes** are encoded as lowercase hexadecimal (`0-9a-f`), two characters per
  byte. The empty byte string is written as a single `.`. On input, hex fields
  accept only lowercase hex digits, an even number of digits, or the exact
  token `.`; uppercase hex, odd length, and empty tokens are rejected.
  `sha256:` prefixes appearing in golden files are *not* accepted by the
  oracle, only written by the `corpus` generator (see `golden/README.md`).
- A **hex-encoded UTF-8 text** field is decoded as bytes with the rule above,
  then required to be valid UTF-8 (`.` decodes to the empty string). It is
  passed unchanged to `fast_qr` (for example `Color::from(String)` or
  `SvgBuilder::image(String)`).
- Decimal integer fields consist of ASCII digits only (`0-9`; leading zeros
  are accepted). Signs and whitespace are rejected. Floating-point fields use
  Rust's `f64::from_str` grammar and must be finite (no `NaN`/`inf`).
- Limits enforced by the protocol itself:
  - `margin` ≤ 1,000,000.
  - `fit-width` and `fit-height` are decimal integers in 0..=4294967295
    (any value that computes above the PNG pixel limit is rejected before
    allocation, never clamped).
  - All `f64` fields must be finite.
- There is no separate limit on input length; an input too long for any QR code
  is answered by the normal `err EncodedData` path.

## Common QR fields

Five fields appear first in every command, in this order:

```
<input-hex> <ecl> <version> <mode> <mask>
```

| field | accepted values | meaning |
|---|---|---|
| `input-hex` | hex bytes or `.` | data to encode (`.`) is the empty input |
| `ecl` | `L` `M` `Q` `H` `-` | error correction level; `-` leaves `QRCode.ecl = None` (fast_qr default Q) |
| `version` | `1`..`40` or `-` | forced version; `-` lets fast_qr pick the smallest fitting version |
| `mode` | `N` `A` `B` `-` | Numeric / Alphanumeric / Byte; `-` lets fast_qr choose |
| `mask` | `0`..`7` or `-` | forced mask number; `-` chooses the lowest-penalty mask |

Construction is exactly what `QRBuilder` does:

```rust
let mut b = QRBuilder::new(input); // input is copied into the builder's Vec<u8>
if let Some(ecl) = ecl { b.ecl(ecl); }
if let Some(version) = version { b.version(version); }
if let Some(mode) = mode { b.mode(mode); }
if let Some(mask) = mask { b.mask(mask); }
b.build()
```

Fast_qr details that the oracle preserves:

- Automatic mode: Numeric if every byte is an ASCII digit, else Alphanumeric
  if every byte is a QR alphanumeric character (`0-9 A-Z space $ % * + - . / :`),
  else Byte. The empty input therefore chooses Numeric.
- An explicit mode whose character set does not contain every input byte fails
  with `SpecifiedMode`.
- Version lookup happens before applying a forced version: an input too large
  for version 40 in that mode/ECL fails with `EncodedData` even when version 40
  is forced; an input that fits a version larger than the forced version fails
  with `SpecifiedVersion`. A forced version larger than needed is accepted and
  the returned code has that larger version (padded).
- Masks are numbered 0..7: 0 Checkerboard, 1 HorizontalLines, 2 VerticalLines,
  3 DiagonalLines, 4 LargeCheckerboard, 5 Fields, 6 Diamonds, 7 Meadow.
  fast_qr still evaluates all eight masks internally even when one is forced,
  but writes the forced mask into the output. The response reports the mask
  actually written.
- `QRCode.data` contains `Module(u8)`: bit 0 is the dark/light value, bits
  1..3 (`value >> 1`) are the module type (Data=0, FinderPattern=1, Alignment=2,
  Timing=3, Format=4, Version=5, DarkModule=6, Empty=7). The matrix bytes are
  row-major: index `y * size + x`.

Errors from QR construction are:

- `err EncodedData`
- `err SpecifiedVersion`
- `err SpecifiedMode`

## Commands

### `qr`

```
qr <input-hex> <ecl> <version> <mode> <mask>
```

Exactly 5 fields after `qr` (6 space-separated tokens total).

Success response:

```
ok <size> <version> <ecl> <mask> <mode> <matrix-hex>
```

- `size` is the module width/height in modules (21..177).
- `version` is 1..40, the actual version used.
- `ecl` is the actual letter `L`/`M`/`Q`/`H`.
- `mask` is 0..7, the actual applied mask.
- `mode` is `N`/`A`/`B`, the actual mode.
- `matrix-hex` is lowercase hex of the first `size * size` bytes of
  `QRCode.data` (the raw `Module.0` byte values). It is never empty.

On QR errors the response is `err <EncodedData|SpecifiedVersion|SpecifiedMode>`.

### `text`

```
text <input-hex> <ecl> <version> <mode> <mask> <unicode|ascii>
```

Exactly 6 fields after `text`. The last field selects the terminal style by
setting `FAST_QR_TERMINAL` to `unicode` or `ascii` for the call, then calling
`QRCode::to_str()`.

Success response:

```
ok <hex-of-to_str-utf8-bytes>
```

The bytes are the exact UTF-8 output of `to_str()` (no extra newline is added
by the oracle). Unicode mode uses `█`, `▀`, `▄` with a one-module border; ASCII
mode uses `##` and two spaces per module, one row per line, with a one-module
border. QR construction errors answer `err <EncodedData|SpecifiedVersion|SpecifiedMode>`.

### `svg`

```
svg <input-hex> <ecl> <version> <mode> <mask> <margin> <module-colour> <background> <shapes> <image> <image-bg> <image-shape> <size> <gap> <x,y>
```

Exactly 15 fields after `svg` (10 render fields after the 5 common ones, in
this exact order):

1. `margin`: `-` (do not call `margin()`, fast_qr default 4) or decimal
   integer 0..=1,000,000.
2. `module-colour`: `-` (default `#000000`) or hex-encoded UTF-8 text passed to
   `Builder::module_color(Color::from(String))`.
3. `background`: `-` (default `#FFFFFF`) or hex-encoded UTF-8 text passed to
   `Builder::background_color(Color::from(String))`.
4. `shapes`: `-` (no shape calls; fast_qr's default is square) or a
   comma-separated list with no empty item. Each item is
   `<index>` or `<index>:<colour-hex-text>`:
   - index 0 Square, 1 Circle, 2 RoundedSquare, 3 Vertical, 4 Horizontal,
     5 Diamond;
   - no colon calls `shape(shape)`; with colon calls
     `shape_color(shape, Color::from(colour_text))` (the colour text is
     hex-encoded UTF-8; `.` is the empty string).
   Items are added in order; duplicates are allowed and create the same number
   of `<path>` elements as there are items.
5. `image`: `-` (do not call `image()`) or hex-encoded UTF-8 text passed to
   `Builder::image(String)`. The string is embedded verbatim (XML-escaped by
   fast_qr); the oracle never fetches paths or URLs.
6. `image-bg`: `-` (default `#FFFFFF`) or colour for
   `Builder::image_background_color`.
7. `image-shape`: `S` Square, `C` Circle, `R` RoundedSquare, or `-` (leave
   default Square).
8. `size`: `-` (do not call `image_size`) or finite `f64` passed to
   `Builder::image_size`.
9. `gap`: `-` (do not call `image_gap`) or finite `f64` passed to
   `Builder::image_gap`.
10. `x,y`: `-` (do not call `image_position`) or two finite `f64` values
    separated by one comma, passed as `image_position(x, y)`.

Setters are applied in the order listed above (margin, module colour,
background, shapes in list order, image, image background colour, image
background shape, size, gap, position). Colours are not validated as CSS;
`fast_qr` only XML-escapes `& < > " '` when rendering.

Success response:

```
ok <hex-of-SvgBuilder::to_str(&qr)-utf8-bytes>
```

QR construction errors answer `err <EncodedData|SpecifiedVersion|SpecifiedMode>`.

### `png`

```
png <input-hex> <ecl> <version> <mode> <mask> <margin> <module-colour> <background> <shapes> <image> <image-bg> <image-shape> <size> <gap> <x,y> <fit-width> <fit-height>
```

Exactly 17 fields after `png`: the same 10 render fields as `svg`, followed by:

16. `fit-width`: `-` (do not call `fit_width`) or decimal integer 0..=4294967295.
17. `fit-height`: `-` (do not call `fit_height`) or decimal integer 0..=4294967295.

The render fields build the same SVG options as `svg` (margin defaults to 4).

**Dimensions and pixel limit (checked before allocation or rendering).** The
SVG is square with a tree size of `n = 2 * margin + qr.size`. Output dimensions
are computed exactly like `fast_qr`'s `ImageBuilder::fit` using `f32`:

```
factor = match (fit_width, fit_height) {
    (Some(w), Some(h)) => min(w as f32 / n, h as f32 / n),
    (Some(w), None) => w as f32 / n,
    (None, Some(h)) => h as f32 / n,
    (None, None) => 1.0,
}
width = (n as f32 * factor) as u32
height = (n as f32 * factor) as u32
```

The output area limit is **64,000,000 pixels** (`64_000_000`, inclusive:
`width * height <= MAX_PIXELS` is accepted). If the computed area is above
the limit, the oracle answers before parsing or rendering:

```
err <hex of "image dimensions {width}x{height} exceed pixel limit 64000000">
```

It never clamps the dimensions and never allocates the pixmap. For example,
`png 41 M - - - 100000 ...` computes 200021×200021 = 40,008,400,441 pixels and
is rejected immediately. If either dimension is 0, it answers with the same
text `fast_qr` uses (`Failed to create a {width}x{height} pixmap`).

**Single render.** On accepted dimensions, the oracle builds the SVG string
with the same `SvgBuilder` options, parses it once with `usvg::Options::default()`
and renders it once with `resvg::render` into a `tiny_skia::Pixmap` (the exact
body of `ImageBuilder::render`; it does not call `to_pixmap` after a probe, so
there is no second render). Parse failures answer
`err <hex of "Failed to parse SVG: {err}">`.

Success response:

```
ok <width> <height> <rgba-hex>
```

- `width` and `height` are the `resvg::tiny_skia::Pixmap` dimensions in pixels.
- `rgba-hex` is lowercase hex of `width * height * 4` bytes, row-major
  (`for y in 0..height { for x in 0..width { ... } }`) with channels
  `R G B A`, **straight (non-premultiplied) alpha**.

Conversion details: `fast_qr` renders through `resvg` into a
`tiny_skia::Pixmap`, whose internal pixels are premultiplied RGBA8. For each
pixel the oracle calls `PremultipliedColorU8::demultiply()` (tiny_skia 0.11.4)
and emits `(red(), green(), blue(), alpha())`. That helper returns an opaque
pixel unchanged; otherwise it divides each colour channel by `alpha / 255.0`,
adds 0.5, and truncates to `u8` (so alpha 0 yields `0,0,0,0`).

Error response: `png` reports failures after syntax parsing as

```
err <text-hex>
```

where `text-hex` is lowercase hex of the UTF-8 error text. If QR construction
failed, the text is the `QRCodeError` `Display` string:
`Data too big to be encoded`, `Specified version too low to contain data`, or
`Data cannot be encoded in the specified mode`. Render failures use the same
`ImageError` `Display` strings as `fast_qr` (for example
`Failed to create a 0x0 pixmap` for `fit-width=0`, the pixel-limit message
above, or an SVG parse error).

## `bad` reasons

The current implementation emits these reason tokens (informational, no
spaces):

`empty`, `spacing`, `unknown_command`, `arity`, `input_hex`, `ecl`, `version`,
`mode`, `mask`, `style`, `margin`, `colour`, `background`, `shapes`, `image`,
`image_bg`, `image_shape`, `size`, `gap`, `position`, `fit_width`,
`fit_height`, `utf8`.

`utf8` is produced both for a non-UTF-8 input line and for hex-encoded text
fields whose bytes are not valid UTF-8 (the latter is wrapped by the field's
reason, e.g. `bad colour`); `input_hex` is used for the common input field, and
hex errors in text fields use that field's reason.

## Examples

All byte strings shown as hex; spaces separate tokens.

```
qr . - - - -
=> ok 21 1 Q 0 N <matrix hex>

qr 666173745f71722062656e6368 M 3 B 0
=> ok 29 3 M 0 B <matrix hex>

qr 41 M - N -
=> err SpecifiedMode

text 666173745f71722062656e6368 M 3 B 0 ascii
=> ok <hex of ASCII terminal rendering>

svg 666173745f71722062656e6368 M 3 B 0 4 - - - - - - - - -
=> ok <hex of SVG UTF-8>

png 666173745f71722062656e6368 M 1 B - 4 - - - - - - - - - - -
=> ok 29 29 <RGBA hex>
```
