//! `time`

use crate::*;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn clock(id: libc::clockid_t) -> (i64, i64) {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(id, &mut t) };
    (t.tv_sec, t.tv_nsec)
}

fn seconds(id: libc::clockid_t) -> R {
    let (s, n) = clock(id);
    Ok(Val::Float(s as f64 + n as f64 * 1e-9))
}

pub fn now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

pub fn time(_: Args) -> R {
    Ok(now().as_secs_f64().into())
}
pub fn time_ns(_: Args) -> R {
    Ok((now().as_nanos() as i64).into())
}
pub fn monotonic(_: Args) -> R {
    seconds(libc::CLOCK_MONOTONIC)
}
pub fn monotonic_ns(_: Args) -> R {
    let (s, n) = clock(libc::CLOCK_MONOTONIC);
    Ok((s * 1_000_000_000 + n).into())
}
pub fn perf_counter(_: Args) -> R {
    seconds(libc::CLOCK_MONOTONIC)
}
pub fn process_time(_: Args) -> R {
    seconds(libc::CLOCK_PROCESS_CPUTIME_ID)
}
pub fn thread_time(_: Args) -> R {
    seconds(libc::CLOCK_THREAD_CPUTIME_ID)
}
pub fn sleep(args: Args) -> R {
    let s = builtins::to_f64(&args.pos[0])?;
    if s < 0.0 {
        return raise(T::ValueError, "sleep length must be non-negative");
    }
    let end = Instant::now() + Duration::from_secs_f64(s);
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        std::thread::sleep(left);
    }
    Ok(Val::None)
}

fn fields(t: &libc::tm) -> [i64; 9] {
    [
        t.tm_year as i64 + 1900,
        t.tm_mon as i64 + 1,
        t.tm_mday as i64,
        t.tm_hour as i64,
        t.tm_min as i64,
        t.tm_sec as i64,
        (t.tm_wday as i64 + 6) % 7,
        t.tm_yday as i64 + 1,
        t.tm_isdst as i64,
    ]
}

/// `struct_time`, a tuple whose items have names.
fn shown(t: &libc::tm) -> R {
    let names = ["tm_year", "tm_mon", "tm_mday", "tm_hour", "tm_min", "tm_sec", "tm_wday", "tm_yday", "tm_isdst"];
    let zone = unsafe { std::ffi::CStr::from_ptr(t.tm_zone) }.to_string_lossy().into_owned();
    thread_local! {
        static CLASS: std::cell::OnceCell<Val> = const { std::cell::OnceCell::new() };
    }
    let class = match CLASS.with(|c| c.get().cloned()) {
        Some(c) => c,
        None => {
            let c = collections::namedtuple(Args::from([
                Val::str("struct_time"),
                Val::list(names.map(Val::str).to_vec()),
            ]))?;
            CLASS.with(|x| x.set(c.clone())).ok();
            c
        }
    };
    let v = call(&class, Args::from(fields(t).map(Val::Int).to_vec()))?;
    if let Val::Obj(o) = &v {
        o.set(S::tm_zone, Val::str(zone));
        o.set(S::tm_gmtoff, t.tm_gmtoff.into());
    }
    Ok(v)
}

fn moment(args: &Args) -> R<i64> {
    match args.pos.first() {
        Some(v) if !v.is_none() => Ok(builtins::to_f64(v)?.floor() as i64),
        _ => Ok(now().as_secs() as i64),
    }
}

pub fn localtime(args: Args) -> R {
    let (t, mut out) = (moment(&args)?, unsafe { std::mem::zeroed() });
    unsafe { libc::localtime_r(&t, &mut out) };
    shown(&out)
}
pub fn gmtime(args: Args) -> R {
    let (t, mut out) = (moment(&args)?, unsafe { std::mem::zeroed() });
    unsafe { libc::gmtime_r(&t, &mut out) };
    shown(&out)
}

