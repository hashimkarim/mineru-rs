//! What all servers here have in common: how requests are taken and answered.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, Request};
use axum::http::header::{self, HeaderMap, HeaderName, HeaderValue};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use flate2::Compression;
use flate2::write::GzEncoder;
use http_body_util::BodyExt;
use serde::Serialize;

use crate::problem::{Problem, Result};

/// Shorter answers are not compressed.
const LEAST_PACKED: usize = 1000;

pub fn json_response(status: StatusCode, value: &impl Serialize) -> Response {
    match serde_json::to_vec(value) {
        Ok(json) => (status, [(header::CONTENT_TYPE, "application/json")], json).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub fn ok(value: &impl Serialize) -> Response {
    json_response(StatusCode::OK, value)
}

pub fn text(headers: &HeaderMap, name: impl header::AsHeaderName) -> Option<&str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// A request without its body.
pub struct Call {
    pub method: Method,
    /// The parts of the path, decoded.
    pub path: Vec<String>,
    pub query: Option<String>,
    pub headers: HeaderMap,
    /// How the caller reached the server: `http://127.0.0.1:8000`.
    pub base: String,
}

impl Call {
    fn new(request: &Request, own: &str) -> Self {
        let (uri, headers) = (request.uri(), request.headers());
        let peer = request.extensions().get::<ConnectInfo<SocketAddr>>();
        let is_near = peer.is_some_and(|peer| peer.ip().is_loopback());
        // A server in front of this one says what was asked of it.
        let said = text(headers, "x-forwarded-proto").filter(|_| is_near);
        let scheme = if said.is_some_and(|said| said.trim() == "https") { "https" } else { "http" };
        let host = text(headers, header::HOST).map_or_else(|| own.into(), String::from);
        let path = uri.path().strip_prefix('/').unwrap_or(uri.path());
        Self {
            method: request.method().clone(),
            path: path.split('/').map(pyext::unquote).collect(),
            query: uri.query().map(String::from),
            headers: headers.clone(),
            base: format!("{scheme}://{host}"),
        }
    }

    /// Fails with other methods than this one.
    pub fn only(&self, method: Method) -> Result<()> {
        if self.method == method { Ok(()) } else { Err(Problem::unknown(405, "Method Not Allowed")) }
    }

    pub fn is_authorized(&self, key: &str) -> bool {
        let said = text(&self.headers, header::AUTHORIZATION).and_then(|said| said.strip_prefix("Bearer "));
        key.is_empty() || said.is_some_and(|said| is_same(said, key))
    }
}

/// Whether a key is the right one. It takes the same time for all wrong ones of
/// the right length, so that nobody can find out how much of one is right.
pub fn is_same(said: &str, key: &str) -> bool {
    let differs = said.bytes().zip(key.bytes()).fold(0, |all, (a, b)| std::hint::black_box(all | (a ^ b)));
    said.len() == key.len() && differs == 0
}

pub fn not_found() -> Problem {
    Problem::unknown(404, "Not Found")
}

pub fn invalid_key() -> Problem {
    Problem::new(401, "invalid_api_key", "Invalid or missing API key")
}

/// The longest request without a file. The longest that means something has a
/// hundred files with long names.
const LONGEST_REQUEST: usize = 64 << 20;

pub async fn whole_body(mut body: Body) -> Result<Bytes> {
    let mut out = Vec::new();
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|_| Problem::new(400, "request_interrupted", "Request interrupted"))?;
        out.extend_from_slice(&frame.into_data().unwrap_or_default());
        if out.len() > LONGEST_REQUEST {
            return Err(Problem::new(413, "invalid_request", "The request is too long"));
        }
    }
    Ok(out.into())
}

