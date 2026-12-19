//! Reading what is inside a QR code, and spotting links that deserve a second look.
//!
//! Everything here is offline: we never visit a link to check it. The checks are simple,
//! well-known warning signs (look-alike names, raw IP addresses, short links that hide
//! where they go, "dynamic" QR services that can switch a code off). They can't prove a
//! link is safe, so the app words them as "take a second look", never "safe".

use crate::payload::{Kind, PayApp, Payload, WifiSecurity};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Risk {
    /// http:// instead of https://
    NotHttps,
    /// The address is a raw number like 203.0.113.9 instead of a name.
    IpAddress,
    /// The name uses look-alike letters (punycode / non-Latin characters).
    LookAlikeLetters,
    /// A short link (bit.ly etc.) hides the real destination.
    ShortLink,
    /// A "dynamic" QR service that can stop working when a plan ends.
    DynamicQrService,
    /// user@host trick: the real site is the part after the @.
    HiddenUser,
    /// Mentions a well-known brand but is not that brand's site. Holds the brand name.
    BrandLookAlike(String),
    /// Downloads a program or archive instead of opening a page.
    FileDownload,
    /// Not a web link at all (javascript:, data:, file: ...).
    OddScheme,
}

impl Risk {
    /// Signs of a trick (as opposed to "can expire" or "not https"). The app never
    /// offers to copy a code that shows one.
    pub fn tricky(&self) -> bool {
        !matches!(
            self,
            Risk::ShortLink | Risk::DynamicQrService | Risk::NotHttps
        )
    }
}

/// What a scanned code contains, ready to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Inspected {
    /// The raw text inside the code.
    pub text: String,
    /// Our best reading of it (None when we only know it is text).
    pub payload: Option<Payload>,
    pub risks: Vec<Risk>,
}

impl Inspected {
    pub fn kind(&self) -> Kind {
        self.payload
            .as_ref()
            .map(|p| p.kind())
            .unwrap_or(Kind::Text)
    }
}

const SHORTENERS: &[&str] = &[
    "bit.ly",
    "tinyurl.com",
    "t.co",
    "goo.gl",
    "is.gd",
    "v.gd",
    "ow.ly",
    "buff.ly",
    "rebrand.ly",
    "cutt.ly",
    "shorturl.at",
    "tiny.cc",
    "rb.gy",
    "s.id",
    "t.ly",
    "bl.ink",
    "shorte.st",
    "adf.ly",
    "tr.im",
    "lnkd.in",
];

/// Domains of QR services whose codes point at *their* server first.
const DYNAMIC_QR: &[&str] = &[
    "qrco.de",
    "qr-code-generator.com",
    "l.ead.me",
    "qr1.be",
    "me-qr.com",
    "qr.page",
    "qrfy.io",
    "qrfy.com",
    "scnv.io",
    "flow.page",
    "flowcode.com",
    "uqr.me",
    "qrs.ly",
    "q-r.to",
    "qrcodechimp.com",
    "qrcg.link",
];

/// Brand -> its real domains.
const BRANDS: &[(&str, &[&str])] = &[
    ("paypal", &["paypal.com", "paypal.me"]),
    ("apple", &["apple.com", "icloud.com"]),
    ("google", &["google.com", "goo.gl", "g.page", "youtube.com"]),
    ("microsoft", &["microsoft.com", "live.com", "office.com"]),
    (
        "amazon",
        &["amazon.com", "amazon.co.uk", "amazon.ca", "amzn.to"],
    ),
    ("facebook", &["facebook.com", "fb.com", "fb.me"]),
    ("instagram", &["instagram.com"]),
    ("netflix", &["netflix.com"]),
    ("venmo", &["venmo.com"]),
    ("cashapp", &["cash.app", "cashapp.com"]),
    ("wellsfargo", &["wellsfargo.com"]),
    ("chase", &["chase.com"]),
    ("bankofamerica", &["bankofamerica.com"]),
    ("usps", &["usps.com"]),
    ("fedex", &["fedex.com"]),
    ("irs", &["irs.gov"]),
    ("coinbase", &["coinbase.com"]),
];

