# Changelog

## [0.2.1] - 2026-12-26

- Small pixmaps draw as fast as before under Blood 0.0.23, which copied the whole `QrCode` for each row (up to 1.6x slower).
- Requires Blood 0.0.23. CI now uses the v0.0.23 setup action, and the CI bandage build upgrades the bandage manifest pin.
- Test-only cleanup: the scanner helper drops its unused `std.test.Asserts` need, and `bqr.TestRng` is listed as affine in `blood-lint.json` so the test RNG stays move-only.

## [0.2.0] - 2026-12-25

- **Breaking:** `bqr.image.Options.default()` leaves out the picture decoders. `with_svg`, `with_image_bytes`, `with_image_file` and an `Options { .. }` literal still include them. If you set `o.svg` or `o.svg.image` on `Options.default()` directly, a logo now fails with `Error.NoPainter`: use `with_svg`, or set `o.painter = bqr.image.all_pictures()`.
- **Breaking:** `bqr.image.Error` has a new case, `NoPainter`. Add it wherever you list them all.
- A program that calls `to_png` with `Options.default()` is about 0.6 MB, down from 1.8 MB; with `to_pixmap`, 0.3 MB, down from 1.6 MB. Both use less memory.
- `Options { svg, painter: .None }` draws shapes and colours without the decoders.

## [0.1.3] - 2026-12-25

- An embedded SVG length that ends in a bare `e`, such as `2e`, is refused as in fast_qr; it was read as `2`.
- Colours and links written with numeric character references in an embedded SVG, such as `&#35;00ff00`, are read; the shape was drawn black.
- Drawing uses less memory: a large PNG or pixmap takes 0.1 to 0.3 MiB less.
- A program that only writes plain PNGs is about 0.2 MB, down from 0.4 MB.
- Most two-colour PNGs are written faster; the smallest take about 7% longer. No file is larger, and pixels are the same.
- More tests, against fast_qr, tiny-skia, random input and a real QR code scanner.

## [0.1.2] - 2026-12-25

- `bqr.image.plain_png` and `plain_pixmap` draw square modules in two colours without bringing the picture decoders into the program.
- Drawing square modules to a pixmap or PNG is faster, most of all at several pixels a module.
- Two-colour PNG files have new bytes and are usually smaller; pixels are the same.
- The encoder adds about 26 KB less to a program. Encoding a version 1 code takes about 3% longer; large codes take the same time.

## [0.1.1] - 2026-12-25

- Removed the comparison and benchmark tools; the repository holds only Blood code. The library is unchanged.

## [0.1.0] - 2026-12-24

- First public release: `bqr` QR encoder, terminal and SVG output, `bqr.io` file and terminal helpers, and `bqr.image` PNG and pixmap renderer with embedded logos.
- Compatible with fast_qr 0.15.0; differences and third-party notices are listed in AGENTS.md and THIRD_PARTY_NOTICES.