/// The next piece of a body, or `None` at its end.
pub async fn next_piece(body: &mut Body) -> Result<Option<Bytes>> {
    loop {
        match body.frame().await {
            None => return Ok(None),
            Some(Ok(frame)) => {
                if let Ok(data) = frame.into_data() {
                    return Ok(Some(data));
                }
            }
            Some(Err(_)) => {
                let message = "Upload interrupted; retry this file on the same task";
                return Err(Problem::new(400, "upload_interrupted", message));
            }
        }
    }
}

/// Answers calls.
pub trait Service: Send + Sync + 'static {
    fn answer(&self, call: Call, body: Body) -> impl Future<Output = Result<Response>> + Send;
}

/// For callers that cannot read compressed answers.
async fn unpack(answer: Response) -> Response {
    let (mut head, body) = answer.into_parts();
    let packed = axum::body::to_bytes(body, usize::MAX).await.unwrap_or_default();
    let mut data = Vec::new();
    if flate2::read::GzDecoder::new(&packed[..]).read_to_end(&mut data).is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    head.headers.remove(header::CONTENT_ENCODING);
    head.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(head, Body::from(data))
}

/// Compresses an answer that is whole and long, if the caller can read that.
async fn pack(accepts: bool, answer: Response) -> Response {
    let kind = text(answer.headers(), header::CONTENT_TYPE).unwrap_or_default();
    let is_packed = answer.headers().contains_key(header::CONTENT_ENCODING);
    if is_packed && !accepts {
        return unpack(answer).await;
    }
    let is_text = kind.starts_with("application/json") || kind.starts_with("application/javascript");
    if !accepts || is_packed || !is_text {
        return answer;
    }
    let (mut head, body) = answer.into_parts();
    let Ok(data) = axum::body::to_bytes(body, usize::MAX).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    if data.len() < LEAST_PACKED {
        return Response::from_parts(head, Body::from(data));
    }
    let mut packer = GzEncoder::new(Vec::new(), Compression::default());
    let packed = packer.write_all(&data).and_then(|()| packer.finish()).unwrap_or_default();
    head.headers.remove(header::CONTENT_LENGTH);
    head.headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    head.headers.insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
    Response::from_parts(head, Body::from(packed))
}

/// Gives each request to the service. `own` is where the server is.
fn app<S: Service>(service: Arc<S>, own: String) -> axum::Router {
    let handle = move |request: Request| {
        let (service, own) = (service.clone(), own.clone());
        async move {
            let accepts = text(request.headers(), header::ACCEPT_ENCODING).unwrap_or_default().contains("gzip");
            let call = Call::new(&request, &own);
            let line = format!("{} {}", request.method(), request.uri());
            let answer = service.answer(call, request.into_body()).await;
            let answer = answer.unwrap_or_else(IntoResponse::into_response);
            pyext::log::REQUESTS.info(&format!("\"{line}\" {}", answer.status().as_u16()));
            pack(accepts, answer).await
        }
    };
    axum::Router::new().fallback(handle)
}

/// Answers requests until `end` is there.
pub async fn serve<S: Service>(
    listener: tokio::net::TcpListener,
    service: Arc<S>,
    end: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let app = app(service, listener.local_addr()?.to_string());
    let app = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app).with_graceful_shutdown(end).await
}

/// The same for programs on this computer.
#[cfg(unix)]
pub async fn serve_near<S: Service>(
    listener: tokio::net::UnixListener,
    service: Arc<S>,
    end: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let app = app(service, "mineru".into()).into_make_service();
    axum::serve(listener, app).with_graceful_shutdown(end).await
}

/// Parts of a file by a `Range` header: from the first byte up to the one
/// after the last.
type Parts = Vec<(u64, u64)>;

