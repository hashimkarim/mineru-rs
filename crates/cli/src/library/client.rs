//! Asks the server of the library: the port of `doclib/client.py`.

use std::time::Duration;

use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::{Method, Request, header};
use hyper_util::rt::TokioIo;
use library::endpoint::{Address, Endpoint};
use library::fault::{Fault, Result};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

use crate::say::say;

/// Everything on the way to the server, for programs that look for one.
pub struct Client {
    endpoint: Option<Endpoint>,
    token: Option<String>,
    limit: Duration,
    runtime: tokio::runtime::Runtime,
}

pub type Pairs<'a> = &'a [(&'a str, Option<String>)];

fn not_running() -> Fault {
    Fault::new("server_not_running", say!("Local mineru server is not running. Run 'mineru server start'."))
}

/// Why a server gave no answer.
enum Lack {
    /// It is not there.
    Away,
    Fault(Fault),
}

impl From<Fault> for Lack {
    fn from(fault: Fault) -> Self {
        Self::Fault(fault)
    }
}

/// An error of the program itself.
pub fn own(cause: impl std::fmt::Display) -> Fault {
    Fault::new("cli_internal_error", cause.to_string())
}

/// What the server said, or its error.
fn read(status: u16, body: &[u8]) -> Result<Value> {
    let failed = || own(format!("Client error '{status}' for the request"));
    let Ok(answer) = serde_json::from_slice::<Value>(body) else {
        let fault = Fault::internal(format!("Invalid server response: HTTP {status}"));
        return Err(if status < 400 { fault } else { failed() });
    };
    if let Some(Value::Object(error)) = answer.get("error") {
        let text = |name: &str| error.get(name).and_then(Value::as_str);
        let fault = Fault::new(text("code").unwrap_or("internal_error"), text("message").unwrap_or_default());
        return Err(text("param").into_iter().fold(fault, |fault, param| fault.at(param)));
    }
    if let Some(detail) = answer.get("detail").filter(|_| status >= 400) {
        return Err(own(format!("HTTP {status}: {detail}")));
    }
    if status >= 400 { Err(failed()) } else { Ok(answer) }
}

impl Client {
    pub fn new(seconds: u64) -> Result<Self> {
        let config = config::Loaded::load().map_err(own)?.config.doclib;
        let mut endpoint = Endpoint::read(&config::expand(&config.endpoint_path));
        if let Some(endpoint) = &mut endpoint {
            endpoint.transports.sort_by_key(|address| matches!(address, Address::Tcp { .. }));
        }
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(own)?;
        Ok(Self { endpoint, token: config.auth.token, limit: Duration::from_secs(seconds), runtime })
    }

    async fn exchange<S>(&self, stream: S, host: &str, method: &Method, path: &str, body: &[u8]) -> Result<Value>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let (mut sender, connection) =
            hyper::client::conn::http1::handshake(TokioIo::new(stream)).await.map_err(own)?;
        tokio::spawn(connection);
        let mut request = Request::builder().method(method).uri(path).header(header::HOST, host);
        let token = self.token.as_deref().unwrap_or_default();
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        if !body.is_empty() {
            request = request.header(header::CONTENT_TYPE, "application/json");
        }
        let request = request.body(Full::new(Bytes::copy_from_slice(body))).map_err(own)?;
        let answer = sender.send_request(request).await.map_err(own)?;
        let status = answer.status().as_u16();
        let body = answer.into_body().collect().await.map_err(own)?.to_bytes();
        read(status, &body)
    }

    async fn ask_at(
        &self,
        address: &Address,
        method: &Method,
        path: &str,
        body: &[u8],
    ) -> std::result::Result<Value, Lack> {
        match address {
            #[cfg(unix)]
            Address::Uds { path: file } => {
                let stream = tokio::net::UnixStream::connect(file).await.map_err(|_| Lack::Away)?;
                Ok(self.exchange(stream, "mineru", method, path, body).await?)
            }
            #[cfg(not(unix))]
            Address::Uds { .. } => Err(Lack::Away),
            Address::Tcp { base_url } => {
                let base = url::Url::parse(base_url).map_err(own)?;
                let host = base.host_str().unwrap_or_default().trim_matches(['[', ']']);
                let port = base.port_or_known_default().unwrap_or(80);
                let stream = TcpStream::connect((host, port)).await.map_err(|_| Lack::Away)?;
                Ok(self.exchange(stream, base.authority(), method, path, body).await?)
            }
        }
    }

    async fn ask(&self, method: Method, path: &str, body: &[u8]) -> Result<Value> {
        let endpoint = self.endpoint.as_ref().ok_or_else(not_running)?;
        if endpoint.transports.is_empty() {
            return Err(not_running());
        }
        if !endpoint.is_current() {
            let message = "This Doclib server predates token authentication. \
                           Stop it with the previous CLI and start the updated server.";
            return Err(Fault::new("doclib_upgrade_required", message));
        }
        if self.token.is_none() {
            let message = "Doclib token is missing. Start the updated server to generate doclib.auth.token.";
            return Err(Fault::new("invalid_doclib_token", message));
        }
        let mut is_other = false;
        for address in &endpoint.transports {
            // The file may be older than the server that answers there.
            let status = match self.ask_at(address, &Method::GET, "/api/v1/server/status", b"").await {
                Ok(status) => status,
                Err(Lack::Away) => continue,
                Err(Lack::Fault(fault)) => return Err(fault),
            };
            if status["server_id"].as_str() != endpoint.server_id.as_deref() {
                is_other = true;
                continue;
            }
            if method == Method::GET && path == "/api/v1/server/status" {
                return Ok(status);
            }
            match self.ask_at(address, &method, path, body).await {
                Err(Lack::Away) => {}
                Err(Lack::Fault(fault)) => return Err(fault),
                Ok(answer) => return Ok(answer),
            }
        }
        if is_other {
            let message = "The discovered endpoint belongs to a different MinerU server instance. \
                           Restart the local MinerU server to refresh the endpoint file.";
            return Err(Fault::new("server_instance_mismatch", message));
        }
        Err(not_running())
    }

    fn send(&self, method: Method, path: &[&str], query: Pairs, body: Option<&Value>) -> Result<Value> {
        let quoted = |text: &str| -> String { url::form_urlencoded::byte_serialize(text.as_bytes()).collect() };
        let mut address = "/api/v1".to_string();
        for part in path {
            address += "/";
            address += &quoted(part).replace('+', "%20");
        }
        let query: Vec<String> =
            query.iter().filter_map(|(name, value)| Some(format!("{name}={}", quoted(value.as_ref()?)))).collect();
        if !query.is_empty() {
            address = format!("{address}?{}", query.join("&"));
        }
        let body = body.map(ToString::to_string).unwrap_or_default();
        let work = async { tokio::time::timeout(self.limit, self.ask(method, &address, body.as_bytes())).await };
        self.runtime.block_on(work).unwrap_or_else(|_| Err(own("timed out")))
    }

    pub fn get(&self, path: &[&str], query: Pairs) -> Result<Value> {
        self.send(Method::GET, path, query, None)
    }

    /// Asks with a list in the body.
    pub fn get_with(&self, path: &[&str], body: &Value) -> Result<Value> {
        self.send(Method::GET, path, &[], Some(body))
    }

    pub fn post(&self, path: &[&str], body: &Value) -> Result<Value> {
        self.send(Method::POST, path, &[], Some(body))
    }

    pub fn put(&self, path: &[&str], body: &Value) -> Result<Value> {
        self.send(Method::PUT, path, &[], Some(body))
    }

    pub fn delete(&self, path: &[&str]) -> Result<Value> {
        self.send(Method::DELETE, path, &[], None)
    }

    pub fn act(&self, path: &[&str]) -> Result<Value> {
        self.post(path, &json!({}))
    }
}
