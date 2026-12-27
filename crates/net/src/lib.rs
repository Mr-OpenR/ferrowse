//! Fetching pages over http and https. Certificates are always checked; there is
//! no switch to turn that off. Redirects are followed up to five times.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

const MAX_REDIRECTS: usize = 5;
/// Pages larger than this are refused, so one fetch cannot use all memory.
const MAX_BODY: usize = 16 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(15);

/// A fetched page. `url` is the address after any redirects.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub url: String,
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
struct Url {
    https: bool,
    host: String,
    port: u16,
    /// Path and query, starting with `/`.
    path: String,
}

/// Fetch `url` (http or https), following redirects.
pub fn fetch(url: &str) -> Result<Page, String> {
    let mut current = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let parsed = parse_url(&current)?;
        let (status, headers, body) = request(&parsed)?;
        match location(status, &headers) {
            Some(next) => current = join(&current, &next)?,
            None => {
                return Ok(Page {
                    url: current,
                    status,
                    body,
                })
            }
        }
    }
    Err(format!("more than {MAX_REDIRECTS} redirects"))
}

fn parse_url(url: &str) -> Result<Url, String> {
    let (https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(format!("only http and https are supported: {url}"));
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || authority.contains('@') {
        return Err(format!("bad host in {url}"));
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (
            h,
            p.parse::<u16>().map_err(|_| format!("bad port in {url}"))?,
        ),
        None => (authority, if https { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err(format!("bad host in {url}"));
    }
    Ok(Url {
        https,
        host: host.to_ascii_lowercase(),
        port,
        path: path.to_string(),
    })
}

/// Resolve `target` against the page at `base`: an absolute URL, a `//host` URL,
/// a `/path` on the same host, or a path relative to the base's directory.
pub fn join(base: &str, target: &str) -> Result<String, String> {
    if target.starts_with("http://") || target.starts_with("https://") {
        return Ok(target.to_string());
    }
    let parsed = parse_url(base)?;
    let scheme = if parsed.https { "https" } else { "http" };
    let default = if parsed.https { 443 } else { 80 };
    let port = if parsed.port == default {
        String::new()
    } else {
        format!(":{}", parsed.port)
    };
    let origin = format!("{scheme}://{}{port}", parsed.host);
    if target.starts_with("//") {
        return Ok(format!("{scheme}:{target}"));
    }
    if target.starts_with('/') {
        return Ok(format!("{origin}{target}"));
    }
    let path = parsed.path.split(['?', '#']).next().unwrap_or("/");
    let dir = match path.rfind('/') {
        Some(i) => &path[..=i],
        None => "/",
    };
    Ok(format!("{origin}{dir}{target}"))
}

/// The redirect target, if this response is a redirect with a Location header.
fn location(status: u16, headers: &[(String, String)]) -> Option<String> {
    if !matches!(status, 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    headers
        .iter()
        .find(|(name, _)| name == "location")
        .map(|(_, value)| value.clone())
}

type Response = (u16, Vec<(String, String)>, Vec<u8>);

fn request(url: &Url) -> Result<Response, String> {
    let addr = (url.host.as_str(), url.port)
        .to_socket_addrs()
        .map_err(|e| format!("resolve {}: {e}", url.host))?
        .next()
        .ok_or_else(|| format!("no address for {}", url.host))?;
    let tcp = TcpStream::connect_timeout(&addr, TIMEOUT)
        .map_err(|e| format!("connect {}:{}: {e}", url.host, url.port))?;
    tcp.set_read_timeout(Some(TIMEOUT)).ok();
    tcp.set_write_timeout(Some(TIMEOUT)).ok();
    let head = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: ferrowse\r\nAccept: text/html,*/*;q=0.5\r\nConnection: close\r\n\r\n",
        url.path, url.host
    );
    if url.https {
        let name = ServerName::try_from(url.host.clone())
            .map_err(|_| format!("bad server name {}", url.host))?;
        let config = tls_config()?;
        let conn =
            ClientConnection::new(Arc::new(config), name).map_err(|e| format!("tls: {e}"))?;
        let mut stream = StreamOwned::new(conn, tcp);
        stream
            .write_all(head.as_bytes())
            .map_err(|e| format!("send: {e}"))?;
        let raw = read_all(&mut stream)?;
        parse_response(&raw)
    } else {
        let mut stream = tcp;
        stream
            .write_all(head.as_bytes())
            .map_err(|e| format!("send: {e}"))?;
        let raw = read_all(&mut stream)?;
        parse_response(&raw)
    }
}

/// Read until the server closes. A TLS peer that closes without close_notify is
/// accepted once some bytes arrived; HTTP framing decides if the body is complete.
fn read_all(stream: &mut impl Read) -> Result<Vec<u8>, String> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&buf[..n]);
                if raw.len() > MAX_BODY + 64 * 1024 {
                    return Err("response too large".into());
                }
            }
            Err(e) if e.kind() == ErrorKind::UnexpectedEof && !raw.is_empty() => break,
            Err(e) => return Err(format!("read: {e}")),
        }
    }
    Ok(raw)
}

fn parse_response(raw: &[u8]) -> Result<Response, String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("response has no header end")?;
    let head = std::str::from_utf8(&raw[..split]).map_err(|_| "headers are not text")?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("empty response")?;
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("bad status line: {status_line}"))?;
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some((name.trim().to_ascii_lowercase(), value.trim().to_string()))
        })
        .collect();
    let rest = &raw[split + 4..];
    let chunked = headers
        .iter()
        .any(|(n, v)| n == "transfer-encoding" && v.to_ascii_lowercase().contains("chunked"));
    let body = if chunked {
        dechunk(rest)?
    } else {
        rest.to_vec()
    };
    if body.len() > MAX_BODY {
        return Err("page is too large".into());
    }
    Ok((status, headers, body))
}

/// Decode a chunked body. Trailers after the last chunk are ignored.
fn dechunk(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let line_end = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("chunk size line is cut off")?;
        let size_text = std::str::from_utf8(&data[..line_end]).map_err(|_| "bad chunk size")?;
        let size_hex = size_text.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_hex, 16).map_err(|_| "bad chunk size")?;
        data = &data[line_end + 2..];
        if size == 0 {
            return Ok(out);
        }
        if data.len() < size + 2 {
            return Err("chunk is cut off".into());
        }
        out.extend_from_slice(&data[..size]);
        if out.len() > MAX_BODY {
            return Err("page is too large".into());
        }
        data = &data[size + 2..];
    }
}

// The ring provider is marked deprecated only for lacking post-quantum key exchange;
// that is not needed here, so the warning is allowed on this function alone.
#[allow(deprecated)]
fn tls_config() -> Result<ClientConfig, String> {
    let mut roots = RootCertStore::empty();
    for cert in load_roots()? {
        roots.add(cert).ok();
    }
    if roots.is_empty() {
        return Err("no trusted root certificates found".into());
    }
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(rustls::DEFAULT_VERSIONS)
        .map_err(|e| format!("tls setup: {e}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(config)
}

#[cfg(not(target_os = "android"))]
fn load_roots() -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String> {
    let loaded = rustls_native_certs::load_native_certs();
    if loaded.certs.is_empty() {
        return Err(format!(
            "no system certificates: {:?}",
            loaded.errors.first()
        ));
    }
    Ok(loaded.certs)
}

/// Android has no native-certs support, so read the system CA files directly.
#[cfg(target_os = "android")]
fn load_roots() -> Result<Vec<rustls::pki_types::CertificateDer<'static>>, String> {
    use rustls::pki_types::{pem::PemObject, CertificateDer};
    let mut certs = Vec::new();
    let dir = std::fs::read_dir("/system/etc/security/cacerts")
        .map_err(|e| format!("system certificates: {e}"))?;
    for entry in dir.flatten() {
        if let Ok(bytes) = std::fs::read(entry.path()) {
            for cert in CertificateDer::pem_slice_iter(&bytes).flatten() {
                certs.push(cert);
            }
        }
    }
    Ok(certs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_and_https_urls() {
        let u = parse_url("https://Example.com:8443/a?b=1").unwrap();
        assert_eq!(
            (u.https, u.host.as_str(), u.port, u.path.as_str()),
            (true, "example.com", 8443, "/a?b=1")
        );
        let u = parse_url("http://example.com").unwrap();
        assert_eq!((u.port, u.path.as_str()), (80, "/"));
        assert!(parse_url("ftp://x").is_err());
        assert!(parse_url("http://user@host/").is_err());
    }

    #[test]
    fn joins_targets_against_a_page() {
        let base = "https://a.test/x/page.html?q=1";
        assert_eq!(join(base, "/y").unwrap(), "https://a.test/y");
        assert_eq!(join(base, "https://b.test/").unwrap(), "https://b.test/");
        assert_eq!(
            join(base, "img/a.png").unwrap(),
            "https://a.test/x/img/a.png"
        );
        assert_eq!(join(base, "//c.test/z").unwrap(), "https://c.test/z");
        assert_eq!(
            join("http://h:8080/", "a.png").unwrap(),
            "http://h:8080/a.png"
        );
    }

    #[test]
    fn decodes_chunked_bodies() {
        assert_eq!(
            dechunk(b"4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n").unwrap(),
            b"Wikipedia"
        );
        assert!(dechunk(b"9\r\nshort\r\n").is_err());
    }

    #[test]
    fn fetches_over_plain_http_and_follows_redirect() {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut s, _) = listener.accept().unwrap();
                let mut req = [0u8; 1024];
                let n = s.read(&mut req).unwrap();
                let text = String::from_utf8_lossy(&req[..n]).to_string();
                let reply = if text.starts_with("GET /old") {
                    "HTTP/1.1 301 Moved\r\nLocation: /new\r\nConnection: close\r\n\r\n".to_string()
                } else {
                    "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n"
                        .to_string()
                };
                s.write_all(reply.as_bytes()).unwrap();
            }
        });
        let page = fetch(&format!("http://127.0.0.1:{port}/old")).unwrap();
        assert_eq!(page.status, 200);
        assert_eq!(page.body, b"hello");
        assert_eq!(page.url, format!("http://127.0.0.1:{port}/new"));
    }
}