/// Which parts are asked for. Empty for the whole file.
fn read_range(asked: &str, size: u64) -> std::result::Result<Parts, Response> {
    let bad = |why: &'static str| (StatusCode::BAD_REQUEST, why).into_response();
    let (unit, parts) = asked.split_once('=').ok_or_else(|| bad("Malformed range header."))?;
    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return Err(bad("Only support bytes range"));
    }
    if parts.split(',').count() > 100 {
        return Ok(Vec::new());
    }
    let read = |part: &str| {
        let (start, end) = part.split_once('-').map(|(start, end)| (start.trim(), end.trim()))?;
        let end_given = (!end.is_empty()).then(|| end.parse::<u64>()).transpose().ok()?;
        if start.is_empty() {
            return Some((size.saturating_sub(end_given?), size));
        }
        let end = end_given.filter(|end| *end < size).map_or(size, |end| end + 1);
        Some((start.parse().ok()?, end))
    };
    let mut found: Parts = parts.split(',').filter_map(read).collect();
    if found.is_empty() {
        return Err(bad("Range header: range must be requested"));
    }
    if found.iter().any(|(start, _)| *start >= size) {
        let range = format!("bytes */{size}");
        return Err((StatusCode::RANGE_NOT_SATISFIABLE, [(header::CONTENT_RANGE, range)], "").into_response());
    }
    if found.iter().any(|(start, end)| start >= end) {
        return Err(bad("Range header: start must be less than end"));
    }
    if found.len() > 1 {
        found.sort_unstable();
        found.dedup_by(|next, last| {
            let touches = next.0 <= last.1;
            if touches {
                last.1 = last.1.max(next.1);
            }
            touches
        });
    }
    Ok(found)
}

/// Something to send: text, or a part of the file.
enum Piece {
    Text(String),
    File(u64, u64),
}

/// Sends the pieces one after another, with little in memory.
fn stream(mut file: File, keeps: Box<dyn std::any::Any + Send>, pieces: Vec<Piece>) -> Body {
    let (send, receive) = tokio::sync::mpsc::channel::<io::Result<Bytes>>(2);
    tokio::task::spawn_blocking(move || {
        // It cannot be deleted while it is sent.
        let _keeps = keeps;
        let mut write = |piece| -> io::Result<()> {
            let gone = |_| io::Error::from(io::ErrorKind::BrokenPipe);
            match piece {
                Piece::Text(text) => send.blocking_send(Ok(text.into())).map_err(gone),
                Piece::File(start, end) => {
                    file.seek(SeekFrom::Start(start))?;
                    let mut left = end - start;
                    while left > 0 {
                        let mut data = vec![0; left.min(1 << 18) as usize];
                        file.read_exact(&mut data)?;
                        left -= data.len() as u64;
                        send.blocking_send(Ok(data.into())).map_err(gone)?;
                    }
                    Ok(())
                }
            }
        };
        let result = pieces.into_iter().try_for_each(&mut write);
        if let Err(e) = result {
            let _ = send.blocking_send(Err(e));
        }
    });
    Body::new(Received(receive))
}

struct Received(tokio::sync::mpsc::Receiver<io::Result<Bytes>>);

impl axum::body::HttpBody for Received {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context,
    ) -> std::task::Poll<Option<io::Result<http_body::Frame<Bytes>>>> {
        self.0.poll_recv(context).map(|item| item.map(|data| data.map(http_body::Frame::data)))
    }
}

/// `Sun, 06 Nov 1994 08:49:37 GMT`
fn http_date(seconds: i64) -> String {
    let (year, month, day) = pyext::date::civil_from_days(seconds.div_euclid(86400));
    let time = seconds.rem_euclid(86400);
    let weekday = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][seconds.div_euclid(86400).rem_euclid(7) as usize];
    let names = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let name = names[month as usize - 1];
    format!("{weekday}, {day:02} {name} {year:04} {:02}:{:02}:{:02} GMT", time / 3600, time / 60 % 60, time % 60)
}

/// A file to send.
pub struct Sent {
    /// What the caller may call it.
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    /// Another one if the content is another one.
    pub tag: String,
    /// Dropped when the file is no longer needed.
    pub keeps: Box<dyn std::any::Any + Send>,
}

