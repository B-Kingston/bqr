use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use fast_qr::convert::image::ImageBuilder;
use fast_qr::convert::svg::SvgBuilder;
use fast_qr::convert::{Builder, Shape};
use fast_qr::{Mask, QRBuilder, ECL};
use oracle::bench_common::{self, EncodeCase};

struct CountingAllocator;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static ALLOCATED_BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        ALLOCATED_BYTES.fetch_add(new_size, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn reset_counters() {
    ALLOCATIONS.store(0, Ordering::Relaxed);
    ALLOCATED_BYTES.store(0, Ordering::Relaxed);
}

/// Warm up for at least 20 iterations and at least 20 ms, then time `iterations`
/// calls and print one line: crate case iterations total-ns allocations bytes.
fn run_loop<T, F>(crate_name: &str, case: &str, iterations: u64, mut f: F)
where
    F: FnMut() -> T,
{
    let warm_start = Instant::now();
    let mut warm_iters = 0u64;
    while warm_iters < 20
        || (warm_start.elapsed() < Duration::from_millis(20) && warm_iters < 100_000_000)
    {
        black_box(f());
        warm_iters += 1;
    }
    reset_counters();
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(f());
    }
    let elapsed = start.elapsed().as_nanos() as u64;
    let allocations = ALLOCATIONS.load(Ordering::Relaxed);
    let allocated_bytes = ALLOCATED_BYTES.load(Ordering::Relaxed);
    println!("{crate_name} {case} {iterations} {elapsed} {allocations} {allocated_bytes}");
}

fn fast_qr_version(v: u8) -> fast_qr::Version {
    use fast_qr::Version::{
        V01, V02, V03, V04, V05, V06, V07, V08, V09, V10, V11, V12, V13, V14, V15, V16, V17, V18,
        V19, V20, V21, V22, V23, V24, V25, V26, V27, V28, V29, V30, V31, V32, V33, V34, V35, V36,
        V37, V38, V39, V40,
    };
    const VERSIONS: [fast_qr::Version; 40] = [
        V01, V02, V03, V04, V05, V06, V07, V08, V09, V10, V11, V12, V13, V14, V15, V16, V17, V18,
        V19, V20, V21, V22, V23, V24, V25, V26, V27, V28, V29, V30, V31, V32, V33, V34, V35, V36,
        V37, V38, V39, V40,
    ];
    VERSIONS[(v - 1) as usize]
}

fn fast_qr_mask(mask: u8) -> Mask {
    match mask {
        0 => Mask::Checkerboard,
        1 => Mask::HorizontalLines,
        2 => Mask::VerticalLines,
        3 => Mask::DiagonalLines,
        4 => Mask::LargeCheckerboard,
        5 => Mask::Fields,
        6 => Mask::Diamonds,
        7 => Mask::Meadow,
        _ => unreachable!(),
    }
}

fn bench_fast_qr_encode(case: &EncodeCase, iterations: u64) {
    let data = case.input.clone();
    let forced_version = case.forced_version;
    let mask_zero = case.mask_zero;
    let encode = || {
        let bytes = black_box(data.as_slice());
        let mut builder = QRBuilder::new(bytes.to_vec());
        builder.ecl(ECL::M);
        if let Some(v) = forced_version {
            builder.version(fast_qr_version(v));
        }
        if mask_zero {
            builder.mask(fast_qr_mask(0));
        }
        black_box(builder.build())
    };
    {
        let qr = encode().expect("fast_qr encode");
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            mask_zero,
            qr.size,
            |x, y| qr[y][x].value(),
        );
    }
    run_loop("fast_qr", case.name, iterations, encode);
}

fn bench_qrcode_encode(case: &EncodeCase, iterations: u64) {
    use qrcode::{EcLevel, QrCode, Version};
    let data = case.input.clone();
    let forced = case.forced_version;
    let encode = || {
        let slice = black_box(data.as_slice());
        match forced {
            Some(v) => QrCode::with_version(slice, Version::Normal(v as i16), EcLevel::M),
            None => QrCode::with_error_correction_level(slice, EcLevel::M),
        }
    };
    {
        let qr = encode().expect("qrcode encode");
        let size = qr.version().width() as usize;
        let colors = qr.to_colors();
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| colors[y * size + x] == qrcode::Color::Dark,
        );
    }
    run_loop("qrcode", case.name, iterations, encode);
}

