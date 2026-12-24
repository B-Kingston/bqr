use fast_qr::{Module, QRCode};

fn main() {
    println!("size_of::<QRCode>() = {}", std::mem::size_of::<QRCode>());
    println!("align_of::<QRCode>() = {}", std::mem::align_of::<QRCode>());
    println!("size_of::<Module>() = {}", std::mem::size_of::<Module>());
    println!("177*177 = {}", 177 * 177);
    println!(
        "size_of::<QRCode>() - 177*177 = {}",
        std::mem::size_of::<QRCode>() - 177 * 177
    );
}