const RISKY_FILES: &[&str] = &[
    ".exe", ".msi", ".apk", ".bat", ".cmd", ".scr", ".ps1", ".vbs", ".js", ".jar", ".dmg", ".pkg",
    ".zip", ".rar", ".7z", ".iso",
];

/// Second-level suffixes where the registrable name is three labels (example.co.uk).
const TWO_PART_SUFFIXES: &[&str] = &[
    "co.uk", "org.uk", "ac.uk", "com.au", "net.au", "co.nz", "com.br", "com.mx", "co.jp", "co.in",
    "co.za", "com.ar",
];

/// The parts of a URL we care about.
struct Url<'a> {
    scheme: String,
    userinfo: bool,
    host: String,
    path: &'a str,
}

fn split_url(url: &str) -> Option<Url<'_>> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(end);
    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((_, h)) => (true, h),
        None => (false, authority),
    };
    let host = if let Some(stripped) = hostport.strip_prefix('[') {
        stripped.split(']').next().unwrap_or("").to_string()
    } else {
        hostport.split(':').next().unwrap_or("").to_string()
    };
    Some(Url {
        scheme: scheme.to_ascii_lowercase(),
        userinfo,
        host: host.trim_end_matches('.').to_lowercase(),
        path,
    })
}

/// The "registrable" part of a host name: shop.example.co.uk -> example.co.uk.
pub fn registrable(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() <= 2 {
        return host.to_string();
    }
    let last2 = labels[labels.len() - 2..].join(".");
    let n = if TWO_PART_SUFFIXES.contains(&last2.as_str()) {
        3
    } else {
        2
    };
    labels[labels.len().saturating_sub(n)..].join(".")
}

fn on_domain(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

/// Warning signs for a web link. An empty list means nothing obvious, not "safe".
pub fn link_risks(url: &str) -> Vec<Risk> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    let mut out = Vec::new();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        if lower.contains(':') && !lower.contains("://") || lower.starts_with("file://") {
            out.push(Risk::OddScheme);
        }
        return out;
    }
    let Some(u) = split_url(url) else {
        return out;
    };
    if u.scheme == "http" {
        out.push(Risk::NotHttps);
    }
    if u.userinfo {
        out.push(Risk::HiddenUser);
    }
    let host = u.host.as_str();
    let is_ip = host.parse::<std::net::IpAddr>().is_ok()
        || (host.split('.').count() == 4 && host.split('.').all(|p| p.parse::<u8>().is_ok()));
    if is_ip {
        out.push(Risk::IpAddress);
    }
    if host.split('.').any(|l| l.starts_with("xn--")) || !host.is_ascii() {
        out.push(Risk::LookAlikeLetters);
    }
    if SHORTENERS.iter().any(|d| on_domain(host, d)) {
        out.push(Risk::ShortLink);
    }
    if DYNAMIC_QR.iter().any(|d| on_domain(host, d)) {
        out.push(Risk::DynamicQrService);
    }
    if !is_ip {
        let squashed: String = host
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
            .collect();
        // Scam links often swap letters for digits that look alike ("paypa1", "g00gle").
        let unswap = |s: &str| -> String {
            s.chars()
                .map(|c| match c {
                    '0' => 'o',
                    '1' => 'l',
                    _ => c,
                })
                .collect()
        };
        let swapped = unswap(&squashed);
        for (brand, domains) in BRANDS {
            let official = domains.iter().any(|d| on_domain(host, d));
            let mentions = |s: &str| s.split('.').any(|label| label.contains(brand));
            if !official && (mentions(&squashed) || mentions(&swapped)) {
                // "irs" and "chase" are short; only flag them as a whole label or
                // label prefix/suffix with a separator, to avoid "first", "purchase"...
                let whole = host
                    .split(['.', '-'])
                    .any(|part| part == *brand || unswap(part) == *brand);
                if brand.len() >= 6 || whole {
                    out.push(Risk::BrandLookAlike(brand.to_string()));
                    break;
                }
            }
        }
    }
    let path = u
        .path
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if RISKY_FILES.iter().any(|ext| path.ends_with(ext)) {
        out.push(Risk::FileDownload);
    }
    out
}

