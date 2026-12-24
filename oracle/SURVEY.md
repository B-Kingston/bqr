# Survey: maintained Rust QR encoders (crates.io, 2026-12-24)

## Method

On 2026-12-24 I queried the crates.io API (`/api/v1/crates?q=...`) for
`qr code generator`, `qr encode`, `qrcode`, `qr`, `micro qr`, and
`barcode qr`, each sorted by downloads, recent updates, and newest, and
inspected the top results plus the crate metadata endpoints. I then filtered
to libraries whose primary job is **encoding QR symbols** (not rendering
wrappers, decoders, CLIs, or unrelated crates that merely mention QR), and
fetched their current sources to inspect the encoder API. Counts of downloads
and dates below are from that query; feature lists are the latest non-yanked
version's `features` keys from crates.io.

Every candidate we benchmark was built in the release profile on the pinned
Rust 1.88 / `x86-64-v3` toolchain, except `qrcode-generator` 6.1.2, which
requires Rust 1.89 and was built in a separate binary with `rust:1.89-slim`
(with `qrcode-rs` also built a second time without its `std` feature in a
separate binary). Measurements used `oracle/bench.sh`; results are in
`BASELINE.md` and are provisional because the shared machine was not idle.

## Serious candidates

| crate | latest (date) | MSRV | licence | features (latest release) | notes |
|---|---|---|---|---|---|
| **fast_qr** | 0.15.0 (2026-12-15) | 1.60 | MIT | `image`, `svg`, `wasm-bindgen` | target of this project; fixed `[Module; 31329]` matrix; `QRBuilder` owns input `Vec` |
| **qrcode** | 0.15.0 (2026-11-19) | 1.85.0 | MIT OR Apache-2.0 | `bench`, `default`, `eps`, `image`, `pic`, `std`, `svg` | classic kennytm encoder; optimal segment optimizer; no forced mask in high-level API |
| **qrcode2** | 0.18.0 (2026-04-16) | 1.88.0 | Apache-2.0 OR MIT | `default`, `eps`, `image`, `pic`, `std`, `svg` | maintained fork of qrcode (Micro/rMQR, CSS colour parsing); same encoder behavior |
| **qr_code** | 2.0.0 (2023-05-30) | none stated | MIT OR Apache-2.0 | `bmp`, `decode`, `fuzz` | older qrcode fork, structured append; no forced mask |
| **qrcodegen** | 1.8.0 (2022-04-17) | none stated | MIT | none | Nayuki reference library port; `encode_segments_advanced` allows version range, mask, and `boostecl=false` |
| **qrcodegen-no-heap** | 1.8.1 (2023-08-20) | none stated | MIT | none | no-heap variant of qrcodegen; caller supplies scratch buffers; zero heap allocations while encoding; measured separately |
| **qrcode-generator** | 6.1.2 (2026-10-02) | 1.89 | MIT | `default`, `image`, `kanji`, `micro-qr`, `qr`, `rmqr`, `std`, `tokio`, `url` | pure-Rust Model 2/Micro/rMQR with its own optimizer and renderer; benchmarked with `default-features=false, features=["qr"]`, `boost_error_correction(false)`, built in Docker with `rust:1.89-slim`; **fastest forced-mask encoder on the V3–V40 forced-version cases** |
| **qrcode-rs** | 2.3.0 (2026-12-20) | none stated | MIT OR Apache-2.0 | `async`, `batch-zip-deflate`, `bench-internals`, `cli`, `compat-1x`, `decode-rqrr`, `decode-rxing`, `default`, `deterministic`, `eps`, `html`, `image`, `log`, `minimal`, `parallel`, `pdf`, `pic`, `serde`, `std`, `svg`, `template-json` | active fork of qrcode with a split `qrcode-core` 2.3.0 (2026-12-20, MIT OR Apache-2.0, no_std+alloc) encoder layer; const-version entry point; benchmarked both with `std` and without (`qrcode-rs-nostd`, default-features=false); **fastest automatic-mask encoder** |
| **rxing** | 0.9.4 (2026-11-08) | 1.85 | Apache-2.0 | `allow_forced_iso_ied_18004_compliance`, `aztec`, `client_support`, `datamatrix`, `decoders`, `default`, `encoders`, `encoding_rs`, `experimental_features`, `full_barcode_format_support`, `image`, `image_formats`, `legacy_encoding`, `maxicode`, `multi_barcode_readers`, `no_character_set_support`, `oned`, `otsu_level`, `pdf417`, `qrcode`, `rayon`, `reverse_pyramid_layers`, `serde`, `svg_read`, `svg_write`, `wasm_support` | Rust port of ZXing, general 1D/2D barcode library; QR encoder supports version and mask hints; not primarily a QR library and measured much slower |

