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

/// Payment apps we can link to. Masukaba never handles money: the code only opens
/// the person's public payment page in that app or website.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PayApp {
    #[default]
    PayPal,
    Venmo,
    CashApp,
}

impl PayApp {
    pub const ALL: [PayApp; 3] = [PayApp::PayPal, PayApp::Venmo, PayApp::CashApp];
    pub fn label(self) -> &'static str {
        match self {
            PayApp::PayPal => "PayPal",
            PayApp::Venmo => "Venmo",
            PayApp::CashApp => "Cash App",
        }
    }
    /// Venmo's public profile link has no documented amount field, so we don't offer one.
    pub fn takes_amount(self) -> bool {
        !matches!(self, PayApp::Venmo)
    }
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
    /// A calendar event (iCalendar VEVENT). Dates are YYYY-MM-DD, times HH:MM (24 h, local).
    /// No start time = all-day event.
    Event {
        title: String,
        location: String,
        start_date: String,
        start_time: String,
        end_date: String,
        end_time: String,
        note: String,
    },
    /// A place on the map: a street address, or latitude/longitude.
    Location {
        address: String,
        lat: String,
        lng: String,
    },
    /// A link to someone's PayPal.Me, Venmo or Cash App page.
    Payment {
        app: PayApp,
        handle: String,
        amount: String,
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
    Event,
    Location,
    Payment,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::Link,
        Kind::Review,
        Kind::Wifi,
        Kind::Contact,
        Kind::Email,
        Kind::Phone,
        Kind::Sms,
        Kind::Text,
        Kind::Event,
        Kind::Location,
        Kind::Payment,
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
            Kind::Event => Payload::Event {
                title: String::new(),
                location: String::new(),
                start_date: String::new(),
                start_time: String::new(),
                end_date: String::new(),
                end_time: String::new(),
                note: String::new(),
            },
            Kind::Location => Payload::Location {
                address: String::new(),
                lat: String::new(),
                lng: String::new(),
            },
            Kind::Payment => Payload::Payment {
                app: PayApp::PayPal,
                handle: String::new(),
                amount: String::new(),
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
    BadDate,
    BadTime,
    EndBeforeStart,
    BadLocation,
    BadHandle,
    BadAmount,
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
            Payload::Event { .. } => Kind::Event,
            Payload::Location { .. } => Kind::Location,
            Payload::Payment { .. } => Kind::Payment,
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
            Payload::Event {
                title,
                location,
                start_date,
                start_time,
                end_date,
                end_time,
                note,
            } => encode_event(
                title, location, start_date, start_time, end_date, end_time, note,
            )?,
            Payload::Location { address, lat, lng } => {
                let q = if !lat.trim().is_empty() || !lng.trim().is_empty() {
                    let la: f64 = lat.trim().parse().map_err(|_| PayloadError::BadLocation)?;
                    let lo: f64 = lng.trim().parse().map_err(|_| PayloadError::BadLocation)?;
                    if !(-90.0..=90.0).contains(&la) || !(-180.0..=180.0).contains(&lo) {
                        return Err(PayloadError::BadLocation);
                    }
                    format!("{},{}", lat.trim(), lng.trim())
                } else if address.trim().is_empty() {
                    return Err(PayloadError::Empty);
                } else {
                    address.trim().to_string()
                };
                // Google Maps "search" URL: opens in the Maps app or any browser, on
                // iPhone and Android alike, and needs no API key.
                format!(
                    "https://www.google.com/maps/search/?api=1&query={}",
                    pct(&q)
                )
            }
            Payload::Payment {
                app,
                handle,
                amount,
            } => encode_payment(*app, handle, amount)?,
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
            Payload::Event {
                title, start_date, ..
            } => {
                if start_date.trim().is_empty() {
                    title.clone()
                } else {
                    format!("{} ({})", title.trim(), start_date.trim())
                }
            }
            Payload::Location { address, lat, lng } => {
                if address.trim().is_empty() {
                    format!("{}, {}", lat.trim(), lng.trim())
                } else {
                    address.clone()
                }
            }
            Payload::Payment { app, handle, .. } => {
                format!(
                    "{} {}",
                    app.label(),
                    clean_handle(*app, handle).unwrap_or_default()
                )
            }
        }
    }
}

/// Parses YYYY-MM-DD (also accepts YYYY/MM/DD). Returns (y, m, d).
pub fn parse_date(s: &str) -> Option<(i32, u32, u32)> {
    let s = s.trim().replace('/', "-");
    let mut it = s.split('-');
    let y: i32 = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let d: u32 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1900..=2200).contains(&y) || !(1..=12).contains(&m) {
        return None;
    }
    if d < 1 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

