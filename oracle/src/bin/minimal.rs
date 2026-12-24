use fast_qr::QRBuilder;

fn main() {
    let qr = QRBuilder::new("fast_qr bench").build().unwrap();
    qr.print();
}
