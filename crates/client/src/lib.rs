//! Speaks to a parse server, MinerU's own or another one: the port of
//! `parser/api_client.py` and of what it shares with `kit/file_parse/client.py`.

mod api;
mod remote;
mod wire;

pub use api::{Answer, Api, Error, Limits, Send, Step, Uploads, is_near, origin};
pub use remote::{Failure, OFFICIAL, Order, Remote, check_archive};
pub use wire::{Detail, FileState, Link, Parsed, Status, TaskState};