fn bench_qrcode2_encode(case: &EncodeCase, iterations: u64) {
    use qrcode2::{EcLevel, QrCode, Version};
    let data = case.input.clone();
    let forced = case.forced_version;
    let encode = || {
        let slice = black_box(data.as_slice());
        match forced {
            Some(v) => QrCode::with_version(slice, Version::Normal(v as i16), EcLevel::M),
            None => QrCode::with_error_correction_level(slice, EcLevel::M),
        }
    };
    {
        let qr = encode().expect("qrcode2 encode");
        let size = qr.width();
        let colors = qr.to_colors();
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| colors[y * size + x] == qrcode2::Color::Dark,
        );
    }
    run_loop("qrcode2", case.name, iterations, encode);
}

fn bench_qr_code_encode(case: &EncodeCase, iterations: u64) {
    use qr_code::{EcLevel, QrCode, Version};
    let data = case.input.clone();
    let forced = case.forced_version;
    let encode = || {
        let slice = black_box(data.as_slice());
        match forced {
            Some(v) => QrCode::with_version(slice, Version::Normal(v as i16), EcLevel::M),
            None => QrCode::with_error_correction_level(slice, EcLevel::M),
        }
    };
    {
        let qr = encode().expect("qr_code encode");
        let size = qr.width();
        let modules = qr.to_vec();
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| modules[y * size + x],
        );
    }
    run_loop("qr_code", case.name, iterations, encode);
}

fn bench_qrcode_rs_encode(case: &EncodeCase, iterations: u64) {
    use qrcode_rs::{EcLevel, QrCode};
    let data = case.input.clone();
    let forced = case.forced_version;
    let encode = || {
        let slice = black_box(data.as_slice());
        match forced {
            Some(1) => QrCode::with_const_version::<1, _>(slice, EcLevel::M),
            Some(3) => QrCode::with_const_version::<3, _>(slice, EcLevel::M),
            Some(10) => QrCode::with_const_version::<10, _>(slice, EcLevel::M),
            Some(25) => QrCode::with_const_version::<25, _>(slice, EcLevel::M),
            Some(40) => QrCode::with_const_version::<40, _>(slice, EcLevel::M),
            Some(_) => unreachable!(),
            None => QrCode::with_error_correction_level(slice, EcLevel::M),
        }
    };
    {
        let qr = encode().expect("qrcode-rs encode");
        let size = qr.width();
        let colors = qr.colors();
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| colors[y * size + x] == qrcode_rs::Color::Dark,
        );
    }
    run_loop("qrcode-rs", case.name, iterations, encode);
}

fn bench_qrcodegen_encode(case: &EncodeCase, iterations: u64) {
    use qrcodegen::{Mask, QrCode, QrCodeEcc, QrSegment, Version};
    let data = case.input.clone();
    let forced = case.forced_version;
    let min_version = forced.map(Version::new).unwrap_or(Version::MIN);
    let max_version = forced.map(Version::new).unwrap_or(Version::MAX);
    let forced_mask = if case.mask_zero {
        Some(Mask::new(0))
    } else {
        None
    };
    // Everything, including segment construction from the raw input bytes, runs
    // inside the timed region.
    let encode = || {
        let bytes = black_box(data.as_slice());
        let text = std::str::from_utf8(bytes).expect("ASCII bench input");
        let segments = QrSegment::make_segments(text);
        QrCode::encode_segments_advanced(
            &segments,
            QrCodeEcc::Medium,
            min_version,
            max_version,
            forced_mask,
            false,
        )
    };
    {
        let qr = encode().expect("qrcodegen encode");
        let size = qr.size() as usize;
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| qr.get_module(x as i32, y as i32),
        );
    }
    run_loop("qrcodegen", case.name, iterations, encode);
}