/// Parses HH:MM (24 h). Also accepts "7:30 pm" style times.
pub fn parse_time(s: &str) -> Option<(u32, u32)> {
    let t = s.trim().to_ascii_lowercase();
    let (t, pm, am) = if let Some(x) = t.strip_suffix("pm") {
        (x.trim().to_string(), true, false)
    } else if let Some(x) = t.strip_suffix("am") {
        (x.trim().to_string(), false, true)
    } else {
        (t, false, false)
    };
    let (h, m) = match t.split_once(':') {
        Some((h, m)) => (h.trim().parse::<u32>().ok()?, m.trim().parse::<u32>().ok()?),
        None => (t.parse::<u32>().ok()?, 0),
    };
    if m > 59 {
        return None;
    }
    let h = if pm || am {
        if !(1..=12).contains(&h) {
            return None;
        }
        (h % 12) + if pm { 12 } else { 0 }
    } else {
        h
    };
    if h > 23 {
        return None;
    }
    Some((h, m))
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        _ => 28,
    }
}

fn next_day((y, m, d): (i32, u32, u32)) -> (i32, u32, u32) {
    if d < days_in_month(y, m) {
        (y, m, d + 1)
    } else if m < 12 {
        (y, m + 1, 1)
    } else {
        (y + 1, 1, 1)
    }
}

