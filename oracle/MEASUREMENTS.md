# fast_qr 0.15.0 measurements

All builds were done in Docker with `rust:1.88-slim` and the release profile
from `oracle/Cargo.toml` (`opt-level=3`, `lto="fat"`, `codegen-units=1`,
`panic="abort"`) and `.cargo/config.toml` (`target-cpu=x86-64-v3`).

## Size of `QRCode`

Built and run (`oracle/src/bin/measure.rs`):

```sh
docker run --rm --user $(id -u):$(id -g) --cpus 3 --memory 4g \
  -e CARGO_HOME=/cargo -v "$HOME/.cargo:/cargo" -v "$PWD":"$PWD" \
  -w "$PWD/oracle" rust:1.88-slim ./target/release/measure
```

Actual output:

```
size_of::<QRCode>() = 31344
align_of::<QRCode>() = 8
size_of::<Module>() = 1
177*177 = 31329
size_of::<QRCode>() - 177*177 = 15
```

`QRCode` is fixed-size: 31,329 module bytes (`177 x 177`, one `Module(u8)`
each) plus 15 bytes for `size: usize` and the four `Option` metadata fields
and alignment padding. Every `build()` returns/copies a 31,344-byte value.

## Peak stack while encoding V40

Peak stack while encoding version 40 (`fast_qr bench`, ECL M, forced V40,
automatic mask) is **105,024 bytes** (~102.6 KiB).

Method: a spawned thread with a shrinking stack (`oracle/src/bin/stackprobe.rs`)
encodes the code and exits 0; too small a stack aborts the process. Binary
searching the requested `stack_size` at byte precision gave:

```
min successful spawned stack: 105152 bytes (105,151 fails)
empty-closure minimum spawned stack: 36160 bytes
```

The 105,152-byte minimum includes 128 bytes of thread/closure wrapper above the
encoder's own high-water mark, leaving **105,024 bytes** for encoding. The
`QRCode` value itself is 31,344 bytes, and `place_on_matrix` clones the matrix
for mask scoring, accounting for the large stack footprint.

## Stripped sizes of minimal programs

Two minimal programs were built with `cargo build --release` and stripped with
`strip`:

- **Print program** (`oracle/src/bin/minimal.rs`): builds one code and calls
  `qr.print()` (terminal text rendering and print).
- **Encode-only program** (`oracle/src/bin/minimal-encode.rs`): builds one code,
  reads `qr.size` through `black_box`, and exits with status 0 or 1; it does not
  render SVG, PNG, or terminal text.

```
target/release/minimal                           422752 bytes
minimal-stripped (print)                         369312 bytes
target/release/minimal-encode                    412520 bytes
minimal-encode-stripped (encode-only)            361120 bytes
```

The print program is **369,312 bytes** stripped and the encode-only program is
**361,120 bytes** stripped. Both contain the Rust standard library runtime, the
fast_qr encoder (including mask scoring), and the buffer/error paths it uses;
feature-gated image and SVG conversion paths are not called.
