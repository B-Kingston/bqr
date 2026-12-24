use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[path = "../../src/bench_common.rs"]
mod bench_common;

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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: bench-qrgen <case> <iterations>");
        std::process::exit(2);
    }
    let case_name = args[1].as_str();
    let iterations: u64 = match args[2].parse() {
        Ok(n) if n > 0 => n,
        _ => {
            eprintln!("invalid iterations: {}", args[2]);
            std::process::exit(2);
        }
    };
    let case = match bench_common::encode_case(case_name) {
        Some(c) => c,
        None => {
            eprintln!("unsupported combination: qrcode-generator {case_name}");
            std::process::exit(2);
        }
    };

    use qrcode_generator::qr::{Encoder, ErrorCorrection, Mask, Version};
    let mut encoder = Encoder::new(ErrorCorrection::Medium).boost_error_correction(false);
    if let Some(v) = case.forced_version {
        encoder = encoder.version(Version::new(v).expect("valid QR version"));
    }
    if case.mask_zero {
        encoder = encoder.mask(Mask::new(0).expect("valid QR mask"));
    }
    let data = case.input.clone();
    let encode = || {
        let bytes = black_box(data.as_slice());
        encoder.encode_bytes(bytes)
    };
    {
        let symbol = encode().expect("qrcode-generator encode");
        let size = symbol.size();
        let modules = symbol.modules();
        bench_common::verify_qr(
            case.name,
            case.expected_version,
            case.mask_zero,
            size,
            |x, y| modules[y * size + x],
        );
    }
    run_loop("qrcode-generator", case.name, iterations, encode);
}
