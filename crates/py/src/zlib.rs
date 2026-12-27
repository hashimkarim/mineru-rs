//! `zlib`, through the same library that CPython uses.

use crate::*;

pub fn crc32(args: Args) -> R {
    let Some(data) = buffer(&args.pos[0]) else { return raise(T::TypeError, "a bytes-like object is required") };
    let mut h = crc32fast::Hasher::new_with_initial(args.pos.get(1).map_or(Ok(0), index_of)? as u32);
    h.update(&data);
    Ok(h.finalize().into())
}