### Other QR-named crates checked and excluded from the encoder comparison

| crate | latest (date) | licence | why not a serious encoder contender |
|---|---|---|---|
| `qrcode-svg` | 2.3.0 (2026-12-20) | MIT OR Apache-2.0 | SVG rendering backend for qrcode-rs, not an encoder |
| `qrcode-core` | 2.3.0 (2026-12-20) | MIT OR Apache-2.0 | primitive bitstream/canvas layer under qrcode-rs; its speed is represented by the qrcode-rs benchmark |
| `qrcodegen-image` | 1.5.2 (2026-07-06) | MIT | drawing wrapper around qrcodegen + image |
| `qrencode` | 0.14.0 (2023-03-03) | MIT OR Apache-2.0 | old qrcode fork with CLI focus, same lineage as qrcode |
| `qirust` | 0.1.31 (2026-01-01) | MIT | small simple std-library QR generator (21k downloads); not a performance-oriented competition candidate and not independently benchmarked |
| `eqr` | 1.9.101 (2026-12-18) | GPL-3.0-only | CLI encoder (uses an external QR backend); GPL and not a library encoder |
| `dqr` | 0.15.12 (2026-12-18) | MIT | CLI decoder (quircs) |
| `qrrs` | 0.1.11 (2026-01-28) | MIT | CLI QR generator/reader |
| `faer-qr` | 0.17.1 (2024-02-18) | MIT | actually the `faer` linear algebra crate (name match only) |
| `quircs`, `rqrr`, `bardecoder` | — | — | decoders, not encoders |

## Benchmark result (provisional)

Full per-case tables, min/max/spread and allocation counts are in
`BASELINE.md`. All timings are medians of 15 interleaved rounds, pinned to one
core, with per-sample warmup (>=20 iterations and >=20 ms) and per-sample timed
work >=20 iterations and >=20 ms (1.25x margin), ECL M. Every Rust bench
result was decoded once by `rqrr` before timing to check version, ECL M and
mask; the new alphanumeric input (1000 characters of `ALPHANUMERIC` repeated)
gives version 21, ECL M and mask 1 in all measured crates. Automatic masks on
some other cases legitimately differ between implementations (for example the
13-byte v1 code decodes to mask 0 from fast_qr, mask 4 from qrcode/qrcode2/
qr_code/qrcode-rs and mask 3 from qrcodegen/qrcodegen-no-heap/rxing), so the
preflight requires the expected version, ECL M, forced mask 0 on `-mask0`
cases, and a valid 0..7 mask otherwise.

**Automatic-mask encoding: `qrcode-rs` 2.3.0 built without `std`
(`qrcode-rs-nostd`) is the fastest Rust crate measured on eight of nine encode
cases, and fast_qr does not win.** The `std` build is slightly faster only on
alphanumeric (220.0 vs 227.9 µs). Both beat fast_qr by a wide margin:

| case | fast_qr ns/op | qrcode-rs ns/op (std) | qrcode-rs-nostd ns/op | fastest / fast_qr |
|---|---:|---:|---:|---:|
| v1 (13 B) | 31,100 | 11,922 | 10,715 | 2.90x faster |
| v3 (13 B) | 50,866 | 33,231 | 28,352 | 1.79x faster |
| v10 (13 B) | 194,098 | 120,939 | 84,882 | 2.29x faster |
| v25 (13 B) | 778,875 | 368,871 | 291,081 | 2.68x faster |
| v40 (13 B) | 1,737,470 | 726,162 | 613,672 | 2.83x faster |
| full-v40 (2300 B) | 1,725,339 | 694,492 | 612,950 | 2.81x faster |
| payload (V3 at ECL M) | 50,750 | 35,090 | 29,717 | 1.71x faster |
| numeric 1000 | 374,429 | 199,812 | 138,286 | 2.71x faster |
| alphanumeric 1000 | 588,354 | 220,008 | 227,922 | 2.67x faster |

