//! What goes inside a QR code. Every kind is a *static* code: the data lives in the
//! picture itself, so it can never expire, be switched off, or be redirected.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WifiSecurity {
    #[default]
    Wpa,
    Wep,
    Open,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Payload {
    /// A website, menu, booking page, social profile...
    Link {
        url: String,
    },
    /// A "leave us a review" link (Google, Yelp, etc.). Same as Link, different print wording.
    Review {
        url: String,
    },
    Wifi {
        ssid: String,
        password: String,
        security: WifiSecurity,
        hidden: bool,
    },
    Contact {
        name: String,
        org: String,
        title: String,
        phone: String,
        email: String,
        website: String,
        address: String,
        note: String,
    },
    Email {
        to: String,
        subject: String,
        body: String,
    },
    Phone {
        number: String,
    },
    Sms {
        number: String,
        message: String,
    },
    Text {
        text: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Link,
    Review,
    Wifi,
    Contact,
    Email,
    Phone,
    Sms,
    Text,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Link,
        Kind::Review,
        Kind::Wifi,
        Kind::Contact,
        Kind::Email,
        Kind::Phone,
        Kind::Sms,
        Kind::Text,
    ];
    pub fn empty(self) -> Payload {
        match self {
            Kind::Link => Payload::Link { url: String::new() },
            Kind::Review => Payload::Review { url: String::new() },
            Kind::Wifi => Payload::Wifi {
                ssid: String::new(),
                password: String::new(),
                security: WifiSecurity::Wpa,
                hidden: false,
            },
            Kind::Contact => Payload::Contact {
                name: String::new(),
                org: String::new(),
                title: String::new(),
                phone: String::new(),
                email: String::new(),
                website: String::new(),
                address: String::new(),
                note: String::new(),
            },
            Kind::Email => Payload::Email {
                to: String::new(),
                subject: String::new(),
                body: String::new(),
            },
            Kind::Phone => Payload::Phone {
                number: String::new(),
            },
            Kind::Sms => Payload::Sms {
                number: String::new(),
                message: String::new(),
            },
            Kind::Text => Payload::Text {
                text: String::new(),
            },
        }
    }
}

/// Problems the person can fix. Shown as friendly messages, never as crashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadError {
    Empty,
    BadUrl,
    BadEmail,
    BadPhone,
    WifiPasswordTooShort,
    WepKeyLength,
    TooLong,
}

/// QR version 40 at the highest error correction (H) holds 1,273 bytes; we also allow
/// lower levels for long text, but keep a sane cap so codes stay scannable on paper.
pub const MAX_BYTES: usize = 1200;

impl Payload {
    pub fn kind(&self) -> Kind {
        match self {
            Payload::Link { .. } => Kind::Link,
            Payload::Review { .. } => Kind::Review,
            Payload::Wifi { .. } => Kind::Wifi,
            Payload::Contact { .. } => Kind::Contact,
            Payload::Email { .. } => Kind::Email,
            Payload::Phone { .. } => Kind::Phone,
            Payload::Sms { .. } => Kind::Sms,
            Payload::Text { .. } => Kind::Text,
        }
    }

