//! MinerU's servers.

mod api;
mod docs;
mod download;
pub mod file_parse;
mod files;
mod http;
pub mod library;
mod local;
mod outcome;
mod problem;
mod request;
pub mod router;
mod tasks;
mod time;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{io, thread};

use blocks::document::Tier;
use mineru::models::Models;
use pyext::log::Logger;

use crate::api::{Model, Server};
use crate::files::Files;
use crate::http::Service;
use crate::local::Local;
pub use crate::local::Settings;
use crate::tasks::Tasks;

pub use blocks::document::VERSION;
/// How often expired files are deleted, in seconds.
const SCAN_SECONDS: u64 = 300;
/// How long conversions may take to stop at the end.
const END: Duration = Duration::from_secs(30);

const LOG: Logger = Logger("mineru.server");

/// How a server is reached, and what it keeps.
pub struct Place {
    pub host: String,
    pub port: u16,
    /// Where files are kept. `None` for a new folder that is deleted at the
    /// end.
    pub folder: Option<PathBuf>,
    /// The seconds for which results are kept; 0 for ever.
    pub retention: u64,
    /// Without it, nothing but the state of the server is told. Empty if there
    /// is none.
    pub key: String,
}

/// Whether the pages that describe the interface are shown.
fn has_docs() -> bool {
    let said = pyext::env::var("MINERU_API_ENABLE_FASTAPI_DOCS");
    said.is_none_or(|said| ["1", "true", "yes", "on"].contains(&said.trim().to_lowercase().as_str()))
}

/// The tiers that a computer with so many processors is good for, and maybe
/// a graphics card.
pub fn usual_tiers(cores: usize, has_card: bool) -> &'static [Tier] {
    match cores {
        _ if has_card => &Tier::ALL,
        12.. => &Tier::ALL[..3],
        4.. => &Tier::ALL[..2],
        _ => &Tier::ALL[..1],
    }
}

/// The variable that lets a server end when its input does, which it then has
/// from whoever started it.
const ENDS_WITH_INPUT: &str = "MINERU_RS_ENDS_WITH_INPUT";

/// Waits until somebody ends the program.
async fn ended() {
    let (send, input) = tokio::sync::oneshot::channel();
    if pyext::env::var(ENDS_WITH_INPUT).is_some() {
        thread::spawn(move || {
            let _ = io::copy(&mut io::stdin(), &mut io::sink());
            let _ = send.send(());
        });
    } else {
        // Never sent.
        std::mem::forget(send);
    }
    tokio::select! {
        _ = input => {}
        () = asked_to_end() => {}
    }
}

/// Waits for a signal.
async fn asked_to_end() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = term.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            return;
        }
    }
    #[cfg(windows)]
    {
        use tokio::signal::windows::{ctrl_break, ctrl_close, ctrl_shutdown};
        if let (Ok(mut stop), Ok(mut close), Ok(mut shutdown)) = (ctrl_break(), ctrl_close(), ctrl_shutdown()) {
            tokio::select! {
                _ = stop.recv() => {}
                _ = close.recv() => {}
                _ = shutdown.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Waits for one more signal. What runs may take long, and who asks again does
/// not want to wait for it.
async fn end_when_asked_again() {
    asked_to_end().await;
    LOG.warning("the server ends without finishing its work");
    end_now(130)
}

/// Ends the program with work unfinished. What it started ends with it.
fn end_now(status: i32) -> ! {
    mineru::apart::finish();
    private::remove_all();
    std::process::exit(status)
}

/// Deletes from time to time what expired.
fn clear_away(tasks: Arc<Tasks>, more: impl Fn() + Send + 'static) {
    thread::spawn(move || {
        let mut seconds = 0;
        loop {
            thread::sleep(Duration::from_secs(1));
            tasks.sweep();
            seconds += 1;
            if seconds % SCAN_SECONDS == 0 {
                tasks.files.clear_expired();
                more();
            }
        }
    });
}

/// Answers requests until the program is ended, which `close` is told. Then
/// `finish` does what is left.
fn answer_all<S: Service>(
    host: &str,
    port: u16,
    service: Arc<S>,
    close: impl FnOnce() + Send + 'static,
    finish: impl FnOnce(),
) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    let result = runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind((host, port)).await?;
        // Port 0 stands for any that is free.
        eprintln!("MinerU listens on http://{}", listener.local_addr()?);
        let (tell, told) = tokio::sync::oneshot::channel();
        let end = async move {
            ended().await;
            LOG.info("the server ends");
            tokio::spawn(end_when_asked_again());
            close();
            let _ = tell.send(());
        };
        // Whoever still reads or sends has some seconds for it.
        let too_long = async {
            let _ = told.await;
            tokio::time::sleep(END).await;
        };
        tokio::select! {
            result = http::serve(listener, service, end) => result,
            () = too_long => end_now(1),
        }
    });
    finish();
    runtime.shutdown_background();
    result
}

/// Runs the parse server.
pub fn run_api(place: &Place, settings: Settings, models: Models, loads_models: bool) -> io::Result<()> {
    let files = Files::open(place.folder.as_deref(), place.retention)?;
    files.clear_expired();
    let local = Local::start(settings, files.clone(), models);
    if loads_models {
        local.load_models();
    }
    let tasks = Tasks::new(files.clone(), Box::new(local.clone()));
    clear_away(tasks.clone(), || {});
    let server = Server {
        tasks: tasks.clone(),
        local: local.clone(),
        key: place.key.trim().into(),
        model: Model { created: time::now() as u64 },
        started: time::stamp(),
        has_docs: has_docs(),
    };
    answer_all(
        &place.host,
        place.port,
        Arc::new(server),
        move || tasks.close(),
        || {
            local.close(END);
            files.close();
        },
    )
}
