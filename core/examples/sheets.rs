//! Writes sample sheets: cargo run -p masukaba-core --example sheets -- OUTDIR
use masukaba_core::{print::*, *};
fn main() {
    let out = std::env::args().nth(1).unwrap_or("/tmp/sheets".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut d = Design::new(Payload::Wifi {
        ssid: "Hippo Café".into(),
        password: "watermelon42".into(),
        security: WifiSecurity::Wpa,
        hidden: false,
    });
    d.style.dots = Dots::Rounded;
    d.style.round_corners = true;
    d.style.fg = [0x2b, 0x21, 0x60];
    for t in Template::ALL {
        let s = Sheet {
            template: t,
            paper: Paper::Letter,
            headline: "Free Wi-Fi! Scan to join".into(),
            details: vec![
                "Network: Hippo Café".into(),
                "Password: watermelon42".into(),
            ],
            footer: "Ana's Bakery · Open 7–3".into(),
            accent: [0xd9, 0x82, 0x1a],
            guides: true,
        };
        let b = build(&d, code_px(t, Paper::Letter)).unwrap();
        let pg = pages(&s, &b.image);
        let name = format!("{out}/{t:?}");
        image::imageops::resize(&pg[0], 850, 1100, image::imageops::FilterType::Triangle)
            .save(format!("{name}.png"))
            .unwrap();
        std::fs::write(format!("{name}.pdf"), pdf(&pg, Paper::Letter, "Masukaba")).unwrap();
    }
}
