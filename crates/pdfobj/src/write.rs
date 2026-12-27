//! Writes a file with one page and everything the page needs.

use std::collections::BTreeMap;

use crate::{Dict, File, Id, Object, Stream};

/// A one-page file made of `page` and the objects it leads to. `change` may
/// replace objects, for instance to give a font another encoding; it also gets
/// the page itself, with no id.
pub fn write(file: &File, page: &Dict, mut change: impl FnMut(Option<Id>, &mut Object)) -> Vec<u8> {
    let mut page = page.clone();
    page.remove("Parent");
    let mut page = Object::Dict(page);
    change(None, &mut page);
    let mut numbers: BTreeMap<Id, u32> = BTreeMap::new();
    let mut pending = Vec::new();
    // 1 is the catalogue, 2 the page tree, 3 the page.
    let mut renumber = |object: &mut Object, pending: &mut Vec<(Id, u32)>| {
        references(object, &mut |id| {
            let next = numbers.len() as u32 + 4;
            let number = *numbers.entry(*id).or_insert_with(|| {
                pending.push((*id, next));
                next
            });
            *id = (number, 0);
        });
    };
    renumber(&mut page, &mut pending);
    if let Object::Dict(dict) = &mut page {
        dict.set(b"Parent", Object::Ref((2, 0)));
    }
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    let mut put = |out: &mut Vec<u8>, number: u32, object: &Object| {
        offsets.push((number, out.len()));
        out.extend(format!("{number} 0 obj\n").as_bytes());
        serialize(object, out);
        out.extend(b"\nendobj\n");
    };
    let name = |text: &str| Object::Name(text.as_bytes().to_vec());
    let dict = |entries: &[(&str, Object)]| {
        Object::Dict(Dict(entries.iter().map(|(k, v)| (k.as_bytes().to_vec(), v.clone())).collect()))
    };
    put(&mut out, 1, &dict(&[("Type", name("Catalog")), ("Pages", Object::Ref((2, 0)))]));
    let kids = Object::Array(vec![Object::Ref((3, 0))]);
    put(&mut out, 2, &dict(&[("Type", name("Pages")), ("Kids", kids), ("Count", Object::Int(1))]));
    put(&mut out, 3, &page);
    while let Some((id, number)) = pending.pop() {
        let mut object = (*file.object(id)).clone();
        // Links to other pages would pull in the whole file.
        if object.dict().is_some_and(|d| {
            d.raw("Type").is_some_and(|t| t.is_name("Page") || t.is_name("Pages") || t.is_name("Catalog"))
        }) {
            object = Object::Null;
        }
        change(Some(id), &mut object);
        renumber(&mut object, &mut pending);
        put(&mut out, number, &object);
    }
    offsets.sort_unstable();
    let start = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for (_, offset) in &offsets {
        out.extend(format!("{offset:010} 00000 n \n").as_bytes());
    }
    let size = offsets.len() + 1;
    out.extend(format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n").as_bytes());
    out
}

pub(crate) fn references(object: &mut Object, each: &mut impl FnMut(&mut Id)) {
    match object {
        Object::Ref(id) => each(id),
        Object::Array(items) => items.iter_mut().for_each(|item| references(item, each)),
        Object::Dict(dict) | Object::Stream(Stream { dict, .. }) => {
            dict.0.iter_mut().for_each(|(_, item)| references(item, each));
        }
        _ => {}
    }
}

/// Appends an object as it is written in files.
pub fn serialize(object: &Object, out: &mut Vec<u8>) {
    match object {
        Object::Null => out.extend(b"null"),
        Object::Bool(value) => out.extend(value.to_string().as_bytes()),
        Object::Int(value) => out.extend(value.to_string().as_bytes()),
        Object::Real(value) => out.extend(value.to_string().as_bytes()),
        Object::Name(name) => {
            out.push(b'/');
            for &b in name {
                if b.is_ascii_graphic() && !crate::lexer::delimiter(b) && b != b'#' {
                    out.push(b);
                } else {
                    out.extend(format!("#{b:02X}").as_bytes());
                }
            }
        }
        Object::Str(value) => {
            out.push(b'<');
            value.iter().for_each(|b| out.extend(format!("{b:02x}").as_bytes()));
            out.push(b'>');
        }
        Object::Array(items) => {
            out.push(b'[');
            for item in items {
                serialize(item, out);
                out.push(b' ');
            }
            out.push(b']');
        }
        Object::Dict(dict) => serialize_dict(dict, out),
        Object::Stream(stream) => {
            let mut dict = stream.dict.clone();
            dict.set(b"Length", Object::Int(stream.raw.len() as i64));
            serialize_dict(&dict, out);
            out.extend(b"\nstream\n");
            out.extend(&stream.raw);
            out.extend(b"\nendstream");
        }
        Object::Ref(id) => out.extend(format!("{} {} R", id.0, id.1).as_bytes()),
    }
}

fn serialize_dict(dict: &Dict, out: &mut Vec<u8>) {
    out.extend(b"<<");
    for (key, value) in &dict.0 {
        serialize(&Object::Name(key.clone()), out);
        out.push(b' ');
        serialize(value, out);
        out.push(b'\n');
    }
    out.extend(b">>");
}
