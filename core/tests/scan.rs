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
        Kind::Event => Payload::Event {
            title: "Grand opening, free cake".into(),
            location: "1 Main St, Mobile, AL".into(),
            start_date: "2026-12-20".into(),
            start_time: "7:30 pm".into(),
            end_date: "".into(),
            end_time: "".into(),
            note: "Bring a friend 🦛".into(),
        },
        Kind::Location => Payload::Location {
            address: "1 Main St, Mobile, AL 36602".into(),
            lat: "".into(),
            lng: "".into(),
        },
        Kind::Payment => Payload::Payment {
            app: PayApp::CashApp,
            handle: "$HippoCafe".into(),
            amount: "12.50".into(),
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
    assert_eq!(n, Kind::ALL.len() * 3 * 2 * 2 * 3);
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

/// EPS is checked by rendering it with Ghostscript (skipped when gs isn't installed).
#[test]
fn eps_renders_and_scans() {
    let gs = std::process::Command::new("gs").arg("--version").output();
    if gs.is_err() {
        eprintln!("gs not installed; skipping EPS render check");
        return;
    }
    let dir = std::env::temp_dir().join(format!("masukaba-eps-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut n = 0;
    for dots in [Dots::Square, Dots::Rounded, Dots::Circle] {
        for round in [false, true] {
            for with_logo in [false, true] {
                let mut d = Design::new(filled(Kind::Link));
                d.style.dots = dots;
                d.style.round_corners = round;
                d.style.fg = [0x8a, 0x3c, 0x00];
                if with_logo {
                    d.logo_png = Some(logo());
                }
                let b = build(&d, 600).unwrap();
                let lg = d.logo_png.as_deref().map(|p| load_logo(p).unwrap());
                let e = render::eps(&b.matrix, &d.style, lg.as_ref());
                assert!(e.starts_with("%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 216 216"));
                let src = dir.join(format!("c{n}.eps"));
                let out = dir.join(format!("c{n}.png"));
                std::fs::write(&src, e).unwrap();
                let st = std::process::Command::new("gs")
                    .args([
                        "-q",
                        "-dSAFER",
                        "-dBATCH",
                        "-dNOPAUSE",
                        "-sDEVICE=png16m",
                        "-r150",
                        "-dEPSCrop",
                    ])
                    .arg(format!("-sOutputFile={}", out.display()))
                    .arg(&src)
                    .status()
                    .unwrap();
                assert!(st.success());
                let img = image::open(&out).unwrap().to_rgba8();
                assert_eq!(img.width(), 450);
                let found = verify::decode(&img);
                assert!(
                    found.iter().any(|t| t == &b.text),
                    "{dots:?} round={round} logo={with_logo}: {found:?}"
                );
                n += 1;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