    /// The exact text that is stored in the QR code.
    pub fn encode(&self) -> Result<String, PayloadError> {
        let s = match self {
            Payload::Link { url } | Payload::Review { url } => normalize_url(url)?,
            Payload::Wifi {
                ssid,
                password,
                security,
                hidden,
            } => {
                if ssid.trim().is_empty() {
                    return Err(PayloadError::Empty);
                }
                let t = match security {
                    WifiSecurity::Wpa => {
                        if password.chars().count() < 8 {
                            return Err(PayloadError::WifiPasswordTooShort);
                        }
                        "WPA"
                    }
                    WifiSecurity::Wep => {
                        if ![5, 10, 13, 26].contains(&password.len()) {
                            return Err(PayloadError::WepKeyLength);
                        }
                        "WEP"
                    }
                    WifiSecurity::Open => "nopass",
                };
                let mut s = format!("WIFI:T:{};S:{};", t, wifi_escape(ssid));
                if *security != WifiSecurity::Open {
                    s.push_str(&format!("P:{};", wifi_escape(password)));
                }
                if *hidden {
                    s.push_str("H:true;");
                }
                s.push(';');
                s
            }
            Payload::Contact {
                name,
                org,
                title,
                phone,
                email,
                website,
                address,
                note,
            } => {
                if [name, org, phone, email]
                    .iter()
                    .all(|v| v.trim().is_empty())
                {
                    return Err(PayloadError::Empty);
                }
                if !email.trim().is_empty() && !valid_email(email) {
                    return Err(PayloadError::BadEmail);
                }
                let mut v = String::from("BEGIN:VCARD\r\nVERSION:3.0\r\n");
                let n = name.trim();
                let (first, last) = match n.rsplit_once(' ') {
                    Some((f, l)) => (f, l),
                    None => (n, ""),
                };
                v.push_str(&format!(
                    "N:{};{};;;\r\n",
                    vcard_escape(last),
                    vcard_escape(first)
                ));
                v.push_str(&format!(
                    "FN:{}\r\n",
                    vcard_escape(if n.is_empty() { org.trim() } else { n })
                ));
                for (key, val) in [
                    ("ORG", org),
                    ("TITLE", title),
                    ("TEL;TYPE=CELL", phone),
                    ("EMAIL", email),
                ] {
                    if !val.trim().is_empty() {
                        v.push_str(&format!("{}:{}\r\n", key, vcard_escape(val.trim())));
                    }
                }
                if !website.trim().is_empty() {
                    v.push_str(&format!(
                        "URL:{}\r\n",
                        vcard_escape(&normalize_url(website)?)
                    ));
                }
                if !address.trim().is_empty() {
                    v.push_str(&format!("ADR:;;{};;;;\r\n", vcard_escape(address.trim())));
                }
                if !note.trim().is_empty() {
                    v.push_str(&format!("NOTE:{}\r\n", vcard_escape(note.trim())));
                }
                v.push_str("END:VCARD");
                v
            }
            Payload::Email { to, subject, body } => {
                if !valid_email(to) {
                    return Err(PayloadError::BadEmail);
                }
                let mut s = format!("mailto:{}", to.trim());
                let mut q = Vec::new();
                if !subject.is_empty() {
                    q.push(format!("subject={}", pct(subject)));
                }
                if !body.is_empty() {
                    q.push(format!("body={}", pct(body)));
                }
                if !q.is_empty() {
                    s.push('?');
                    s.push_str(&q.join("&"));
                }
                s
            }
            Payload::Phone { number } => format!("tel:{}", clean_phone(number)?),
            Payload::Sms { number, message } => {
                let n = clean_phone(number)?;
                if message.is_empty() {
                    format!("SMSTO:{}", n)
                } else {
                    format!("SMSTO:{}:{}", n, message)
                }
            }
            Payload::Text { text } => {
                if text.trim().is_empty() {
                    return Err(PayloadError::Empty);
                }
                text.clone()
            }
        };
        if s.len() > MAX_BYTES {
            return Err(PayloadError::TooLong);
        }
        Ok(s)
    }

    /// Short human summary used for print headlines and the "My codes" list.
    pub fn summary(&self) -> String {
        match self {
            Payload::Link { url } | Payload::Review { url } => {
                let u = url.trim();
                let u = u
                    .strip_prefix("https://")
                    .or_else(|| u.strip_prefix("http://"))
                    .unwrap_or(u);
                u.trim_end_matches('/').to_string()
            }
            Payload::Wifi { ssid, .. } => ssid.clone(),
            Payload::Contact { name, org, .. } => {
                if name.trim().is_empty() {
                    org.clone()
                } else {
                    name.clone()
                }
            }
            Payload::Email { to, .. } => to.clone(),
            Payload::Phone { number } | Payload::Sms { number, .. } => number.clone(),
            Payload::Text { text } => text.chars().take(40).collect(),
        }
    }
}

/// Adds https:// when the person leaves it out; rejects things that are not web links.
pub fn normalize_url(raw: &str) -> Result<String, PayloadError> {
    let u = raw.trim();
    if u.is_empty() {
        return Err(PayloadError::Empty);
    }
    if u.chars().any(char::is_whitespace) {
        return Err(PayloadError::BadUrl);
    }
    let lower = u.to_ascii_lowercase();
    let full = if lower.starts_with("https://") || lower.starts_with("http://") {
        u.to_string()
    } else if lower.contains("://")
        || lower.starts_with("javascript:")
        || lower.starts_with("data:")
    {
        return Err(PayloadError::BadUrl);
    } else {
        format!("https://{}", u)
    };
    let host = full.split('/').nth(2).unwrap_or("");
    let host = host
        .rsplit('@')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("");
    if host.is_empty() || !host.contains('.') || host.starts_with('.') || host.ends_with('.') {
        return Err(PayloadError::BadUrl);
    }
    Ok(full)
}

/// Special characters in Wi-Fi codes must be backslash-escaped (ZXing / Android / iOS format).
pub fn wifi_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | ';' | ',' | ':' | '"') {
            o.push('\\');
        }
        o.push(c);
    }
    o
}

pub fn vcard_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