fn tm_of(v: &Val) -> R<libc::tm> {
    let v = to_vec(v)?;
    let at = |i: usize| -> R<i32> { Ok(index_of(&v[i])? as i32) };
    let mut t: libc::tm = unsafe { std::mem::zeroed() };
    (t.tm_year, t.tm_mon, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec) =
        (at(0)? - 1900, at(1)? - 1, at(2)?, at(3)?, at(4)?, at(5)?);
    (t.tm_wday, t.tm_yday, t.tm_isdst) = ((at(6)? + 1) % 7, at(7)? - 1, at(8)?);
    Ok(t)
}

pub fn mktime(args: Args) -> R {
    let mut t = tm_of(&args.pos[0])?;
    t.tm_wday = -1;
    let r = unsafe { libc::mktime(&mut t) };
    if r == -1 && t.tm_wday == -1 {
        return raise(T::OverflowError, "mktime argument out of range");
    }
    Ok((r as f64).into())
}

pub fn strftime(args: Args) -> R {
    let format = str(&args.pos[0])?;
    let t = match args.pos.get(1) {
        Some(v) => tm_of(v)?,
        None => {
            let (now, mut out) = (now().as_secs() as i64, unsafe { std::mem::zeroed() });
            unsafe { libc::localtime_r(&now, &mut out) };
            out
        }
    };
    if format.is_empty() {
        return Ok(Val::str(""));
    }
    // A sentinel tells an empty result from a full buffer.
    let Ok(f) = std::ffi::CString::new(format!("{format}.")) else {
        return raise(T::ValueError, "embedded null character");
    };
    let mut out = vec![0u8; 256 + format.len() * 32];
    let n = unsafe { libc::strftime(out.as_mut_ptr().cast(), out.len(), f.as_ptr(), &t) };
    out.truncate(n.saturating_sub(1));
    Ok(Val::str(String::from_utf8_lossy(&out).into_owned()))
}

pub fn ctime(args: Args) -> R {
    strftime(Args::from([Val::str("%a %b %e %H:%M:%S %Y"), localtime(args)?]))
}

fn others(name: Sym) -> Option<Val> {
    let (mut t, now): (libc::tm, i64) = (unsafe { std::mem::zeroed() }, now().as_secs() as i64);
    unsafe { libc::localtime_r(&now, &mut t) };
    let zone = Val::str(unsafe { std::ffi::CStr::from_ptr(t.tm_zone) }.to_string_lossy().into_owned());
    match &*name.name() {
        "timezone" | "altzone" => Some((-t.tm_gmtoff).into()),
        "daylight" => Some(0.into()),
        "tzname" => Some(Val::tuple([zone.clone(), zone])),
        "struct_time" => Some(tval(T::Tuple)),
        _ => None,
    }
}

native_module!("time"; time, time_ns, monotonic, monotonic_ns, perf_counter, process_time, thread_time, sleep, localtime, gmtime, mktime, strftime, ctime => others);

pub mod calendar {
    use super::*;

    fn leap(y: i64) -> bool {
        y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
    }

    /// Days from 1970-01-01 of a date.
    fn days(y: i64, m: i64, d: i64) -> i64 {
        let y = if m <= 2 { y - 1 } else { y };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    }

    pub fn isleap(args: Args) -> R {
        Ok(Val::Bool(leap(index_of(&args.pos[0])?)))
    }

    /// The day of the week is a plain number here, not a `calendar.Day`.
    pub fn monthrange(args: Args) -> R {
        let (y, m) = (index_of(&args.pos[0])?, index_of(&args.pos[1])?);
        if !(1..=12).contains(&m) {
            return raise(T::ValueError, format!("bad month number {m}; must be 1-12"));
        }
        let n = [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1];
        let day = (days(y, m, 1) + 3).rem_euclid(7);
        Ok(Val::tuple([day.into(), Val::Int(n)]))
    }

    pub fn timegm(args: Args) -> R {
        let t = to_vec(&args.pos[0])?;
        let at = |i: usize| index_of(&t[i]);
        Ok((((days(at(0)?, at(1)?, 1) + at(2)? - 1) * 24 + at(3)?) * 60 + at(4)?)
            .checked_mul(60)
            .unwrap_or(0)
            .saturating_add(at(5)?)
            .into())
    }

    native_module!("calendar"; isleap, monthrange, timegm);
}
