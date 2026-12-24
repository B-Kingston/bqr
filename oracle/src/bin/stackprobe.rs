use std::hint::black_box;

use fast_qr::{QRBuilder, Version, ECL};

fn main() {
    let mut args = std::env::args().skip(1);
    let stack: usize = args
        .next()
        .and_then(|s| s.parse().ok())
        .expect("usage: stackprobe <stack-bytes> [empty]");
    let empty = args.next().as_deref() == Some("empty");
    let handle = std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            if empty {
                black_box(0u8);
            } else {
                let mut builder = QRBuilder::new(b"fast_qr bench".to_vec());
                builder.ecl(ECL::M).version(Version::V40);
                let qr = builder.build().unwrap();
                black_box(qr.size);
                black_box(qr.mask);
            }
        })
        .expect("spawn");
    handle.join().expect("encode thread");
    println!("ok");
}
