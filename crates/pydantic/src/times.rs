//! `datetime` from text and numbers, and back to text.

use crate::errors::{Bad, V, bad, bad_with};
use crate::validate::{Exact, State};
use py::*;
use speedate::{Date, DateConfig, DateTime, DateTimeConfig, Time, TimeConfig, TimeConfigBuilder};
use std::rc::Rc;
use strum::EnumMessage;

fn config() -> DateTimeConfig {
    let time_config: TimeConfig = TimeConfigBuilder::new().unix_timestamp_offset(Some(0)).build();
    DateTimeConfig { time_config, ..Default::default() }
}

fn documented(e: speedate::ParseError) -> &'static str {
    e.get_documentation().unwrap_or_default()
}

fn parsing(kind: &str, or_date: &str, error: &str, v: &Val) -> Bad {
    bad_with(kind, format!("Input should be a valid datetime{or_date}, {error}"), vec![("error", error.into())], v)
}

pub fn datetime(v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    let class = pystd::datetime::g__datetime()?;
    if isinstance(v, &class)? {
        return Ok(v.clone());
    }
    let wrong = |e: speedate::ParseError| parsing("datetime_parsing", "", documented(e), v);
    let made = match v.plain() {
        Val::Str(s) if json || !strict => from_bytes(s.as_bytes(), v)?,
        Val::Bytes(b) if !strict => from_bytes(&b, v)?,
        Val::Int(n) if !strict => DateTime::from_timestamp_with_config(n, 0, &config()).map_err(wrong)?,
        n @ (Val::Float(_) | Val::Big(_)) if !strict => match builtins::to_f64(&n) {
            Ok(f) if f.is_nan() => return Err(parsing("datetime_parsing", "", "NaN values not permitted", v)),
            Ok(f) => DateTime::from_float_with_config(f, &config()).map_err(wrong)?,
            Err(_) => return Err(bad("datetime_type", json, v)),
        },
        x => {
            if !strict && isinstance(&x, &pystd::datetime::g__date()?)? {
                let part = |n: Sym| attr(&x, n);
                st.floor(Exact::Lax);
                return Ok(call(&class, Args::from([part(S::year)?, part(S::month)?, part(S::day)?]))?);
            }
            return Err(bad("datetime_type", json, v));
        }
    };
    st.floor(if json { Exact::Strict } else { Exact::Lax });
    Ok(value(&class, &made)?)
}

/// A datetime, or a date at midnight.
fn from_bytes(b: &[u8], v: &Val) -> V<DateTime> {
    if let Ok(d) = DateTime::parse_bytes_with_config(b, &config()) {
        return Ok(d);
    }
    match Date::parse_bytes_with_config(b, &DateConfig::default()) {
        Ok(date) => {
            Ok(DateTime { date, time: Time { hour: 0, minute: 0, second: 0, microsecond: 0, tz_offset: None } })
        }
        Err(e) => Err(parsing("datetime_from_date_parsing", " or date", documented(e), v)),
    }
}

fn value(class: &Val, d: &DateTime) -> R {
    let n = |n: u32| Val::Int(n as i64);
    let t = &d.time;
    let args = Args::from([
        n(d.date.year as u32),
        n(d.date.month as u32),
        n(d.date.day as u32),
        n(t.hour as u32),
        n(t.minute as u32),
        n(t.second as u32),
        n(t.microsecond),
        t.tz_offset.map_or(Ok(Val::None), zone)?,
    ]);
    call(class, args)
}

fn seconds_of(args: &Args) -> i64 {
    match args.pos.first() {
        Some(Val::Obj(o)) => match o.get(S::_seconds) {
            Some(Val::Int(n)) => n,
            _ => 0,
        },
        _ => 0,
    }
}

fn zone_name(args: &Args) -> String {
    let n = seconds_of(args);
    if n == 0 {
        return "UTC".into();
    }
    let (sign, a) = (if n < 0 { '-' } else { '+' }, n.abs());
    let mut out = format!("{sign}{:02}:{:02}", a / 3600, a % 3600 / 60);
    if a % 60 != 0 {
        out.push_str(&format!(":{:02}", a % 60));
    }
    out
}

fn delta(seconds: i64) -> R {
    call(&pystd::datetime::g__timedelta()?, Args::from([Val::Int(0), Val::Int(seconds)]))
}

fn zone_class() -> R<Rc<Class>> {
    thread_local! {
        static CLASS: std::cell::OnceCell<Rc<Class>> = const { std::cell::OnceCell::new() };
    }
    if let Some(c) = CLASS.with(|c| c.get().cloned()) {
        return Ok(c);
    }
    let Val::Class(base) = pystd::datetime::g__tzinfo()? else { return raise(T::TypeError, "tzinfo is a class") };
    let c = Class::native("TzInfo", "pydantic_core._pydantic_core", vec![base]);
    let methods: [(Sym, fn(Args) -> R); 8] = [
        (S::utcoffset, |a| delta(seconds_of(&a))),
        (S::dst, |_| Ok(Val::None)),
        (S::tzname, |a| Ok(zone_name(&a).into())),
        (S::__str__, |a| Ok(zone_name(&a).into())),
        (S::__repr__, |a| Ok(format!("TzInfo({})", seconds_of(&a)).into())),
        (S::__hash__, |a| hash_of(&Val::Int(seconds_of(&a))).map(Val::Int)),
        (S::__deepcopy__, |a| Ok(a.pos[0].clone())),
        (S::__eq__, |a| {
            let own = call_method(&a.pos[0], S::utcoffset, Args::from([Val::None]))?;
            match lookup(&a.pos[1], S::utcoffset)? {
                Some(f) => eq_v(&own, &call1(&f, Val::None)?),
                None => Ok(Val::NotImplemented),
            }
        }),
    ];
    for (name, f) in methods {
        c.set(name, Func::method(&name.name(), f));
    }
    CLASS.with(|k| k.set(c.clone()).ok());
    Ok(c)
}

fn zone(seconds: i32) -> R {
    let o = blank(&zone_class()?, Val::None);
    o.set(S::_seconds, Val::Int(seconds as i64));
    Ok(Val::Obj(o))
}

/// The JSON text of a value of the module `datetime`, if it is one.
pub fn shown(v: &Val) -> R<Option<String>> {
    if &*class_of(v).module != "datetime" {
        return Ok(None);
    }
    let n = |name: Sym| Ok::<_, Exc>(index_of(&attr(v, name)?)? as u32);
    let date = || Ok::<_, Exc>(Date { year: n(S::year)? as u16, month: n(S::month)? as u8, day: n(S::day)? as u8 });
    if isinstance(v, &pystd::datetime::g__datetime()?)? {
        let offset = call_method(v, S::utcoffset, Args::default())?;
        let tz_offset = if offset.is_none() {
            None
        } else {
            Some(builtins::to_f64(&call_method(&offset, S::total_seconds, Args::default())?)? as i32)
        };
        let time = Time {
            hour: n(S::hour)? as u8,
            minute: n(S::minute)? as u8,
            second: n(S::second)? as u8,
            microsecond: n(S::microsecond)?,
            tz_offset,
        };
        return Ok(Some(DateTime { date: date()?, time }.to_string()));
    }
    if isinstance(v, &pystd::datetime::g__date()?)? {
        return Ok(Some(date()?.to_string()));
    }
    raise(T::NotImplementedError, format!("pydantic: {} as JSON is not ported", type_name(v)))
}
