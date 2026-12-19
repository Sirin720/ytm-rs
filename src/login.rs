use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Google,
    Spotify,
}

pub enum Outcome {
    Cookie(String),
    Cancelled,
    Failed(String),
}

pub const FLAG: &str = "--login";
pub const SPOTIFY_FLAG: &str = "--login-spotify";

static LOGIN_GEN: AtomicU64 = AtomicU64::new(0);

pub fn spawn(site: Site, _profile_dir: PathBuf, done: impl FnOnce(Outcome) + Send + 'static) {
    let my_gen = LOGIN_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::Builder::new()
        .name("muos-web-login".into())
        .spawn(move || run_login_server(site, my_gen, done))
        .ok();
}

pub fn log_stderr(_window: &'static str, _stderr: impl std::io::Read + Send + 'static) {}
pub fn webkit_env(_cmd: &mut std::process::Command) {}
pub fn child_main(_site: Site, _profile_dir: PathBuf) {}
pub fn forget(_profile_dir: &Path) {}

fn local_ip() -> String {
    for target in ["1.1.1.1:80", "8.8.8.8:80", "192.168.1.1:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0")
            && sock.connect(target).is_ok()
            && let Ok(addr) = sock.local_addr()
        {
            let ip = addr.ip();
            if !ip.is_unspecified() && !ip.is_loopback() {
                return ip.to_string();
            }
        }
    }
    "DEVICE-IP".to_owned()
}

fn bind_listener() -> std::io::Result<(TcpListener, u16)> {
    for port in 8787u16..=8797 {
        if let Ok(l) = TcpListener::bind(("0.0.0.0", port)) {
            return Ok((l, port));
        }
    }
    let l = TcpListener::bind(("0.0.0.0", 0))?;
    let port = l.local_addr()?.port();
    Ok((l, port))
}

fn run_login_server(site: Site, my_gen: u64, done: impl FnOnce(Outcome) + Send + 'static) {
    let (listener, port) = match bind_listener() {
        Ok(x) => x,
        Err(e) => {
            done(Outcome::Failed(format!("Could not start login server: {e}")));
            return;
        }
    };
    let _ = listener.set_nonblocking(true);
    let url = format!("http://{}:{port}", local_ip());
    let title = match site {
        Site::Google => "YouTube Music Sign In",
        Site::Spotify => "Spotify Sign In",
    };
    eprintln!("[muos-login] listening on {url} ({title})");
    eframe::set_login_prompt(Some((title.to_owned(), url.clone())));

    let deadline = Instant::now() + Duration::from_secs(600);
    let finish = |outcome: Outcome| {
        if LOGIN_GEN.load(Ordering::SeqCst) == my_gen {
            eframe::set_login_prompt(None);
        }
        done(outcome);
    };

    loop {
        if LOGIN_GEN.load(Ordering::SeqCst) != my_gen || eframe::take_login_cancel() {
            eprintln!("[muos-login] cancelled");
            finish(Outcome::Cancelled);
            return;
        }
        if Instant::now() > deadline {
            finish(Outcome::Failed("Sign-in timed out".into()));
            return;
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                if let Some(cookie) = handle_client(&mut stream, site, &url) {
                    eprintln!("[muos-login] cookie received (len={})", cookie.len());
                    finish(Outcome::Cookie(cookie));
                    return;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(_) => {
                std::thread::sleep(Duration::from_millis(120));
            }
        }
    }
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, String)> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        match stream.read(&mut tmp) {
            Ok(0) => return None,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = find_subseq(&buf, b"\r\n\r\n") {
                    break pos + 4;
                }
                if buf.len() > 64 * 1024 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    };

    let head = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = head.lines();
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_owned();
    let path = parts.next()?.to_owned();

    let mut content_len = 0usize;
    for line in lines {
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case("content-length")
        {
            content_len = v.trim().parse().unwrap_or(0).min(2 * 1024 * 1024);
        }
    }

    let mut body = buf[header_end..].to_vec();
    while body.len() < content_len {
        let want = (content_len - body.len()).min(tmp.len());
        match stream.read(&mut tmp[..want]) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    body.truncate(content_len.min(body.len()));
    Some((method, path, String::from_utf8_lossy(&body).into_owned()))
}

fn find_subseq(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

fn handle_client(stream: &mut TcpStream, site: Site, url: &str) -> Option<String> {
    let (method, path, body) = read_http_request(stream)?;
    if method == "GET" && (path == "/" || path.starts_with("/?")) {
        let html = build_html(site, url);
        send_response(stream, "200 OK", "text/html; charset=utf-8", &html);
        return None;
    }
    if method == "POST" && path == "/submit" {
        match parse_cookie_input(site, &body) {
            Ok(cookie) => {
                send_response(stream, "200 OK", "text/plain; charset=utf-8", "OK");
                return Some(cookie);
            }
            Err(msg) => {
                send_response(stream, "400 Bad Request", "text/plain; charset=utf-8", &msg);
                return None;
            }
        }
    }
    send_response(stream, "404 Not Found", "text/plain; charset=utf-8", "Not found");
    None
}

fn parse_cookie_input(site: Site, raw: &str) -> Result<String, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("Empty input. Select a cookies.txt file or paste a Cookie / cURL snippet.".into());
    }

    let cookie = if looks_like_netscape(text) {
        parse_netscape(site, text)
    } else if let Some(from_curl) = extract_cookie_from_curl(text) {
        normalize_cookie_header(&from_curl)
    } else {
        normalize_cookie_header(text)
    };

    if cookie.trim().is_empty() {
        return Err(match site {
            Site::Google => "No YouTube/Google cookies found. Export cookies while signed into music.youtube.com and try again.".into(),
            Site::Spotify => "No Spotify cookie (sp_dc) found.".into(),
        });
    }

    match site {
        Site::Spotify => {
            let sp_dc = cookie
                .split(';')
                .find_map(|p| p.trim().strip_prefix("sp_dc="))
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| cookie.trim());
            if sp_dc.is_empty() || sp_dc.contains(' ') {
                return Err("Could not find a valid Spotify sp_dc value.".into());
            }
            Ok(sp_dc.to_owned())
        }
        Site::Google => {
            if !cookie.contains('=') {
                return Err("Invalid cookie format (missing name=value pairs).".into());
            }
            let has_auth = ["SAPISID=", "__Secure-3PAPISID=", "__Secure-1PAPISID=", "SID="]
                .iter()
                .any(|k| cookie.contains(k));
            if !has_auth {
                return Err("Missing auth cookies (SAPISID / SID). Make sure you are signed into music.youtube.com before exporting.".into());
            }
            Ok(cookie)
        }
    }
}

