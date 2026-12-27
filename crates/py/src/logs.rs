//! `loguru` and `logging`: lines on the standard error.
//!
//! A line has the time, the level and the message. It does not have the place in
//! the Python source from which it comes.

use crate::*;
use std::cell::Cell;
use std::rc::Rc;

const LEVELS: [(&str, i64); 7] =
    [("TRACE", 5), ("DEBUG", 10), ("INFO", 20), ("SUCCESS", 25), ("WARNING", 30), ("ERROR", 40), ("CRITICAL", 50)];

thread_local! {
    static LEAST: Cell<i64> = const { Cell::new(10) };
}

fn number(v: &Val) -> R<i64> {
    match v {
        Val::Str(s) => Ok(LEVELS.iter().find(|(n, _)| n.eq_ignore_ascii_case(s)).map_or(20, |(_, n)| *n)),
        v => index_of(v),
    }
}

/// Lines below this level are not written.
pub fn set_level(level: &str) {
    if let Ok(n) = number(&Val::str(level)) {
        LEAST.with(|l| l.set(n));
    }
}

/// Writes one line if its level is wanted.
pub fn line(level: &str, message: &str) {
    let n = LEVELS.iter().find(|(l, _)| *l == level).map_or(20, |(_, n)| *n);
    if n < LEAST.with(Cell::get) {
        return;
    }
    let shown = time::strftime(Args::from([Val::str("%Y-%m-%d %H:%M:%S")])).ok();
    let shown = shown.and_then(|v| str(&v).ok()).map_or(String::new(), |s| s.to_string());
    let _ =
        io::write_out(2, format!("{shown}.{:03} | {level: <8} | {message}\n", time::now().subsec_millis()).as_bytes());
}

struct Logger {
    /// `logging` puts arguments in with `%`, `loguru` with `format`.
    percent: bool,
}

impl Native for Logger {
    fn class(&self) -> Rc<Class> {
        if self.percent { thread_class!("Logger", "logging") } else { thread_class!("Logger", "loguru._logger") }
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::handlers => Some(Val::list(vec![])),
            S::level => Some(LEAST.with(Cell::get).into()),
            _ => None,
        })
    }
    fn setattr(&self, _: Sym, _: Val) -> R<bool> {
        Ok(true)
    }
    fn methods(&self) -> &'static [&'static str] {
        &[
            "debug",
            "info",
            "warning",
            "error",
            "exception",
            "critical",
            "trace",
            "success",
            "log",
            "bind",
            "opt",
            "remove",
            "add",
            "setLevel",
            "isEnabledFor",
        ]
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let shown = name.name();
        let level = match &*shown {
            "debug" | "info" | "warning" | "error" | "critical" | "trace" | "success" => shown.to_uppercase(),
            "exception" => "ERROR".to_string(),
            "warn" => "WARNING".to_string(),
            "log" => {
                let v = args.pos.remove(0);
                let n = number(&v)?;
                LEVELS.iter().rev().find(|(_, l)| *l <= n).map_or("DEBUG", |(l, _)| *l).to_string()
            }
            "bind" | "opt" | "patch" | "contextualize" => return Ok(Some(this.clone())),
            "remove" => return Ok(Some(Val::None)),
            "add" => {
                if let Some(l) = args.take(S::level) {
                    LEAST.with(|x| Ok::<_, Exc>(x.set(number(&l)?)))?;
                }
                return Ok(Some(1.into()));
            }
            "setLevel" | "addHandler" | "removeHandler" | "addFilter" | "disable" | "enable" | "configure" => {
                return Ok(Some(Val::None));
            }
            "isEnabledFor" => return Ok(Some(Val::Bool(number(&args.pos[0])? >= LEAST.with(Cell::get)))),
            _ => return Ok(None),
        };
        let mut rest = std::mem::take(args);
        if self.percent {
            for n in [S::exc_info, S::extra, S::stacklevel, S::stack_info] {
                rest.take(n);
            }
        }
        if rest.pos.is_empty() {
            return Ok(Some(Val::None));
        }
        let message = rest.pos.remove(0);
        let mut text = str(&message)?;
        if self.percent && !rest.pos.is_empty() {
            text = str(&binary(Op::Mod, &Val::Str(text), &Val::tuple(rest.pos.to_vec()))?)?;
        } else if !self.percent && !(rest.pos.is_empty() && rest.kw.is_empty()) {
            text = str(&call_method(&Val::Str(text), S::format, rest)?)?;
        }
        line(&level, &text);
        Ok(Some(Val::None))
    }
    fn repr(&self) -> R<String> {
        Ok("<logger>".into())
    }
}

fn logger(percent: bool) -> Val {
    Val::native(Logger { percent })
}

pub mod loguru {
    use super::*;
    native_module!("loguru"; ; logger = logger(false));
}

#[allow(non_snake_case)]
pub fn getLogger(_: Args) -> R {
    Ok(logger(true))
}

native_module!("logging"; getLogger; DEBUG = 10.into(), INFO = 20.into(), WARNING = 30.into(), ERROR = 40.into(), CRITICAL = 50.into());
