//! Batch mode: many codes at once from a list or spreadsheet (CSV, or cells pasted from
//! Excel / Google Sheets), saved as a ZIP of pictures and as print sheets.

use crate::payload::{Kind, Payload, PayloadError, WifiSecurity};

/// Most rows we take in one go (keeps memory and print jobs reasonable).
pub const MAX_ROWS: usize = 500;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// 1-based line number in the pasted text / file, for friendly error messages.
    pub line: usize,
    /// Printed under the code and used for the file name.
    pub label: String,
    pub payload: Result<Payload, PayloadError>,
}

/// Splits one CSV line (RFC 4180 quotes, doubled "" inside quotes).
fn split_line(line: &str, delim: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' && cur.trim().is_empty() {
            cur.clear();
            quoted = true;
        } else if c == delim {
            out.push(std::mem::take(&mut cur).trim().to_string());
        } else {
            cur.push(c);
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// Splits text into records, keeping newlines that are inside quotes.
fn records(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quotes = 0usize;
    let mut start = 1;
    for (i, line) in text.lines().enumerate() {
        if cur.is_empty() {
            start = i + 1;
        } else {
            cur.push('\n');
        }
        cur.push_str(line);
        quotes += line.matches('"').count();
        if quotes.is_multiple_of(2) {
            out.push((start, std::mem::take(&mut cur)));
            quotes = 0;
        }
    }
    if !cur.is_empty() {
        out.push((start, cur));
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Col {
    Label,
    Type,
    Url,
    Text,
    Phone,
    Email,
    Ssid,
    Password,
    Security,
    Message,
    Subject,
}

fn header(cell: &str) -> Option<Col> {
    let c = cell.trim().to_lowercase();
    let c = c.trim_matches(|ch: char| !ch.is_alphanumeric());
    Some(match c {
        "name" | "label" | "title" | "item" | "nombre" | "nom" | "etiqueta" | "étiquette" => {
            Col::Label
        }
        "type" | "kind" | "tipo" => Col::Type,
        "url" | "link" | "website" | "web" | "site" | "enlace" | "lien" => Col::Url,
        "text" | "content" | "data" | "texto" | "texte" => Col::Text,
        "phone" | "tel" | "telephone" | "teléfono" | "telefone" | "téléphone" => Col::Phone,
        "email" | "e-mail" | "mail" | "correo" => Col::Email,
        "ssid" | "network" | "wifi" | "wi-fi" | "red" | "réseau" => Col::Ssid,
        "password" | "pass" | "contraseña" | "mot de passe" | "senha" => Col::Password,
        "security" | "seguridad" | "sécurité" => Col::Security,
        "message" | "sms" | "mensaje" => Col::Message,
        "subject" | "asunto" | "sujet" => Col::Subject,
        _ => return None,
    })
}

fn looks_like_email(s: &str) -> bool {
    let s = s.trim();
    !s.contains(' ')
        && s.split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && b.contains('.'))
}

fn looks_like_phone(s: &str) -> bool {
    let digits = s.chars().filter(char::is_ascii_digit).count();
    digits >= 7
        && s.trim()
            .chars()
            .all(|c| c.is_ascii_digit() || " +-().".contains(c))
}

fn looks_like_url(s: &str) -> bool {
    let s = s.trim();
    let l = s.to_ascii_lowercase();
    l.starts_with("http://")
        || l.starts_with("https://")
        || (!s.contains(' ') && !s.contains('@') && s.contains('.') && {
            let host = s.split('/').next().unwrap_or("");
            host.rsplit('.')
                .next()
                .is_some_and(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()))
        })
}

/// Guesses the kind of a single cell when there is no header or type column.
pub fn guess(content: &str) -> Payload {
    let c = content.trim().to_string();
    if c.to_ascii_uppercase().starts_with("WIFI:") || c.to_ascii_uppercase().starts_with("BEGIN:") {
        // A ready-made Wi-Fi, contact or event code: keep its kind when it reads cleanly
        // and makes the exact same code, otherwise keep the text as it is.
        return crate::inspect::inspect(&c)
            .payload
            .filter(|p| p.encode().ok().as_deref() == Some(c.as_str()))
            .unwrap_or(Payload::Text { text: c });
    }
    if looks_like_email(&c) {
        Payload::Email {
            to: c,
            subject: String::new(),
            body: String::new(),
        }
    } else if looks_like_url(&c) {
        Payload::Link { url: c }
    } else if looks_like_phone(&c) {
        Payload::Phone { number: c }
    } else {
        Payload::Text { text: c }
    }
}

fn kind_from(cell: &str) -> Option<Kind> {
    Some(match cell.trim().to_lowercase().as_str() {
        "link" | "url" | "website" | "menu" => Kind::Link,
        "review" => Kind::Review,
        "wifi" | "wi-fi" => Kind::Wifi,
        "text" => Kind::Text,
        "phone" | "tel" => Kind::Phone,
        "email" | "e-mail" => Kind::Email,
        "sms" | "text message" => Kind::Sms,
        _ => return None,
    })
}

/// Reads pasted cells or a CSV file into rows. Blank lines are skipped.
pub fn parse(text: &str) -> Vec<Row> {
    let text = text.trim_start_matches('\u{feff}');
    let recs = records(text);
    // Ready-made Wi-Fi/contact/event codes use ';' inside them: leave them out when
    // guessing which character separates the columns.
    let sample = recs
        .iter()
        .take(5)
        .map(|(_, r)| &r[..code_start(r).unwrap_or(r.len())])
        .collect::<Vec<_>>()
        .join("\n");
    let delim = if sample.contains('\t') {
        '\t'
    } else if !sample.contains(',') && sample.contains(';') {
        ';'
    } else {
        ','
    };
    let mut rows = Vec::new();
    let mut cols: Option<Vec<Option<Col>>> = None;
    for (idx, (line_no, rec)) in recs.iter().enumerate() {
        if rec.trim().is_empty() {
            continue;
        }
        let mut cells = split_line(rec, delim);
        // With ';' columns, glue a ready-made code back together if it got split.
        if delim == ';' {
            if let Some(i) = cells.iter().position(|c| is_code(c)) {
                let joined = cells[i..].join(";");
                cells.truncate(i);
                cells.push(joined);
            }
        }
        if idx == 0 || (cols.is_none() && rows.is_empty()) {
            let h: Vec<Option<Col>> = cells.iter().map(|c| header(c)).collect();
            let known = h.iter().filter(|c| c.is_some()).count();
            if known >= 1 && known * 2 >= cells.len() && h.iter().any(|c| *c != Some(Col::Label)) {
                cols = Some(h);
                continue;
            }
        }
        if rows.len() >= MAX_ROWS {
            break;
        }
        let row = match &cols {
            Some(h) => from_columns(h, &cells),
            None => {
                let (label, content) = match cells.len() {
                    0 => continue,
                    1 => (String::new(), cells[0].clone()),
                    _ => (cells[0].clone(), cells[1..].join(&delim.to_string())),
                };
                // "Label, content" vs "content, label": take the cell that looks like data.
                let (label, content) = if !label.is_empty()
                    && !matches!(
                        guess(&content),
                        Payload::Link { .. } | Payload::Email { .. } | Payload::Phone { .. }
                    )
                    && matches!(
                        guess(&label),
                        Payload::Link { .. } | Payload::Email { .. } | Payload::Phone { .. }
                    ) {
                    (content, label)
                } else {
                    (label, content)
                };
                if content.trim().is_empty() {
                    continue;
                }
                (label, guess(&content))
            }
        };
        let (label, payload) = row;
        let encoded = payload.encode().map(|_| payload.clone());
        let label = if label.trim().is_empty() {
            payload.summary()
        } else {
            label
        };
        rows.push(Row {
            line: *line_no,
            label,
            payload: encoded,
        });
    }
    rows
}

/// Where a ready-made code (WIFI:, BEGIN:VCARD, BEGIN:VEVENT) starts in a line.
fn code_start(line: &str) -> Option<usize> {
    let up = line.to_ascii_uppercase();
    [up.find("WIFI:"), up.find("BEGIN:")]
        .into_iter()
        .flatten()
        .min()
}

fn is_code(cell: &str) -> bool {
    code_start(cell.trim()) == Some(0)
}

fn from_columns(h: &[Option<Col>], cells: &[String]) -> (String, Payload) {
    let get = |want: Col| -> String {
        h.iter()
            .zip(cells)
            .find(|(c, v)| **c == Some(want) && !v.trim().is_empty())
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let label = get(Col::Label);
    // A ready-made code in any content column (url, text...) is used as it is.
    if let Some((_, v)) = h
        .iter()
        .zip(cells)
        .find(|(c, v)| **c != Some(Col::Label) && **c != Some(Col::Type) && is_code(v))
    {
        return (label, guess(v));
    }
    let kind = kind_from(&get(Col::Type));
    let url = get(Col::Url);
    let ssid = get(Col::Ssid);
    let email = get(Col::Email);
    let phone = get(Col::Phone);
    let text = get(Col::Text);
    let kind = kind.unwrap_or(if !ssid.is_empty() {
        Kind::Wifi
    } else if !url.is_empty() {
        Kind::Link
    } else if !email.is_empty() {
        Kind::Email
    } else if !phone.is_empty() && !get(Col::Message).is_empty() {
        Kind::Sms
    } else if !phone.is_empty() {
        Kind::Phone
    } else {
        Kind::Text
    });
    let p = match kind {
        Kind::Link => Payload::Link {
            url: if url.is_empty() { text.clone() } else { url },
        },
        Kind::Review => Payload::Review {
            url: if url.is_empty() { text.clone() } else { url },
        },
        Kind::Wifi => {
            let password = get(Col::Password);
            let sec = get(Col::Security).to_lowercase();
            let security = if sec.contains("wep") {
                WifiSecurity::Wep
            } else if password.is_empty()
                || sec.contains("open")
                || sec.contains("none")
                || sec.contains("nopass")
            {
                WifiSecurity::Open
            } else {
                WifiSecurity::Wpa
            };
            Payload::Wifi {
                ssid,
                password,
                security,
                hidden: false,
            }
        }
        Kind::Email => Payload::Email {
            to: email,
            subject: get(Col::Subject),
            body: get(Col::Message),
        },
        Kind::Phone => Payload::Phone { number: phone },
        Kind::Sms => Payload::Sms {
            number: phone,
            message: get(Col::Message),
        },
        _ => Payload::Text {
            text: if text.is_empty() {
                // Fall back to the first non-label cell.
                h.iter()
                    .zip(cells)
                    .find(|(c, v)| {
                        **c != Some(Col::Label) && **c != Some(Col::Type) && !v.is_empty()
                    })
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default()
            } else {
                text
            },
        },
    };
    (label, p)
}

/// A safe, unique-looking file name: "007-table-4.png".
pub fn file_name(index: usize, label: &str, ext: &str) -> String {
    let mut s: String = label
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s: String = s.trim_matches('-').chars().take(40).collect();
    if s.is_empty() {
        format!("{:03}.{ext}", index + 1)
    } else {
        format!("{:03}-{s}.{ext}", index + 1)
    }
}

/// A plain ZIP archive (no compression: PNGs are already compressed). Names are UTF-8.
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in files {
        let mut crc = flate2::Crc::new();
        crc.update(data);
        let crc = crc.sum();
        let offset = out.len() as u32;
        // Local file header. DOS date 1980-01-01 00:00 (0x0021, 0x0000).
        le32(&mut out, 0x0403_4b50);
        le16(&mut out, 20);
        le16(&mut out, 0x0800);
        le16(&mut out, 0);
        le16(&mut out, 0);
        le16(&mut out, 0x0021);
        le32(&mut out, crc);
        le32(&mut out, data.len() as u32);
        le32(&mut out, data.len() as u32);
        le16(&mut out, name.len() as u16);
        le16(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        // Central directory entry.
        le32(&mut central, 0x0201_4b50);
        le16(&mut central, 20);
        le16(&mut central, 20);
        le16(&mut central, 0x0800);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0x0021);
        le32(&mut central, crc);
        le32(&mut central, data.len() as u32);
        le32(&mut central, data.len() as u32);
        le16(&mut central, name.len() as u16);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le16(&mut central, 0);
        le32(&mut central, 0);
        le32(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    le32(&mut out, 0x0605_4b50);
    le16(&mut out, 0);
    le16(&mut out, 0);
    le16(&mut out, files.len() as u16);
    le16(&mut out, files.len() as u16);
    le32(&mut out, central.len() as u32);
    le32(&mut out, cd_offset);
    le16(&mut out, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(r: &Row) -> &Payload {
        r.payload.as_ref().unwrap()
    }

    #[test]
    fn plain_list() {
        let rows = parse("koolhippo.com/menu\nhttps://example.com/a\n\nhi@koolhippo.com\n(205) 555-0100\nThanks for visiting!\n");
        assert_eq!(rows.len(), 5);
        assert!(matches!(ok(&rows[0]), Payload::Link { .. }));
        assert_eq!(rows[0].label, "koolhippo.com/menu");
        assert!(matches!(ok(&rows[2]), Payload::Email { .. }));
        assert!(matches!(ok(&rows[3]), Payload::Phone { .. }));
        assert!(matches!(ok(&rows[4]), Payload::Text { .. }));
        assert_eq!(rows[4].line, 6);
        let w = parse("Guest\tWIFI:T:WPA;S:Hippo Guest;P:watermelon42;;");
        assert!(matches!(ok(&w[0]), Payload::Wifi { .. }));
        assert_eq!(
            ok(&w[0]).encode().unwrap(),
            "WIFI:T:WPA;S:Hippo Guest;P:watermelon42;;"
        );
        let code = "WIFI:T:WPA;S:Guest;P:watermelon42;;";
        for text in [
            format!("Name,URL\nHippo Guest,{code}\n"),
            format!("Name,Text\nHippo Guest,{code}\n"),
            format!("{code}\n"),
            format!("Hippo Guest;{code}\n"),
        ] {
            let r = parse(&text);
            assert_eq!(r.len(), 1, "{text}");
            assert!(matches!(ok(&r[0]), Payload::Wifi { .. }), "{text}");
            assert_eq!(ok(&r[0]).encode().unwrap(), code, "{text}");
        }
        assert_eq!(
            parse(&format!("Name,URL\nHippo Guest,{code}\n"))[0].label,
            "Hippo Guest"
        );
    }

    #[test]
    fn excel_paste_label_and_link() {
        let rows =
            parse("Table 1\thttps://koolhippo.com/t/1\nTable 2\thttps://koolhippo.com/t/2\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].label, "Table 2");
        assert_eq!(ok(&rows[1]).encode().unwrap(), "https://koolhippo.com/t/2");
        // Swapped columns still work.
        let rows = parse("https://koolhippo.com/t/1,Table 1");
        assert_eq!(rows[0].label, "Table 1");
    }

    #[test]
    fn csv_with_headers_quotes_and_wifi() {
        let csv = "Name,Type,SSID,Password,URL\n\"Lobby, front\",wifi,Hippo Guest,watermelon42,\nMenu,,,,\"koolhippo.com/menu\"\nBad,wifi,X,short,\n";
        let rows = parse(csv);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].label, "Lobby, front");
        assert_eq!(
            ok(&rows[0]).encode().unwrap(),
            "WIFI:T:WPA;S:Hippo Guest;P:watermelon42;;"
        );
        assert!(matches!(ok(&rows[1]), Payload::Link { .. }));
        assert_eq!(rows[2].payload, Err(PayloadError::WifiPasswordTooShort));
        assert_eq!(rows[2].line, 4);
    }

    #[test]
    fn semicolon_csv_and_multiline_cell() {
        let rows = parse("Nombre;Texto\nNota;\"línea 1\nlínea 2\"\n");
        assert_eq!(rows.len(), 1);
        assert_eq!(ok(&rows[0]).encode().unwrap(), "línea 1\nlínea 2");
    }

    #[test]
    fn cap_and_names() {
        let many: String = (0..MAX_ROWS + 20)
            .map(|i| format!("https://k.com/{i}\n"))
            .collect();
        assert_eq!(parse(&many).len(), MAX_ROWS);
        assert_eq!(
            file_name(6, "Table #4 / patio", "png"),
            "007-Table-4-patio.png"
        );
        assert_eq!(file_name(0, "///", "svg"), "001.svg");
    }

    #[test]
    fn zip_is_valid() {
        let z = zip(&[
            ("a.txt".into(), b"hello".to_vec()),
            ("ñ/b.txt".into(), vec![1, 2, 3]),
        ]);
        assert_eq!(&z[0..4], b"PK\x03\x04");
        assert_eq!(&z[z.len() - 22..z.len() - 18], b"PK\x05\x06");
        if std::process::Command::new("unzip")
            .arg("-v")
            .output()
            .is_ok()
        {
            let p = std::env::temp_dir().join(format!("mk-{}.zip", std::process::id()));
            std::fs::write(&p, &z).unwrap();
            let st = std::process::Command::new("unzip")
                .arg("-tq")
                .arg(&p)
                .output()
                .unwrap();
            let _ = std::fs::remove_file(&p);
            assert!(
                st.status.success(),
                "{}",
                String::from_utf8_lossy(&st.stdout)
            );
        }
    }
}