fn noheap_encode<'a>(
    data: &[u8],
    temp: &mut [u8],
    out: &'a mut [u8],
    min: qrcodegen_no_heap::Version,
    max: qrcodegen_no_heap::Version,
    mask: Option<qrcodegen_no_heap::Mask>,
) -> qrcodegen_no_heap::QrCode<'a> {
    let text = std::str::from_utf8(data).expect("ASCII bench input");
    qrcodegen_no_heap::QrCode::encode_text(
        text,
        temp,
        out,
        qrcodegen_no_heap::QrCodeEcc::Medium,
        min,
        max,
        mask,
        false,
    )
    .expect("qrcodegen-no-heap encode")
}

fn bench_qrcodegen_no_heap_encode(case: &EncodeCase, iterations: u64) {
    use qrcodegen_no_heap::{Mask, Version};
    let data = case.input.clone();
    let forced = case.forced_version;
    let min_version = forced.map(Version::new).unwrap_or(Version::MIN);
    let max_version = forced.map(Version::new).unwrap_or(Version::MAX);
    let forced_mask = if case.mask_zero {
        Some(Mask::new(0))
    } else {
        None
    };
    // The caller-provided scratch buffers are allocated once outside the timed
    // region; encoding itself performs no heap allocation.
    let buffer_len = max_version.buffer_len();
    let mut tempbuffer = vec![0u8; buffer_len];
    let mut outbuffer = vec![0u8; buffer_len];
    {
        let bytes = black_box(data.as_slice());
        let qr = noheap_encode(
            bytes,
            &mut tempbuffer,
            &mut outbuffer,
            min_version,
            max_version,
            forced_mask,
        );
        let size = qr.size() as usize;
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| qr.get_module(x as i32, y as i32),
        );
    }
    let encode = || {
        let bytes = black_box(data.as_slice());
        let qr = noheap_encode(
            bytes,
            &mut tempbuffer,
            &mut outbuffer,
            min_version,
            max_version,
            forced_mask,
        );
        let observed = black_box((qr.version().value(), qr.mask().value(), qr.get_module(0, 0)));
        black_box(observed)
    };
    run_loop("qrcodegen-no-heap", case.name, iterations, encode);
}

fn bench_rxing_encode(case: &EncodeCase, iterations: u64) {
    use rxing::qrcode::common::ErrorCorrectionLevel;
    use rxing::qrcode::encoder::qrcode_encoder::encode_with_hints;
    use rxing::{EncodeHintValue, EncodeHints};
    let data = case.input.clone();
    let mut hints = EncodeHints::default();
    if let Some(v) = case.forced_version {
        hints = hints.with(EncodeHintValue::QrVersion(v.to_string()));
    }
    if case.mask_zero {
        hints = hints.with(EncodeHintValue::QrMaskPattern("0".to_string()));
    }
    let encode = || {
        let bytes = black_box(data.as_slice());
        let text = std::str::from_utf8(bytes).expect("ASCII bench input");
        encode_with_hints(text, ErrorCorrectionLevel::M, &hints)
    };
    {
        let qr = encode().expect("rxing encode");
        let matrix = qr.getMatrix().as_ref().expect("rxing matrix");
        let size = matrix.getWidth() as usize;
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| matrix.get(x as u32, y as u32) > 0,
        );
    }
    run_loop("rxing", case.name, iterations, encode);
}

