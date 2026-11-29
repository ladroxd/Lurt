//! The PDF editor's files, packed into the exe, and the address space they're served
//! from. Only a tab opened with "Edit PDF" can reach it, and only for that one PDF.

use std::{borrow::Cow, io::Read};

use wry::http::{Request, Response};

pub const SCHEME: &str = "lurt-pdf";
pub const PAGE: &str = "https://lurt-pdf.localhost/editor.html";
/// The largest PDF the editor opens.
const LIMIT: u64 = 200 * 1024 * 1024;

macro_rules! packed {
    ($name:literal) => {
        ($name, include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".gz")).as_slice())
    };
}

const FILES: [(&str, &[u8]); 9] = [
    packed!("editor.html"),
    packed!("editor.css"),
    packed!("editor.js"),
    packed!("pdf.min.mjs"),
    packed!("pdf.worker.min.mjs"),
    packed!("pdf-lib.min.js"),
    packed!("jbig2.wasm"),
    packed!("openjpeg.wasm"),
    packed!("qcms_bg.wasm"),
];

type Reply = Response<Cow<'static, [u8]>>;

/// Whether the editor can fetch a PDF from this address.
pub fn can_open(address: &str) -> bool {
    url::Url::parse(address).is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "file"))
}

/// Answer a request from an editor tab that was opened for the PDF at `source`.
pub fn serve(source: &str, request: &Request<Vec<u8>>) -> Reply {
    let path = request.uri().path().trim_start_matches('/');
    if path == "document" {
        return match document(source) {
            Some(bytes) => {
                let name = url::form_urlencoded::byte_serialize(file_name(source).as_bytes()).collect::<String>();
                // Form encoding writes spaces as "+"; the page decodes percent escapes.
                reply(200, "application/pdf", Some(&name.replace('+', "%20")), bytes.into())
            }
            None => reply(404, "text/plain", None, Cow::Borrowed(b"")),
        };
    }
    let Some((name, packed)) = FILES.iter().find(|f| f.0 == path) else {
        return reply(404, "text/plain", None, Cow::Borrowed(b""));
    };
    let mut bytes = Vec::new();
    if flate2::read::GzDecoder::new(*packed).read_to_end(&mut bytes).is_err() {
        return reply(500, "text/plain", None, Cow::Borrowed(b""));
    }
    let kind = match name.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css",
        Some("wasm") => "application/wasm",
        _ => "text/javascript",
    };
    reply(200, kind, None, bytes.into())
}

fn reply(status: u16, kind: &str, name: Option<&str>, body: Cow<'static, [u8]>) -> Reply {
    let mut r = Response::builder().status(status).header("Content-Type", kind);
    if let Some(name) = name {
        r = r.header("X-Name", name);
    }
    r.body(body).unwrap_or_default()
}

/// The file's name, for the tab title and the saved copy.
pub fn file_name(source: &str) -> String {
    let last = url::Url::parse(source)
        .ok()
        .and_then(|u| u.path_segments().and_then(|mut s| s.next_back().map(str::to_string)))
        .unwrap_or_default();
    let name: Vec<u8> = percent_decode(&last);
    let name = String::from_utf8_lossy(&name).into_owned();
    if name.is_empty() { "document.pdf".into() } else { name }
}

fn percent_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%')
            .then(|| b.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(c) => {
                out.push(c);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    out
}

/// The PDF itself: read from disk, or downloaded again (without your cookies).
fn document(source: &str) -> Option<Vec<u8>> {
    let u = url::Url::parse(source).ok()?;
    let mut bytes = Vec::new();
    match u.scheme() {
        "file" => {
            std::fs::File::open(u.to_file_path().ok()?).ok()?.take(LIMIT).read_to_end(&mut bytes).ok()?;
        }
        "http" | "https" => {
            let agent: ureq::Agent =
                ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(60))).build().into();
            let mut r = agent
                .get(u.as_str())
                .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
                .call()
                .ok()?;
            bytes = r.body_mut().with_config().limit(LIMIT).read_to_vec().ok()?;
        }
        _ => return None,
    }
    // A sign-in page or an error page isn't the PDF.
    bytes.windows(5).take(1024).any(|w| w == b"%PDF-").then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_addresses() {
        assert!(can_open("file:///C:/a%20b/Report.PDF"));
        assert!(can_open("https://a.example/view?id=2"));
        assert!(!can_open("data:text/plain,x.pdf"));
        assert_eq!(file_name("file:///C:/a%20b/My%20Report.pdf"), "My Report.pdf");
        assert_eq!(file_name("https://a.example/"), "document.pdf");
    }
}
