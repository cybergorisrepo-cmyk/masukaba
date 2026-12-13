//! Writes one QR code PNG: cargo run -p masukaba-core --example png -- TEXT OUT.png
use masukaba_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = Design::new(Payload::Text { text: a[1].clone() });
    let b = build(&d, 400).unwrap();
    std::fs::write(&a[2], png_bytes(&b.image)).unwrap();
}
