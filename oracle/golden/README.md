# Golden files for fast_qr 0.15.0

These files are written by the `corpus` binary in `oracle/src/bin/corpus.rs`.
They are deterministic: running `corpus` twice produces byte-identical files.

## Regenerate

Build and run in Docker from the `oracle/` directory (the optional argument is
the output directory, default `golden`):

```sh
docker run --rm --user $(id -u):$(id -g) --cpus 3 --memory 4g \
  -e CARGO_HOME=/cargo -v "$HOME/.cargo:/cargo" -v "$PWD":"$PWD" \
  -w "$PWD/oracle" rust:1.88-slim \
  sh -c 'cargo build --release --bin corpus && ./target/release/corpus golden'
```

Or, with `oracle/target/release/corpus` already built:

```sh
cd oracle
./target/release/corpus golden
```

To verify determinism, save `sha256sum golden/*.txt`, regenerate, and compare
the checksum list. The current checksums are:

```
9aa805e60d9fd1e89138251e6d5582ee6a580acd746a25e6cdd37d361fe82617  golden/full.txt
fe9660c1c405e324cf068b08a932ec3ed0fed02b6c8e7db4d6bbb66189aade3c  golden/matrix.txt
29de053acb90e1c66ab2419290e9e181015a9bf5d426ff510dc381c98286bca5  golden/payloads.txt
d456517901411407d74346fffe6b245d5defcfb780b6cd3e20b2f0db236e760f  golden/svg.txt
ea882b681a9a8f2e05773f67f4c2718101dd0f443fa49a9ff20ffc19b177dfb4  golden/text.txt
```

## Common file format

Every file consists of alternating pairs of lines:

```
REQ <request line exactly as sent to the oracle stdin protocol>
RES <response line from the oracle>
```

Comment lines start with `#` (only at the top / between sections) and should be
skipped by a reader. The request/response syntax itself is documented in
`../PROTOCOL.md`.

Byte fields in a request are lowercase hex, with `.` for empty bytes. In a
`RES` line:

- For `qr`, `text`, `svg`, and `png`, an `ok` response normally has the large
  variable field (matrix, terminal text, SVG, or PNG pixels) replaced by
  `sha256:<64 lowercase hex>`.
  - **QR matrix hash** (`qr` responses in `matrix.txt`, and hash-style cases
    elsewhere): SHA-256 of the raw `size * size` `Module.0` bytes (each byte
    from the matrix hex decoded back to bytes), *not* of the hex text.
  - **Text/SVG hash**: SHA-256 of the raw UTF-8 bytes of `to_str()`.
  - **PNG hash**: SHA-256 of the raw straight RGBA8 pixel bytes
    (`width * height * 4`, row-major, after `tiny_skia` demultiply as
    described in `../PROTOCOL.md`).
- A few selected cases in `full.txt`, `text.txt`, and `svg.txt` keep the full
  lowercase hex output instead of `sha256:...` so failures can be inspected
  directly.
- `err ...` and `bad ...` responses are never hashed. `png` error responses are
  `err <text-hex>` as specified in `../PROTOCOL.md` and appear verbatim in
  `svg.txt`.

## Files

### `matrix.txt` (under 3 MB)

Hashed-matrix cases covering:

1. **Shortest input needing each version**: for every version 1..40 × ECL
   L/M/Q/H × mode Numeric/Alphanumeric/Byte, the smallest input length whose
   automatic version is that version, requested with `version = -` and mask
   automatic (`-`). Inputs cycle fixed alphabets according to the forced mode:
   Numeric repeats `0123456789`, Alphanumeric repeats
   `ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 $%*+-./:`, and Byte repeats
   `abcdefghijklmnopqrstuvwxyz` (the mode's `mode_input(len, 0)`).
2. **Longest input fitting each version**: the same 40 × 4 × 3 grid with the
   longest input length whose automatic version is still that version.
3. **Forced masks and automatic mask**: for 15 well-spread
   (version, ECL, mode) triples spanning versions 1..40, a 6-byte input with the
   version forced, each mask `0`..`7`, and automatic mask `-`.
4. **One-too-long errors at version 40**: for each ECL × mode, the first input
   length that does not fit version 40, with version 40 forced, expecting
   `err EncodedData`.
5. Five tiny additional error cases (`SpecifiedMode`, `SpecifiedVersion`, etc.).

### `full.txt`

61 cases with full matrix bytes: one forced-version case for every version
1..40 (cycling ECL, mode, mask/auto and small inputs), 12 automatic-version
cases landing on a spread of versions, the fixed payloads, `full-v40` (2300 `a`s),
1000 digits and 1000 alphanumeric characters, some with forced mask 0.

### `payloads.txt`

196 full-matrix cases using default options (`- - - -`) for fixed payloads:

- the two fixed payloads
  `bench:1:http://192.0.2.200:30000#0042` and
  `bench:1:https://example.com#9999`;
- `bench:1:<base>#0042` for base URLs of every length 10..=200, where
  `<base>` of length `L` is `http://` (7 chars) followed by `L - 7` times `a`
  (so each base URL is exactly `L` chars);
- `token:1:<key>` for three fixed 43-character base64url characters:
  - `gXQJloeiZiH04s3XzAOz2s7bP7liJVsar9Azyr6DFTA`
  - `sQJTdkyLIz-zdULiNAHHtFDlpvl1HztaAU9vZ-i8mZ0`
  - `9XYQTuvqsJZR2DrP_HfIuMbqpLdnrqsk19qA-D9R2GU`

### `text.txt`

Terminal `text` cases with both `unicode` and `ascii` styles, spread over
versions/ECL/modes/masks, plus a couple of full outputs (V1, mask 0) and an
encoding error.

### `svg.txt`

SVG and PNG cases (hashes plus a few full outputs):

- default SVG and margins 0, 1, 4, 10;
- all six shapes individually (0..5) and all 15 two-shape combinations;
- per-shape colours (`shape_color`) and module/background colours with alpha;
- colours and image hrefs containing `& < > " '` to exercise XML escaping;
- every image option individually and combined: `image`,
  `image_background_color`, `image_background_shape` S/C/R, `image_size`,
  `image_gap`, `image_position`, plus image placement across versions
  1, 5, 10, 25, 40;
- PNG cases at V3/V10/V40: default and margin 0, `fit_width`, `fit_height`,
  both, shapes with transparency, and zero-size render errors.

## Notes

The files are generated with `fast_qr = "=0.15.0"` features `svg` and `image`
on the pinned Rust 1.88 toolchain, release profile
`opt-level=3, lto="fat", codegen-units=1, panic="abort"`, target-cpu
`x86-64-v3`. They do not depend on wall-clock time, randomness, or environment
variables; `text` cases explicitly set `FAST_QR_TERMINAL`.
