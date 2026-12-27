//! Arrays as text, for messages; not NumPy's layout of long arrays.

use crate::array::Array;
use crate::dtype::{Dt, Elem, N};
use crate::scalar::float_text;
use crate::typed;
use py::R;

fn items(a: &Array) -> Vec<String> {
    typed!(a.dt, X => a.get::<X>().iter().map(|v| match v.val() {
        N::F(f) => {
            let t = float_text(f, a.dt);
            t.strip_suffix(".0").map(|t| format!("{t}.")).unwrap_or(t)
        }
        N::B(b) => if b { "True" } else { "False" }.into(),
        N::I(i) => i.to_string(),
        N::U(u) => u.to_string(),
    }).collect())
}

fn level(a: &Array, all: &[String], d: usize, separator: &str, indent: usize) -> String {
    if d == a.ndim() {
        return all[0].clone();
    }
    let step = all.len() / a.shape[d].max(1);
    let parts: Vec<String> =
        (0..a.shape[d]).map(|i| level(a, &all[i * step..(i + 1) * step], d + 1, separator, indent)).collect();
    let between = if d + 1 == a.ndim() {
        format!("{separator} ")
    } else {
        format!("{separator}{}{}", "\n".repeat(a.ndim() - d - 1), " ".repeat(indent + d + 1))
    };
    format!("[{}]", parts.join(&between))
}

fn aligned(a: &Array) -> Vec<String> {
    let mut all = items(a);
    let float = a.dt.is_float();
    // Points stand below each other.
    let left = |t: &str| t.find('.').unwrap_or(t.len());
    let before = all.iter().map(|t| left(t)).max().unwrap_or(0);
    let after = all.iter().map(|t| t.len() - left(t)).max().unwrap_or(0);
    for t in &mut all {
        if float {
            *t = format!("{}{}{}", " ".repeat(before - left(t)), t, " ".repeat(after + left(t) - t.len()));
        } else {
            *t = format!("{}{}", " ".repeat(before - t.len()), t);
        }
    }
    all
}

pub fn repr(a: &Array) -> R<String> {
    let kind =
        if matches!(a.dt, Dt::F64 | Dt::I64 | Dt::Bool) { String::new() } else { format!(", dtype={}", a.dt.name()) };
    if a.size() == 0 {
        let shape = if a.ndim() == 1 {
            String::new()
        } else {
            format!(", shape={}", crate::array::shape_str(&a.shape).replace(',', ", ").replace(", )", ",)"))
        };
        return Ok(format!(
            "array([]{shape}{})",
            if a.dt == Dt::F64 { String::new() } else { format!(", dtype={}", a.dt.name()) }
        ));
    }
    Ok(format!("array({}{kind})", level(a, &aligned(a), 0, ",", 6)))
}

pub fn text(a: &Array) -> R<String> {
    if a.size() == 0 {
        return Ok("[]".into());
    }
    if a.ndim() == 0 {
        return py::str(&a.first().plain()).map(|s| s.to_string());
    }
    Ok(level(a, &aligned(a), 0, "", 0))
}
