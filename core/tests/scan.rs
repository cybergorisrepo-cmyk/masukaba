//! Every kind of code, in every style, with and without a logo, must scan back exactly.
use image::{Rgba, RgbaImage};
use masukaba_core::*;

fn filled(k: Kind) -> Payload {
    match k {
        Kind::Link => Payload::Link {
            url: "koolhippo.com/menu?table=4".into(),
        },
        Kind::Review => Payload::Review {
            url: "https://g.page/r/ExampleReviewLink/review".into(),
        },
        Kind::Wifi => Payload::Wifi {
            ssid: "Hippo Café; Guest".into(),
            password: "watermelon:42".into(),
            security: WifiSecurity::Wpa,
            hidden: false,
        },
        Kind::Contact => Payload::Contact {
            name: "Ana Pérez".into(),
            org: "Ana's Bakery, LLC".into(),
            title: "Owner".into(),
            phone: "+1 205 555 0100".into(),
            email: "ana@example.com".into(),
            website: "example.com".into(),
            address: "1 Main St, Birmingham, AL".into(),
            note: "Open 7-3".into(),
        },
        Kind::Email => Payload::Email {
            to: "orders@example.com".into(),
            subject: "Order".into(),
            body: "Hi! I'd like…".into(),
        },
        Kind::Phone => Payload::Phone {
            number: "(205) 555-0100".into(),
        },
        Kind::Sms => Payload::Sms {
            number: "205-555-0100".into(),
            message: "JOIN".into(),
        },
        Kind::Text => Payload::Text {
            text: "Thank you for visiting! ありがとう 🦛".into(),
        },
    }
}

fn logo() -> Vec<u8> {
    let mut img = RgbaImage::new(200, 120);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let d = ((x as f32 - 100.0).powi(2) + (y as f32 - 60.0).powi(2)).sqrt();
        *p = if d < 55.0 {
            Rgba([168, 150, 255, 255])
        } else {
            Rgba([0, 0, 0, 0])
        };
    }
    normalize_logo(&png_bytes(&img)).unwrap()
}

#[test]
fn all_kinds_all_styles_scan() {
    let lg = logo();
    let mut n = 0;
    let mut bad = Vec::new();
    for k in Kind::ALL {
        for dots in [Dots::Square, Dots::Rounded, Dots::Circle] {
            for round in [false, true] {
                for with_logo in [false, true] {
                    for (fg, bg) in [
                        ([0x1b, 0x16, 0x3a], Some([255, 255, 255])),
                        ([0x8a, 0x3c, 0x00], Some([0xff, 0xf6, 0xe3])),
                        ([0, 0, 0], None),
                    ] {
                        let mut d = Design::new(filled(k));
                        d.style = Style {
                            fg,
                            bg,
                            dots,
                            round_corners: round,
                            quiet_zone: 4,
                        };
                        if with_logo {
                            d.logo_png = Some(lg.clone());
                        }
                        let b = build(&d, 600).unwrap();
                        if b.scan != Scan::Ok {
                            bad.push(format!(
                                "{k:?} {dots:?} round={round} logo={with_logo} fg={fg:?} w={} {:?}",
                                b.matrix.width, b.scan
                            ));
                        }
                        n += 1;
                    }
                }
            }
        }
    }
    assert_eq!(n, 8 * 3 * 2 * 2 * 3);
    assert!(bad.is_empty(), "{} failed:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn svg_is_well_formed_and_has_finders() {
    let mut d = Design::new(filled(Kind::Wifi));
    d.logo_png = Some(logo());
    d.style.dots = Dots::Circle;
    let b = build(&d, 300).unwrap();
    let s = render::svg(&b.matrix, &d.style, d.logo_png.as_deref());
    assert!(s.starts_with("<svg") && s.trim_end().ends_with("</svg>"));
    assert_eq!(s.matches("stroke-width=\"1\"").count(), 3);
    assert!(s.contains("data:image/png;base64,"));
}

#[test]
fn inverted_colors_warn() {
    let mut d = Design::new(filled(Kind::Link));
    d.style.fg = [255, 255, 255];
    d.style.bg = Some([20, 20, 20]);
    let b = build(&d, 400).unwrap();
    assert!(b.warnings.contains(&StyleWarning::Inverted));
}

#[test]
fn bad_logo_is_friendly_error() {
    let mut d = Design::new(filled(Kind::Link));
    d.logo_png = Some(b"not an image".to_vec());
    assert!(matches!(build(&d, 300), Err(BuildError::BadLogo)));
}

#[test]
fn design_json_roundtrip_with_logo() {
    let mut d = Design::new(filled(Kind::Contact));
    d.name = "Front door".into();
    d.logo_png = Some(logo());
    let j = serde_json::to_string(&d).unwrap();
    let back: Design = serde_json::from_str(&j).unwrap();
    assert_eq!(back, d);
}