fn looks_like_netscape(text: &str) -> bool {
    text.lines().any(|line| {
        let l = line.trim();
        !l.is_empty() && !l.starts_with("# ") && l.split('\t').count() >= 7
    })
}

fn parse_netscape(site: Site, text: &str) -> String {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let l = l.strip_prefix("#HttpOnly_").unwrap_or(l);
        if l.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = l.split('\t').collect();
        if fields.len() < 7 {
            continue;
        }
        let domain = fields[0].trim_start_matches('.').to_ascii_lowercase();
        let name = fields[5].trim();
        let val = fields[6].trim();
        if name.is_empty() {
            continue;
        }
        let keep = match site {
            Site::Google => {
                domain == "youtube.com"
                    || domain.ends_with(".youtube.com")
                    || domain == "google.com"
                    || domain.ends_with(".google.com")
            }
            Site::Spotify => domain == "spotify.com" || domain.ends_with(".spotify.com"),
        };
        if keep {
            map.insert(name.to_owned(), val.to_owned());
        }
    }
    map.into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn extract_cookie_from_curl(text: &str) -> Option<String> {
    if !text.to_ascii_lowercase().contains("curl") {
        return None;
    }
    let flat = text
        .replace("\\\r\n", " ")
        .replace("\\\n", " ")
        .replace("^\r\n", " ")
        .replace("^\n", " ")
        .replace("^\"", "\"");

    let lower = flat.to_ascii_lowercase();
    for pat in ["-h ", "--header "] {
        let mut start = 0;
        while let Some(rel) = lower[start..].find(pat) {
            let after = start + rel + pat.len();
            if let Some((val, next)) = read_shell_arg(&flat, after) {
                if let Some((hk, hv)) = val.split_once(':')
                    && hk.trim().eq_ignore_ascii_case("cookie")
                {
                    return Some(hv.trim().to_owned());
                }
                start = next;
            } else {
                break;
            }
        }
    }
    for pat in ["-b ", "--cookie "] {
        if let Some(rel) = lower.find(pat)
            && let Some((val, _)) = read_shell_arg(&flat, rel + pat.len())
        {
            return Some(val);
        }
    }
    None
}

fn read_shell_arg(s: &str, mut i: usize) -> Option<(String, usize)> {
    let bytes = s.as_bytes();
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let q = bytes[i];
    if q == b'\'' || q == b'"' {
        i += 1;
        let start = i;
        while i < bytes.len() && bytes[i] != q {
            if q == b'"' && bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            i += 1;
        }
        let val = s[start..i].replace("\\\"", "\"");
        return Some((val, (i + 1).min(bytes.len())));
    }
    let start = i;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    Some((s[start..i].to_owned(), i))
}

fn normalize_cookie_header(raw: &str) -> String {
    let mut header = unquote(raw.trim());
    if let Some((name, rest)) = header.split_once(':')
        && name.trim().eq_ignore_ascii_case("cookie")
    {
        header = unquote(rest.trim());
    }
    let mut out = String::new();
    for part in header.split(char::is_whitespace).filter(|p| !p.is_empty()) {
        let new_cookie = part.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        });
        if new_cookie && !out.is_empty() && !out.ends_with(';') {
            out.push(';');
        }
        if out.ends_with(';') {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

fn unquote(s: &str) -> &str {
    s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).map_or(s, str::trim)
}