fn valid_email(e: &str) -> bool {
    let e = e.trim();
    match e.split_once('@') {
        Some((a, b)) => {
            !a.is_empty()
                && b.contains('.')
                && !b.starts_with('.')
                && !b.ends_with('.')
                && !e.contains(char::is_whitespace)
        }
        None => false,
    }
}

fn clean_phone(n: &str) -> Result<String, PayloadError> {
    let mut o = String::new();
    for (i, c) in n.trim().chars().enumerate() {
        if c.is_ascii_digit() || (c == '+' && i == 0) {
            o.push(c);
        } else if !" -().".contains(c) {
            return Err(PayloadError::BadPhone);
        }
    }
    if o.trim_start_matches('+').len() < 3 {
        return Err(PayloadError::BadPhone);
    }
    Ok(o)
}

fn pct(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{:02X}", b));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_gets_https() {
        assert_eq!(
            normalize_url("koolhippo.com").unwrap(),
            "https://koolhippo.com"
        );
        assert_eq!(normalize_url(" http://a.b/x ").unwrap(), "http://a.b/x");
    }
    #[test]
    fn url_rejects_bad() {
        for bad in [
            "",
            "hello",
            "javascript:alert(1)",
            "ftp://a.b",
            "a b.com",
            "data:text/html,x",
            "https://.com",
        ] {
            assert!(normalize_url(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn wifi_format_and_escape() {
        let p = Payload::Wifi {
            ssid: "Cafe;Hippo".into(),
            password: "p:a\"ss,word".into(),
            security: WifiSecurity::Wpa,
            hidden: true,
        };
        assert_eq!(
            p.encode().unwrap(),
            "WIFI:T:WPA;S:Cafe\\;Hippo;P:p\\:a\\\"ss\\,word;H:true;;"
        );
        let open = Payload::Wifi {
            ssid: "Guest".into(),
            password: "x".into(),
            security: WifiSecurity::Open,
            hidden: false,
        };
        assert_eq!(open.encode().unwrap(), "WIFI:T:nopass;S:Guest;;");
    }
    #[test]
    fn wifi_validation() {
        let p = Payload::Wifi {
            ssid: "a".into(),
            password: "short".into(),
            security: WifiSecurity::Wpa,
            hidden: false,
        };
        assert_eq!(p.encode(), Err(PayloadError::WifiPasswordTooShort));
        let p = Payload::Wifi {
            ssid: "a".into(),
            password: "123".into(),
            security: WifiSecurity::Wep,
            hidden: false,
        };
        assert_eq!(p.encode(), Err(PayloadError::WepKeyLength));
    }
    #[test]
    fn vcard() {
        let mut p = Kind::Contact.empty();
        if let Payload::Contact {
            name,
            org,
            phone,
            email,
            ..
        } = &mut p
        {
            *name = "Wes Goris".into();
            *org = "KoolHippo, LLC".into();
            *phone = "+1 (205) 555-0100".into();
            *email = "hi@koolhippo.com".into();
        }
        let s = p.encode().unwrap();
        assert!(s.starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\nN:Goris;Wes;;;\r\nFN:Wes Goris\r\n"));
        assert!(s.contains("ORG:KoolHippo\\, LLC\r\n"));
        assert!(s.ends_with("END:VCARD"));
    }
    #[test]
    fn email_phone_sms() {
        let e = Payload::Email {
            to: "a@b.co".into(),
            subject: "Hi there".into(),
            body: "A&B".into(),
        };
        assert_eq!(
            e.encode().unwrap(),
            "mailto:a@b.co?subject=Hi%20there&body=A%26B"
        );
        assert_eq!(
            Payload::Phone {
                number: "+1 (205) 555-0100".into()
            }
            .encode()
            .unwrap(),
            "tel:+12055550100"
        );
        assert_eq!(
            Payload::Phone {
                number: "call me".into()
            }
            .encode(),
            Err(PayloadError::BadPhone)
        );
        assert_eq!(
            Payload::Sms {
                number: "555 0100".into(),
                message: "Hi".into()
            }
            .encode()
            .unwrap(),
            "SMSTO:5550100:Hi"
        );
        assert_eq!(
            Payload::Email {
                to: "nope".into(),
                subject: "".into(),
                body: "".into()
            }
            .encode(),
            Err(PayloadError::BadEmail)
        );
    }
    #[test]
    fn too_long() {
        let p = Payload::Text {
            text: "x".repeat(MAX_BYTES + 1),
        };
        assert_eq!(p.encode(), Err(PayloadError::TooLong));
    }
    #[test]
    fn serde_roundtrip() {
        for k in Kind::ALL {
            let p = k.empty();
            let j = serde_json::to_string(&p).unwrap();
            assert_eq!(serde_json::from_str::<Payload>(&j).unwrap(), p);
            assert_eq!(p.kind(), k);
        }
    }
}