fn ics_escape(s: &str) -> String {
    s.trim()
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

#[allow(clippy::too_many_arguments)]
fn encode_event(
    title: &str,
    location: &str,
    start_date: &str,
    start_time: &str,
    end_date: &str,
    end_time: &str,
    note: &str,
) -> Result<String, PayloadError> {
    if title.trim().is_empty() || start_date.trim().is_empty() {
        return Err(PayloadError::Empty);
    }
    let sd = parse_date(start_date).ok_or(PayloadError::BadDate)?;
    let ed = if end_date.trim().is_empty() {
        sd
    } else {
        parse_date(end_date).ok_or(PayloadError::BadDate)?
    };
    let all_day = start_time.trim().is_empty();
    let mut v = String::from("BEGIN:VEVENT\r\n");
    v.push_str(&format!("SUMMARY:{}\r\n", ics_escape(title)));
    let ymd = |(y, m, d): (i32, u32, u32)| format!("{y:04}{m:02}{d:02}");
    if all_day {
        if ed < sd {
            return Err(PayloadError::EndBeforeStart);
        }
        // DTEND of an all-day event is the day *after* the last day.
        v.push_str(&format!("DTSTART;VALUE=DATE:{}\r\n", ymd(sd)));
        v.push_str(&format!("DTEND;VALUE=DATE:{}\r\n", ymd(next_day(ed))));
    } else {
        let st = parse_time(start_time).ok_or(PayloadError::BadTime)?;
        let et = if end_time.trim().is_empty() {
            // Default: one hour long (same day, capped at 23:59).
            if st.0 < 23 {
                (st.0 + 1, st.1)
            } else {
                (23, 59)
            }
        } else {
            parse_time(end_time).ok_or(PayloadError::BadTime)?
        };
        if (ed, et) < (sd, st) {
            return Err(PayloadError::EndBeforeStart);
        }
        v.push_str(&format!("DTSTART:{}T{:02}{:02}00\r\n", ymd(sd), st.0, st.1));
        v.push_str(&format!("DTEND:{}T{:02}{:02}00\r\n", ymd(ed), et.0, et.1));
    }
    if !location.trim().is_empty() {
        v.push_str(&format!("LOCATION:{}\r\n", ics_escape(location)));
    }
    if !note.trim().is_empty() {
        v.push_str(&format!("DESCRIPTION:{}\r\n", ics_escape(note)));
    }
    v.push_str("END:VEVENT");
    Ok(v)
}

/// Cleans a payment handle: drops a leading @ or $, a pasted profile URL, and spaces.
pub fn clean_handle(app: PayApp, raw: &str) -> Option<String> {
    let mut h = raw.trim();
    for prefix in [
        "https://",
        "http://",
        "www.",
        "paypal.me/",
        "paypal.com/paypalme/",
        "venmo.com/u/",
        "venmo.com/",
        "cash.app/",
        "account.venmo.com/u/",
    ] {
        if h.len() >= prefix.len() && h[..prefix.len()].eq_ignore_ascii_case(prefix) {
            h = &h[prefix.len()..];
        }
    }
    let h = h.trim_start_matches(['@', '$']).trim_end_matches('/');
    let max = match app {
        PayApp::PayPal => 20,
        PayApp::Venmo => 30,
        PayApp::CashApp => 20,
    };
    let ok = !h.is_empty()
        && h.len() <= max
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    ok.then(|| h.to_string())
}

/// "12", "12.5", "12.50", "$12.50" -> "12.50". None for zero, negatives or > 2 decimals.
pub fn clean_amount(raw: &str) -> Option<String> {
    let a = raw.trim().trim_start_matches('$').replace(',', "");
    if a.is_empty() || !a.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let (whole, frac) = a.split_once('.').unwrap_or((&a, ""));
    if whole.is_empty() && frac.is_empty()
        || frac.len() > 2
        || frac.contains('.')
        || whole.len() > 7
    {
        return None;
    }
    let cents: u64 = format!("{}{:0<2}", if whole.is_empty() { "0" } else { whole }, frac)
        .parse()
        .ok()?;
    (cents > 0).then(|| format!("{}.{:02}", cents / 100, cents % 100))
}

fn encode_payment(app: PayApp, handle: &str, amount: &str) -> Result<String, PayloadError> {
    if handle.trim().is_empty() {
        return Err(PayloadError::Empty);
    }
    let h = clean_handle(app, handle).ok_or(PayloadError::BadHandle)?;
    let amt = if amount.trim().is_empty() || !app.takes_amount() {
        None
    } else {
        Some(clean_amount(amount).ok_or(PayloadError::BadAmount)?)
    };
    Ok(match (app, amt) {
        (PayApp::PayPal, None) => format!("https://paypal.me/{h}"),
        (PayApp::PayPal, Some(a)) => format!("https://paypal.me/{h}/{a}"),
        (PayApp::Venmo, _) => format!("https://venmo.com/u/{h}"),
        (PayApp::CashApp, None) => format!("https://cash.app/${h}"),
        (PayApp::CashApp, Some(a)) => format!("https://cash.app/${h}/{a}"),
    })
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

    #[test]
    fn event_timed_and_all_day() {
        let ev = |sd: &str, st: &str, ed: &str, et: &str| Payload::Event {
            title: "Grand opening; free cake".into(),
            location: "12 Main St, Mobile".into(),
            start_date: sd.into(),
            start_time: st.into(),
            end_date: ed.into(),
            end_time: et.into(),
            note: String::new(),
        };
        let s = ev("2026-12-20", "7:30 pm", "", "").encode().unwrap();
        assert_eq!(
            s,
            "BEGIN:VEVENT\r\nSUMMARY:Grand opening\\; free cake\r\nDTSTART:20261220T193000\r\nDTEND:20261220T203000\r\nLOCATION:12 Main St\\, Mobile\r\nEND:VEVENT"
        );
        let s = ev("2026-12-31", "", "2026-12-31", "").encode().unwrap();
        assert!(s.contains("DTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270101\r\n"));
        assert_eq!(
            ev("2026-02-30", "", "", "").encode(),
            Err(PayloadError::BadDate)
        );
        assert_eq!(
            ev("2026-02-03", "25:00", "", "").encode(),
            Err(PayloadError::BadTime)
        );
        assert_eq!(
            ev("2026-02-03", "10:00", "2026-02-03", "09:00").encode(),
            Err(PayloadError::EndBeforeStart)
        );
        assert_eq!(parse_date("2028/2/29"), Some((2028, 2, 29)));
        assert_eq!(parse_time("12 am"), Some((0, 0)));
        assert_eq!(parse_time("12:15pm"), Some((12, 15)));
    }
    #[test]
    fn location() {
        let p = Payload::Location {
            address: "1 Main St, Mobile, AL".into(),
            lat: String::new(),
            lng: String::new(),
        };
        assert_eq!(
            p.encode().unwrap(),
            "https://www.google.com/maps/search/?api=1&query=1%20Main%20St%2C%20Mobile%2C%20AL"
        );
        let p = Payload::Location {
            address: String::new(),
            lat: "30.6954".into(),
            lng: "-88.0399".into(),
        };
        assert!(p.encode().unwrap().ends_with("query=30.6954%2C-88.0399"));
        let p = Payload::Location {
            address: String::new(),
            lat: "95".into(),
            lng: "0".into(),
        };
        assert_eq!(p.encode(), Err(PayloadError::BadLocation));
    }
    #[test]
    fn payments() {
        let pay = |app, h: &str, a: &str| {
            Payload::Payment {
                app,
                handle: h.into(),
                amount: a.into(),
            }
            .encode()
        };
        assert_eq!(
            pay(PayApp::PayPal, "@HippoCafe", "").unwrap(),
            "https://paypal.me/HippoCafe"
        );
        assert_eq!(
            pay(PayApp::PayPal, "https://paypal.me/HippoCafe", "$5.5").unwrap(),
            "https://paypal.me/HippoCafe/5.50"
        );
        assert_eq!(
            pay(PayApp::CashApp, "$hippo", "12").unwrap(),
            "https://cash.app/$hippo/12.00"
        );
        assert_eq!(
            pay(PayApp::Venmo, "hippo-cafe", "9").unwrap(),
            "https://venmo.com/u/hippo-cafe"
        );
        assert_eq!(
            pay(PayApp::PayPal, "bad name!", ""),
            Err(PayloadError::BadHandle)
        );
        assert_eq!(pay(PayApp::PayPal, "ok", "0"), Err(PayloadError::BadAmount));
        assert_eq!(
            pay(PayApp::PayPal, "ok", "1.234"),
            Err(PayloadError::BadAmount)
        );
        assert_eq!(clean_amount("1,250"), Some("1250.00".into()));
        assert_eq!(clean_amount(".5"), Some("0.50".into()));
    }
}