fn bench_render(case: &str, iterations: u64) -> bool {
    let parse = |prefix: &str| -> Option<u8> {
        let rest = case.strip_prefix(prefix)?;
        let v = rest.parse::<u8>().ok()?;
        if matches!(v, 3 | 10 | 40) {
            Some(v)
        } else {
            None
        }
    };

    if let Some(v) = parse("render-svg-square-v") {
        let mut builder = QRBuilder::new(bench_common::FAST_QR_BENCH.to_vec());
        builder.ecl(ECL::M).version(fast_qr_version(v));
        let qr = builder.build().unwrap();
        bench_common::verify_qr(case, v, false, qr.size, |x, y| qr[y][x].value());
        let svg = SvgBuilder::default();
        run_loop("fast_qr", case, iterations, || {
            black_box(svg.to_str(black_box(&qr)))
        });
        return true;
    }
    if let Some(v) = parse("render-svg-rounded-v") {
        let mut builder = QRBuilder::new(bench_common::FAST_QR_BENCH.to_vec());
        builder.ecl(ECL::M).version(fast_qr_version(v));
        let qr = builder.build().unwrap();
        bench_common::verify_qr(case, v, false, qr.size, |x, y| qr[y][x].value());
        let mut svg = SvgBuilder::default();
        svg.shape(Shape::RoundedSquare);
        run_loop("fast_qr", case, iterations, || {
            black_box(svg.to_str(black_box(&qr)))
        });
        return true;
    }
    if let Some(v) = parse("render-terminal-v") {
        let mut builder = QRBuilder::new(bench_common::FAST_QR_BENCH.to_vec());
        builder.ecl(ECL::M).version(fast_qr_version(v));
        let qr = builder.build().unwrap();
        bench_common::verify_qr(case, v, false, qr.size, |x, y| qr[y][x].value());
        run_loop("fast_qr", case, iterations, || {
            black_box(black_box(&qr).to_str())
        });
        return true;
    }
    if let Some(v) = parse("render-png-v") {
        let mut builder = QRBuilder::new(bench_common::FAST_QR_BENCH.to_vec());
        builder.ecl(ECL::M).version(fast_qr_version(v));
        let qr = builder.build().unwrap();
        bench_common::verify_qr(case, v, false, qr.size, |x, y| qr[y][x].value());
        let image = ImageBuilder::default();
        run_loop("fast_qr", case, iterations, || {
            black_box(image.to_bytes(black_box(&qr)))
        });
        return true;
    }
    if let Some(v) = parse("render-pixmap-v") {
        let mut builder = QRBuilder::new(bench_common::FAST_QR_BENCH.to_vec());
        builder.ecl(ECL::M).version(fast_qr_version(v));
        let qr = builder.build().unwrap();
        bench_common::verify_qr(case, v, false, qr.size, |x, y| qr[y][x].value());
        let image = ImageBuilder::default();
        run_loop("fast_qr", case, iterations, || {
            black_box(image.to_pixmap(black_box(&qr)))
        });
        return true;
    }
    false
}

fn supports(crate_name: &str, case_name: &str) -> bool {
    if bench_common::RENDER_CASES.contains(&case_name) {
        return crate_name == "fast_qr";
    }
    if bench_common::encode_case(case_name).is_none() {
        return false;
    }
    match crate_name {
        "fast_qr" | "qrcodegen" | "qrcodegen-no-heap" | "rxing" => true,
        "qrcode" | "qrcode2" | "qr_code" | "qrcode-rs" => !case_name.ends_with("-mask0"),
        _ => false,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: bench <crate> <case> <iterations>");
        std::process::exit(2);
    }
    let crate_name = args[1].as_str();
    let case_name = args[2].as_str();
    let iterations: u64 = match args[3].parse() {
        Ok(n) if n > 0 => n,
        _ => {
            eprintln!("invalid iterations: {}", args[3]);
            std::process::exit(2);
        }
    };

    if !supports(crate_name, case_name) {
        eprintln!("unsupported combination: {crate_name} {case_name}");
        std::process::exit(2);
    }

    if crate_name == "fast_qr" && case_name.starts_with("render-") {
        assert!(bench_render(case_name, iterations));
        return;
    }

    let case = bench_common::encode_case(case_name).expect("supported encode case");
    match crate_name {
        "fast_qr" => bench_fast_qr_encode(&case, iterations),
        "qrcode" => bench_qrcode_encode(&case, iterations),
        "qrcode2" => bench_qrcode2_encode(&case, iterations),
        "qr_code" => bench_qr_code_encode(&case, iterations),
        "qrcode-rs" => bench_qrcode_rs_encode(&case, iterations),
        "qrcodegen" => bench_qrcodegen_encode(&case, iterations),
        "qrcodegen-no-heap" => bench_qrcodegen_no_heap_encode(&case, iterations),
        "rxing" => bench_rxing_encode(&case, iterations),
        _ => unreachable!(),
    }
}
