// Adapted test-only fixture from published antalya-rs 0.1.1 tests/prepared_command.rs.
#![forbid(unsafe_code)]

use antalya_rs::{AntalyaClient, Config, Credentials, Endpoint, Error, ResourceLimits};
use std::{
    io::{self, Read, Write},
    net::TcpListener,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering},
    },
    time::Duration,
};

#[derive(Debug)]
pub(super) enum TestError {
    Client(Error),
    Io(io::Error),
    Transport(antalya_rs::TransportError),
    Receiver(antalya_rs::ReceiverError),
}
impl From<antalya_rs::TransportError> for TestError {
    fn from(e: antalya_rs::TransportError) -> Self {
        Self::Transport(e)
    }
}
impl From<antalya_rs::ReceiverError> for TestError {
    fn from(e: antalya_rs::ReceiverError) -> Self {
        Self::Receiver(e)
    }
}
impl From<Error> for TestError {
    fn from(e: Error) -> Self {
        Self::Client(e)
    }
}
impl From<io::Error> for TestError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl std::fmt::Display for TestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Client(e) => e.fmt(f),
            Self::Io(e) => e.fmt(f),
            Self::Transport(e) => e.fmt(f),
            Self::Receiver(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for TestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Client(e) => e,
            Self::Io(e) => e,
            Self::Transport(e) => e,
            Self::Receiver(e) => e,
        })
    }
}

#[derive(Default)]
pub(super) struct State {
    requests: Mutex<Vec<String>>,
    pub(super) proof: AtomicU8,
    pub(super) block_data: AtomicBool,
    pub(super) block_proof: AtomicBool,
    pub(super) proof_started: AtomicBool,
    pub(super) rows: AtomicU64,
    body: Vec<u8>,
    split: usize,
    stop: AtomicBool,
}
pub(super) struct Server {
    pub(super) endpoint: Endpoint,
    pub(super) state: Arc<State>,
    thread: Option<std::thread::JoinHandle<io::Result<()>>>,
}
impl Server {
    pub(super) fn new(body: Vec<u8>, split: usize, rows: u64) -> Result<Self, TestError> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let endpoint = Endpoint::parse(&format!("http://{}", listener.local_addr()?))?;
        let state = Arc::new(State {
            body,
            split,
            rows: AtomicU64::new(rows),
            proof: AtomicU8::new(1),
            ..State::default()
        });
        let shared = Arc::clone(&state);
        let thread = std::thread::spawn(move || serve(listener, &shared));
        Ok(Self {
            endpoint,
            state,
            thread: Some(thread),
        })
    }
    pub(super) fn client(&self) -> Result<AntalyaClient, Error> {
        AntalyaClient::new(
            Config::new(self.endpoint.clone(), Credentials::bearer("token")?)
                .timeout(Duration::from_secs(5))
                .resources(ResourceLimits {
                    max_active_queries: 1,
                    max_queued_queries: 0,
                    max_control_queries: 1,
                    ..ResourceLimits::default()
                }),
        )
    }
    pub(super) fn requests(&self) -> io::Result<Vec<String>> {
        self.state
            .requests
            .lock()
            .map(|v| v.clone())
            .map_err(|_| io::Error::other("fixture mutex"))
    }
    pub(super) fn finish(mut self) -> io::Result<()> {
        self.state.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| io::Error::other("fixture thread"))??;
        }
        Ok(())
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.state.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
fn serve(listener: TcpListener, state: &State) -> io::Result<()> {
    'accept: while !state.stop.load(Ordering::Acquire) {
        let (mut socket, _) = match listener.accept() {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
            Err(e) => return Err(e),
        };
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        socket.set_write_timeout(Some(Duration::from_secs(1)))?;
        let mut bytes = Vec::new();
        let mut chunk = [0; 4096];
        loop {
            let n = socket.read(&mut chunk)?;
            if n == 0 {
                if bytes.is_empty() {
                    continue 'accept;
                }
                return Err(io::Error::other("incomplete fixture request"));
            }
            if bytes.len() + n > 65536 {
                return Err(io::Error::other("fixture request limit"));
            }
            bytes.extend_from_slice(&chunk[..n]);
            if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&bytes[..end]);
                let size = headers
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<u16>())
                    })
                    .transpose()
                    .map_err(io::Error::other)?
                    .unwrap_or(0);
                if bytes.len() >= end + 4 + usize::from(size) {
                    break;
                }
            }
        }
        let request = String::from_utf8(bytes).map_err(io::Error::other)?;
        let data = request.contains("AS representative_row");
        let proof = request.contains("system.query_log");
        let response = if request.contains("currentUser() AS principal") {
            br#"{"data":[{"principal":"fixture"}]}"#.to_vec()
        } else if proof {
            state.proof_started.store(true, Ordering::Release);
            let (starts, finishes, errors, cancelled) = match state.proof.load(Ordering::Acquire) {
                1 => (1, 1, 0, 0),
                2 => (1, 0, 1, 0),
                3 => (1, 0, 1, 1),
                _ => (2, 1, 0, 0),
            };
            let rows = state.rows.load(Ordering::Acquire);
            format!(r#"{{"data":[{{"starts":{starts},"finishes":{finishes},"errors":{errors},"cancelled":{cancelled},"read_rows":{rows},"read_bytes":0,"result_rows":{rows}}}]}}"#).into_bytes()
        } else if request.contains("KILL QUERY") {
            br#"{"data":[{"kill_status":"finished"}]}"#.to_vec()
        } else if data {
            state.body.clone()
        } else {
            Vec::new()
        };
        {
            let mut requests = state
                .requests
                .lock()
                .map_err(|_| io::Error::other("fixture mutex"))?;
            if requests.len() >= 64 {
                return Err(io::Error::other("fixture request count limit"));
            }
            requests.push(request);
        }
        while proof
            && state.block_proof.load(Ordering::Acquire)
            && !state.stop.load(Ordering::Acquire)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        // A cancelled client may already have closed its response stream.
        if write!(
            socket,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            response.len()
        )
        .is_err()
        {
            continue;
        }
        let split = if data {
            state.split.min(response.len())
        } else {
            0
        };
        if split != 0 {
            if socket.write_all(&response[..split]).is_err() {
                continue;
            }
            let _ = socket.flush();
        }
        while data
            && state.block_data.load(Ordering::Acquire)
            && !state.stop.load(Ordering::Acquire)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = socket.write_all(&response[split..]);
    }
    Ok(())
}