/// Sends a result, or the parts of it that are asked for.
pub fn download(sent: Sent, headers: &HeaderMap) -> Result<Response> {
    let file = File::open(&sent.path)?;
    let (_, extension) = mineru::input::split_name(sent.name.as_ref());
    let kind = match extension.to_lowercase().as_str() {
        "zip" => "application/zip",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "html" => "text/html; charset=utf-8",
        _ => "application/octet-stream",
    };
    let quoted = pyext::quote(sent.name.as_bytes());
    let place =
        if quoted == sent.name { format!("filename=\"{quoted}\"") } else { format!("filename*=utf-8''{quoted}") };
    let changed = file.metadata()?.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let changed = http_date(changed as i64);
    let tag = format!("\"{}\"", sent.tag);
    let size = sent.bytes;
    let is_same = text(headers, header::IF_RANGE).is_none_or(|known| known == changed || known == tag);
    let parts = match text(headers, header::RANGE).filter(|_| is_same) {
        Some(asked) => match read_range(asked, size) {
            Ok(parts) => parts,
            Err(answer) => return Ok(answer),
        },
        None => Vec::new(),
    };
    let mut head: Vec<(HeaderName, String)> = vec![
        (header::ACCEPT_RANGES, "bytes".into()),
        (header::CONTENT_DISPOSITION, format!("attachment; {place}")),
        (header::LAST_MODIFIED, changed),
        (header::ETAG, tag),
    ];
    let (status, kind, length, pieces) = match parts[..] {
        [] => (StatusCode::OK, kind.into(), size, vec![Piece::File(0, size)]),
        [(start, end)] => {
            head.push((header::CONTENT_RANGE, format!("bytes {start}-{}/{size}", end - 1)));
            (StatusCode::PARTIAL_CONTENT, kind.into(), end - start, vec![Piece::File(start, end)])
        }
        _ => {
            let border = crate::time::token(13);
            let mut pieces = Vec::new();
            for (start, end) in parts {
                let range = format!("Content-Range: bytes {start}-{}/{size}", end - 1);
                pieces.push(Piece::Text(format!("--{border}\r\nContent-Type: {kind}\r\n{range}\r\n\r\n")));
                pieces.push(Piece::File(start, end));
                pieces.push(Piece::Text("\r\n".into()));
            }
            pieces.push(Piece::Text(format!("--{border}--")));
            let length = |piece: &Piece| match piece {
                Piece::Text(text) => text.len() as u64,
                Piece::File(start, end) => end - start,
            };
            let total = pieces.iter().map(length).sum();
            (StatusCode::PARTIAL_CONTENT, format!("multipart/byteranges; boundary={border}"), total, pieces)
        }
    };
    head.push((header::CONTENT_TYPE, kind));
    head.push((header::CONTENT_LENGTH, length.to_string()));
    let mut answer = (status, stream(file, sent.keeps, pieces)).into_response();
    for (name, value) in head {
        answer.headers_mut().insert(name, HeaderValue::from_str(&value).map_err(Problem::internal)?);
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        let parts = |asked| read_range(asked, 10).ok();
        assert_eq!(parts("bytes=0-3"), Some(vec![(0, 4)]));
        assert_eq!(parts("bytes=-3"), Some(vec![(7, 10)]));
        assert_eq!(parts("bytes=8-99, x, 0-1,1-4"), Some(vec![(0, 5), (8, 10)]));
        for asked in ["bytes=10-", "bytes=4-2", "bytes=", "lines=1-2", "bytes"] {
            assert_eq!(parts(asked), None, "{asked}");
        }
    }

    #[test]
    fn keys() {
        assert!(is_same("abc", "abc") && is_same("", ""));
        assert!(!is_same("abd", "abc") && !is_same("ab", "abc") && !is_same("abcd", "abc") && !is_same("", "abc"));
    }

    #[test]
    fn dates() {
        assert_eq!(http_date(784111777), "Sun, 06 Nov 1994 08:49:37 GMT");
    }
}
