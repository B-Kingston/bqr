use fast_qr::QRBuilder;
use std::hint::black_box;

fn main() {
    let qr = QRBuilder::new("fast_qr bench").build().unwrap();
    std::process::exit(if black_box(qr.size) == 29 { 0 } else { 1 });
}