So the fastest Rust implementation is **1.71x–2.90x faster than fast_qr** on
this automatic-mask suite. Dropping the `std` feature alone makes qrcode-rs
1.17x faster at v3 and 1.18x at payload under this harness (28.4 vs 33.2 µs
at v3; 29.7 vs 35.1 µs at payload). On memory, fast_qr has 3 allocation
calls/op (including the owned `QRBuilder` input Vec, now inside the timed
region) versus 12 for qrcode-rs; allocated bytes are lower for fast_qr at
v10/v25/v40 (8.2/18.1/35.1 KB vs 17.0/71.3/162.9 KB) and higher at v1/v3
(5.7/6.0 KB vs 2.5/4.5 KB).

**Forced mask 0: `qrcode-generator` 6.1.2 is fastest on the forced-version
V3–V40 cases, beating qrcodegen 1.8.0 by 1.58x–1.73x and fast_qr by
9.9x–12.5x.** qrcodegen 1.8.0 remains faster on numeric-mask0 (52.9 vs
125.4 µs), alphanumeric-mask0 (101.4 vs 111.7 µs) and full-v40-mask0 (229.8
vs 262.1 µs); qrcode-generator is faster on v3-mask0 (5.16 vs 8.92 µs),
v10-mask0 (15.7 vs 24.9 µs), v25-mask0 (63.7 vs 100.5 µs), v40-mask0 (143.5
vs 231.9 µs), payload-mask0 (7.07 vs 8.83 µs) and v1-mask0 (2.68 vs 3.37 µs).
fast_qr still evaluates all eight masks even when one is forced, so its
mask0 times are essentially identical to automatic-mask times (50.9 vs 50.9
µs at v3, 1.757 vs 1.737 ms at v40).

**qrcodegen-no-heap 1.8.1** has 0 allocations/op and 0 allocated bytes/op, but
is consistently slower in wall time than qrcodegen 1.8.0 (for example 213 vs
139 µs at v3 auto, 4.21 vs 2.32 ms at v40-mask0) because it performs the same
encoding work without the heap-backed convenience paths.

**Memory summary:** fast_qr remains the lowest-allocation heap-using encoder
(3 calls/op); qrcodegen-no-heap is 0 calls/op; qrcode-rs is 7–15 calls/op;
qrcodegen/qrcode-generator 16–214 calls/op; qrcode 0.15.0 and qrcode2 0.18.0
are dramatically slower (187–15,390 µs across the suite, 5,058–484,438
allocation calls/op) due to their canvas penalty scoring boxing a closure per
inner-loop iteration. qr_code 2.0.0 is also much slower than fast_qr/qrcode-rs.

**Blood extra:** `BASELINE.md` also includes the merged Blood `conform.bin`
via `BENCH_EXTRA=blood=...` in the same rotation. It is the fastest measured
implementation overall (for example 1.23 µs at v1, 36.3 µs at v40, 16.8 µs
alphanumeric), 25x–48x faster than fast_qr; its extra-command interface reports
only timing and checksum, so allocs/bytes are `-`.

Caveats:

- The machine was shared and busy; numbers are provisional and were not
  taken on an idle machine.
- qrcode-generator 6.1.2 was built with `rust:1.89-slim` in `oracle/bench-qrgen`
  because its MSRV is 1.89 while the main oracle remains on Rust 1.88.
- qrcode-rs's `std` and no-`std` builds cannot share one binary; they are
  measured by separate binaries built from the same lock (`oracle` vs
  `oracle/bench-nostd`).
- qrcode/qrcode2/qr_code/qrcode-rs have no high-level forced-mask option, so
  their `-mask0` rows are absent by API limitation; the bench binaries exit 2
  if asked for an unsupported combination.
- The timed region starts from the raw input bytes for every crate: fast_qr's
  owned `QRBuilder` is constructed inside the loop, qrcodegen calls
  `make_segments` inside, and text-taking crates convert the raw bytes inside.
  Render cases build the QRCode before timing because they measure rendering
  only.
- Automatic masks can differ between crates (verified by `rqrr`), so the
  preflight checks validate version, ECL and forced mask, and only require an
  automatic mask to be in 0..7.