/// Reads the text of a scanned code into something we can show and re-make.
pub fn inspect(text: &str) -> Inspected {
    let payload = parse(text);
    let risks = match &payload {
        Some(Payload::Link { url }) | Some(Payload::Review { url }) => link_risks(url),
        Some(Payload::Contact { website, .. }) if !website.is_empty() => link_risks(website),
        None => {
            let t = text.trim();
            if t.contains("://") || t.to_ascii_lowercase().starts_with("javascript:") {
                link_risks(t)
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    };
    Inspected {
        text: text.to_string(),
        payload,
        risks,
    }
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Splits WIFI:/MECARD-style "K:value;" fields, honoring backslash escapes.
fn fields(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut esc = false;
    for c in body.chars() {
        if esc {
            cur.push(c);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == ';' {
            if let Some((k, v)) = cur.split_once(':') {
                out.push((k.to_ascii_uppercase(), v.to_string()));
            }
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if let Some((k, v)) = cur.split_once(':') {
        out.push((k.to_ascii_uppercase(), v.to_string()));
    }
    out
}

fn unfold_lines(text: &str) -> Vec<(String, String)> {
    // vCard / iCalendar: "KEY;PARAMS:value", continuation lines start with a space.
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let l = raw.trim_end_matches('\r');
        if (l.starts_with(' ') || l.starts_with('\t')) && !lines.is_empty() {
            lines.last_mut().unwrap().push_str(&l[1..]);
        } else {
            lines.push(l.to_string());
        }
    }
    lines
        .into_iter()
        .filter_map(|l| {
            let (k, v) = l.split_once(':')?;
            let key = k.split(';').next().unwrap_or("").to_ascii_uppercase();
            let v = v
                .replace("\\n", "\n")
                .replace("\\N", "\n")
                .replace("\\,", ",")
                .replace("\\;", ";")
                .replace("\\\\", "\\");
            Some((key, v))
        })
        .collect()
}

fn ical_to_date_time(v: &str) -> (String, String) {
    let v = v.trim().trim_end_matches('Z');
    let (d, t) = v.split_once('T').unwrap_or((v, ""));
    let date = if d.len() == 8 {
        format!("{}-{}-{}", &d[0..4], &d[4..6], &d[6..8])
    } else {
        d.to_string()
    };
    let time = if t.len() >= 4 {
        format!("{}:{}", &t[0..2], &t[2..4])
    } else {
        String::new()
    };
    (date, time)
}

fn parse(text: &str) -> Option<Payload> {
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        if let Some(u) = split_url(t) {
            let path = u.path.trim_start_matches('/');
            let first = path.split(['/', '?']).next().unwrap_or("");
            let second = path
                .split(['?'])
                .next()
                .unwrap_or("")
                .split('/')
                .nth(1)
                .unwrap_or("");
            let pay = |app| Payload::Payment {
                app,
                handle: first.trim_start_matches('$').to_string(),
                amount: second.to_string(),
            };
            match u.host.trim_start_matches("www.") {
                "paypal.me" if !first.is_empty() => return Some(pay(PayApp::PayPal)),
                "cash.app" if first.starts_with('$') => return Some(pay(PayApp::CashApp)),
                "venmo.com" if first == "u" => {
                    return Some(Payload::Payment {
                        app: PayApp::Venmo,
                        handle: second.to_string(),
                        amount: String::new(),
                    })
                }
                _ => {}
            }
        }
        return Some(Payload::Link { url: t.to_string() });
    }
    if lower.starts_with("wifi:") {
        let f = fields(&t[5..]);
        let get = |k: &str| {
            f.iter()
                .find(|(a, _)| a == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let security = match get("T").to_ascii_uppercase().as_str() {
            "WEP" => WifiSecurity::Wep,
            "" | "NOPASS" => WifiSecurity::Open,
            _ => WifiSecurity::Wpa,
        };
        return Some(Payload::Wifi {
            ssid: get("S"),
            password: get("P"),
            security,
            hidden: get("H").eq_ignore_ascii_case("true"),
        });
    }
    if lower.starts_with("mailto:") {
        let rest = &t[7..];
        let (to, q) = rest.split_once('?').unwrap_or((rest, ""));
        let mut subject = String::new();
        let mut body = String::new();
        for kv in q.split('&') {
            if let Some((k, v)) = kv.split_once('=') {
                match k.to_ascii_lowercase().as_str() {
                    "subject" => subject = pct_decode(v),
                    "body" => body = pct_decode(v),
                    _ => {}
                }
            }
        }
        return Some(Payload::Email {
            to: pct_decode(to),
            subject,
            body,
        });
    }
    if lower.starts_with("tel:") {
        return Some(Payload::Phone {
            number: t[4..].to_string(),
        });
    }
    if lower.starts_with("smsto:") || lower.starts_with("sms:") {
        let rest = &t[t.find(':').unwrap() + 1..];
        let (number, message) = rest.split_once(':').unwrap_or((rest, ""));
        let (number, message) = if let Some((n, q)) = number.split_once('?') {
            let body = q
                .split('&')
                .find_map(|kv| kv.strip_prefix("body="))
                .map(pct_decode)
                .unwrap_or_default();
            (n.to_string(), body)
        } else {
            (number.to_string(), message.to_string())
        };
        return Some(Payload::Sms { number, message });
    }
    if lower.starts_with("begin:vcard") {
        let l = unfold_lines(t);
        let get = |k: &str| {
            l.iter()
                .find(|(a, _)| a == k)
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default()
        };
        let adr = get("ADR")
            .split(';')
            .filter(|p| !p.trim().is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let name = {
            let fname = get("FN");
            if fname.is_empty() {
                let n = get("N");
                let mut p = n.split(';');
                let last = p.next().unwrap_or("");
                let first = p.next().unwrap_or("");
                format!("{first} {last}").trim().to_string()
            } else {
                fname
            }
        };
        return Some(Payload::Contact {
            name,
            org: get("ORG").replace(';', " ").trim().to_string(),
            title: get("TITLE"),
            phone: get("TEL"),
            email: get("EMAIL"),
            website: get("URL"),
            address: adr,
            note: get("NOTE"),
        });
    }
    if lower.contains("begin:vevent") {
        let l = unfold_lines(t);
        let get = |k: &str| {
            l.iter()
                .find(|(a, _)| a == k)
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default()
        };
        let (sd, st) = ical_to_date_time(&get("DTSTART"));
        let (mut ed, et) = ical_to_date_time(&get("DTEND"));
        if st.is_empty() && !ed.is_empty() {
            // All-day DTEND is exclusive; show the last day instead.
            if let (Some(s), Some(e)) = (
                crate::payload::parse_date(&sd),
                crate::payload::parse_date(&ed),
            ) {
                if e > s {
                    let (y, m, d) = e;
                    let prev = if d > 1 {
                        (y, m, d - 1)
                    } else if m > 1 {
                        let pm = m - 1;
                        let pd = (28..=31)
                            .rev()
                            .find(|dd| {
                                crate::payload::parse_date(&format!("{y}-{pm}-{dd}")).is_some()
                            })
                            .unwrap_or(28);
                        (y, pm, pd)
                    } else {
                        (y - 1, 12, 31)
                    };
                    ed = format!("{:04}-{:02}-{:02}", prev.0, prev.1, prev.2);
                }
            }
        }
        return Some(Payload::Event {
            title: get("SUMMARY"),
            location: get("LOCATION"),
            start_date: sd,
            start_time: st,
            end_date: ed,
            end_time: et,
            note: get("DESCRIPTION"),
        });
    }
    if lower.starts_with("geo:") {
        let rest = t[4..].split(['?', ';']).next().unwrap_or("");
        let mut p = rest.split(',');
        return Some(Payload::Location {
            address: String::new(),
            lat: p.next().unwrap_or("").to_string(),
            lng: p.next().unwrap_or("").to_string(),
        });
    }
    if t.is_empty() {
        None
    } else {
        Some(Payload::Text {
            text: t.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risks() {
        assert!(link_risks("https://koolhippo.com/menu").is_empty());
        assert!(link_risks("https://www.paypal.com/x").is_empty());
        assert!(link_risks("https://g.page/r/abc/review").is_empty());
        assert_eq!(link_risks("http://koolhippo.com"), vec![Risk::NotHttps]);
        assert!(link_risks("https://203.0.113.9/login").contains(&Risk::IpAddress));
        assert!(link_risks("https://bit.ly/3abc").contains(&Risk::ShortLink));
        assert!(link_risks("https://qrco.de/bdXyz").contains(&Risk::DynamicQrService));
        assert!(link_risks("https://xn--pypal-4ve.com").contains(&Risk::LookAlikeLetters));
        assert!(link_risks("https://paypal.com@evil.example/x").contains(&Risk::HiddenUser));
        assert_eq!(
            link_risks("https://paypal.com.secure-login.example/"),
            vec![Risk::BrandLookAlike("paypal".into())]
        );
        assert_eq!(
            link_risks("https://paypal-support.example"),
            vec![Risk::BrandLookAlike("paypal".into())]
        );
        assert_eq!(
            link_risks("https://paypa1.com/login"),
            vec![Risk::BrandLookAlike("paypal".into())]
        );
        assert!(
            link_risks("https://irs-refund.example").contains(&Risk::BrandLookAlike("irs".into()))
        );
        assert!(link_risks("https://firstpurchase.com").is_empty());
        assert!(link_risks("https://x.example/setup.exe").contains(&Risk::FileDownload));
        assert!(link_risks("https://shop.example.co.uk/a.zip?x=1").contains(&Risk::FileDownload));
        assert_eq!(registrable("a.b.example.co.uk"), "example.co.uk");
        assert!(Risk::BrandLookAlike("paypal".into()).tricky());
        assert!(!Risk::DynamicQrService.tricky() && !Risk::ShortLink.tricky());
    }

    #[test]
    fn reads_every_kind_we_make() {
        use crate::payload::Kind;
        let samples = [
            Payload::Link {
                url: "https://koolhippo.com/menu".into(),
            },
            Payload::Wifi {
                ssid: "Cafe;Hippo".into(),
                password: "p:a\"ss,word".into(),
                security: WifiSecurity::Wpa,
                hidden: true,
            },
            Payload::Email {
                to: "a@b.co".into(),
                subject: "Hi there".into(),
                body: "A&B".into(),
            },
            Payload::Phone {
                number: "+12055550100".into(),
            },
            Payload::Sms {
                number: "5550100".into(),
                message: "Hi".into(),
            },
            Payload::Text {
                text: "hello 世界".into(),
            },
            Payload::Payment {
                app: PayApp::PayPal,
                handle: "HippoCafe".into(),
                amount: "5.50".into(),
            },
            Payload::Payment {
                app: PayApp::CashApp,
                handle: "hippo".into(),
                amount: "".into(),
            },
            Payload::Payment {
                app: PayApp::Venmo,
                handle: "hippo-cafe".into(),
                amount: "".into(),
            },
        ];
        for p in samples {
            let text = p.encode().unwrap();
            let got = inspect(&text).payload.unwrap();
            assert_eq!(got.encode().unwrap(), text, "{p:?}");
        }
        let mut c = Kind::Contact.empty();
        if let Payload::Contact {
            name,
            org,
            phone,
            email,
            website,
            address,
            ..
        } = &mut c
        {
            *name = "Wes Goris".into();
            *org = "KoolHippo, LLC".into();
            *phone = "+12055550100".into();
            *email = "hi@koolhippo.com".into();
            *website = "https://koolhippo.com".into();
            *address = "1 Main St".into();
        }
        let text = c.encode().unwrap();
        assert_eq!(inspect(&text).payload.unwrap().encode().unwrap(), text);
        for (st, et) in [("19:30", "21:00"), ("", "")] {
            let e = Payload::Event {
                title: "Open, house".into(),
                location: "Shop".into(),
                start_date: "2026-12-31".into(),
                start_time: st.into(),
                end_date: "2027-01-01".into(),
                end_time: et.into(),
                note: "Bring a friend".into(),
            };
            let text = e.encode().unwrap();
            assert_eq!(inspect(&text).payload.unwrap().encode().unwrap(), text);
        }
        let loc = inspect("geo:30.69,-88.04");
        assert_eq!(loc.kind(), Kind::Location);
    }
}