fn build_html(site: Site, url: &str) -> String {
    let (title, hint, target_site) = match site {
        Site::Google => (
            "YouTube Music Sign In",
            "Export cookies.txt from music.youtube.com (e.g. with 'Get cookies.txt LOCALLY') and select it below, or paste a Cookie header / Copy as cURL snippet.",
            "SAPISID=...; SID=...  or  curl '...'  or  cookies.txt contents",
        ),
        Site::Spotify => (
            "Spotify Sign In",
            "Upload cookies.txt from open.spotify.com, or paste your sp_dc / Cookie header below.",
            "sp_dc=...  or  Cookie: ...  or  cookies.txt contents",
        ),
    };
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} — YTM-RS</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0; padding: 20px; min-height: 100vh;
    background: #0f0f14; color: #f1f1f5;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: flex; align-items: center; justify-content: center;
  }}
  .card {{
    width: 100%; max-width: 520px;
    background: #1a1a22; border: 1px solid #2e2e3d;
    border-radius: 18px; padding: 24px;
    box-shadow: 0 18px 50px rgba(0,0,0,.45);
  }}
  h1 {{ margin: 0 0 6px; font-size: 22px; display: flex; align-items: center; gap: 10px; }}
  .dot {{ width: 12px; height: 12px; border-radius: 50%; background: #ff4155; display: inline-block; }}
  .sub {{ margin: 0 0 18px; font-size: 13.5px; color: #a7a7bc; line-height: 1.5; }}
  .file-box {{
    display: block; text-align: center; cursor: pointer;
    border: 2px dashed #3b3b4f; border-radius: 12px;
    padding: 18px 14px; margin-bottom: 14px;
    background: #14141b; color: #e4e4ef; font-size: 14.5px; font-weight: 600;
  }}
  .file-box:hover {{ border-color: #ff4155; }}
  .file-box input {{ display: none; }}
  .or {{ text-align: center; color: #7a7a92; font-size: 12px; margin: 10px 0; }}
  textarea {{
    width: 100%; min-height: 130px; resize: vertical;
    background: #121218; color: #f1f1f5;
    border: 1px solid #303042; border-radius: 12px;
    padding: 12px; font-family: monospace; font-size: 12.5px;
  }}
  textarea:focus {{ outline: none; border-color: #ff4155; }}
  button {{
    width: 100%; margin-top: 14px; padding: 14px;
    border: 0; border-radius: 12px; cursor: pointer;
    background: #ff4155; color: #fff; font-size: 15.5px; font-weight: 700;
  }}
  button:disabled {{ opacity: .55; cursor: wait; }}
  #msg {{ margin-top: 14px; font-size: 14px; line-height: 1.45; display: none; padding: 12px; border-radius: 10px; }}
  .err {{ background: rgba(255,65,85,.14); color: #ff8e9a; border: 1px solid rgba(255,65,85,.4); }}
  .ok  {{ background: rgba(45,212,120,.14); color: #6ee7a0; border: 1px solid rgba(45,212,120,.4); }}
  .foot {{ margin-top: 14px; font-size: 11.5px; color: #6f6f85; text-align: center; }}
</style>
</head>
<body>
<div class="card">
  <h1><span class="dot"></span>{title}</h1>
  <p class="sub">{hint}</p>

  <label class="file-box">
    📁 Select cookies.txt (Easiest)
    <input type="file" id="file" accept=".txt,text/plain">
  </label>

  <div class="or">— OR —</div>

  <textarea id="txt" placeholder="{target_site}"></textarea>
  <button id="btn" onclick="send()">Sign In on Device</button>
  <div id="msg"></div>
  <div class="foot">YTM-RS muOS • {url}</div>
</div>
<script>
const txt = document.getElementById('txt');
const btn = document.getElementById('btn');
const msg = document.getElementById('msg');
const file = document.getElementById('file');

function show(text, ok) {{
  msg.style.display = 'block';
  msg.className = ok ? 'ok' : 'err';
  msg.textContent = text;
}}

file.addEventListener('change', async () => {{
  const f = file.files[0];
  if (!f) return;
  const content = await f.text();
  txt.value = content;
  show('Loaded ' + f.name + ' — sending…', true);
  send();
}});

async function send() {{
  const val = txt.value.trim();
  if (!val) {{ show('Please select a cookies.txt file or paste a Cookie / cURL snippet first.', false); return; }}
  btn.disabled = true;
  try {{
    const r = await fetch('/submit', {{
      method: 'POST',
      headers: {{ 'Content-Type': 'text/plain; charset=utf-8' }},
      body: val
    }});
    if (r.ok) {{
      show('✅ Signed in! You can close this tab and check your RG35XX H.', true);
      btn.textContent = 'Done!';
    }} else {{
      const err = await r.text();
      show('❌ ' + err, false);
      btn.disabled = false;
    }}
  }} catch (e) {{
    show('❌ Could not reach the device. Make sure you are on the same Wi-Fi network.', false);
    btn.disabled = false;
  }}
}}
</script>
</body>
</html>"#
    )
}
