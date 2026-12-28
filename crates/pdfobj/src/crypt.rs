//! The standard security handler, for files that open without a password.

use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit, block_padding::NoPadding};
use md5::{Digest, Md5};
use sha2::{Sha256, Sha384, Sha512};

use crate::{Dict, Id, Object};

const PADDING: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08, 0x2E, 0x2E, 0x00,
    0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

#[derive(Clone, Copy, PartialEq)]
enum Method {
    None,
    Rc4,
    Aes128,
    Aes256,
}

pub struct Crypt {
    /// None if the file needs a password.
    key: Option<Vec<u8>>,
    /// How much of the key belongs to that of an object.
    length: usize,
    strings: Method,
    streams: Method,
}

fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut state: Vec<u8> = (0..=255).collect();
    let mut j = 0usize;
    for i in 0..256 {
        j = (j + usize::from(state[i]) + usize::from(key[i % key.len()])) & 255;
        state.swap(i, j);
    }
    let (mut i, mut j) = (0usize, 0usize);
    data.iter()
        .map(|b| {
            i = (i + 1) & 255;
            j = (j + usize::from(state[i])) & 255;
            state.swap(i, j);
            b ^ state[(usize::from(state[i]) + usize::from(state[j])) & 255]
        })
        .collect()
}

/// Data whose padding is wrong is shortened by its last byte all the same.
fn aes(key: &[u8], data: &[u8]) -> Vec<u8> {
    let Some((iv, body)) = data.split_at_checked(16).filter(|(_, body)| !body.is_empty()) else { return Vec::new() };
    let mut body = body.to_vec();
    if !body.len().is_multiple_of(16) {
        let missing = 16 - body.len() % 16;
        body.resize(body.len() + missing, missing as u8);
    }
    let plain = if key.len() == 16 {
        cbc::Decryptor::<aes::Aes128>::new_from_slices(key, iv).map(|c| c.decrypt_padded_vec_mut::<NoPadding>(&body))
    } else {
        cbc::Decryptor::<aes::Aes256>::new_from_slices(key, iv).map(|c| c.decrypt_padded_vec_mut::<NoPadding>(&body))
    };
    let mut plain = plain.ok().and_then(Result::ok).unwrap_or_default();
    let last = plain.last().copied().map_or(0, usize::from);
    // `data[:-0]` is empty
    plain.truncate(if last == 0 { 0 } else { plain.len().saturating_sub(last) });
    plain
}

/// The hash of revision 6.
fn hash6(input: &[u8], salt: &[u8]) -> Vec<u8> {
    let mut key = Sha256::digest([input, salt].concat()).to_vec();
    let mut round = 0;
    loop {
        let block = [input, &key[..]].concat().repeat(64);
        let sealed = cbc::Encryptor::<aes::Aes128>::new_from_slices(&key[..16], &key[16..32])
            .map(|c| c.encrypt_padded_vec_mut::<NoPadding>(&block))
            .unwrap_or_default();
        let kind = sealed[..16].iter().map(|b| u32::from(*b)).sum::<u32>() % 3;
        key = match kind {
            0 => Sha256::digest(&sealed).to_vec(),
            1 => Sha384::digest(&sealed).to_vec(),
            _ => Sha512::digest(&sealed).to_vec(),
        };
        round += 1;
        if round >= 64 && usize::from(*sealed.last().unwrap_or(&0)) <= round - 32 {
            break;
        }
    }
    key.truncate(32);
    key
}

impl Crypt {
    /// `None` for what no reader knows; no key if the file needs a password.
    pub fn new(dict: &Dict, id: &[u8], get: impl Fn(&Dict, &str) -> Option<Object>) -> Option<Self> {
        let is_known = |version: i64| (1..=5).contains(&version);
        if !dict.raw("Filter")?.is_name("Standard") || dict.has("SubFilter") {
            return None;
        }
        let version = dict.raw("V").and_then(Object::int).filter(|version| is_known(*version))?;
        // null is as good as nothing
        let get = |dict: &Dict, key: &str| get(dict, key).filter(|value| *value != Object::Null);
        let int = |dict: &Dict, key: &str, default: Option<i64>| match get(dict, key) {
            None => default,
            Some(value) => value.number().map(|value| value as i64),
        };
        let text = |key: &str| match get(dict, key) {
            None => Some(None),
            Some(Object::Str(value)) => Some(Some(value)),
            Some(_) => None,
        };
        let filters = match get(dict, "CF") {
            Some(filters) if version >= 4 => filters.dict()?.clone(),
            _ => Dict::default(),
        };
        // the filter of a kind, and what its name stands for
        let filter = |key: &str, default: Option<Object>| {
            let Some(name) = get(dict, key).or(default) else { return Some((Method::None, None)) };
            let name = name.name()?;
            if name == b"Identity" {
                return Some((Method::None, None));
            }
            let filter = get(&filters, std::str::from_utf8(name).ok()?)?.dict()?.clone();
            let method = match get(&filter, "CFM")?.name()? {
                b"V2" => Method::Rc4,
                b"AESV2" => Method::Aes128,
                b"AESV3" => Method::Aes256,
                b"Identity" => Method::None,
                _ => return None,
            };
            Some((method, Some(filter)))
        };
        let (mut strings, mut streams, mut stream_filter) = (Method::Rc4, Method::Rc4, None);
        if version >= 4 {
            (streams, stream_filter) = filter("StmF", None)?;
            strings = filter("StrF", None)?.0;
            filter("EFF", get(dict, "StmF"))?;
        }
        let (revision, permissions) = (int(dict, "R", None)?, int(dict, "P", None)? as i32);
        let mut bits = int(dict, "Length", Some(40))?;
        if version == 4
            && streams == Method::Aes128
            && let Some(filter) = stream_filter
        {
            bits = int(&filter, "Length", Some(16))? * 8;
        }
        let (owner, user) = (text("O")??, text("U")??);
        let (_, sealed, _) = (text("OE")?, text("UE")?, text("Perms")?);
        let key = Self::key(
            dict,
            version,
            revision,
            bits,
            permissions,
            id,
            [&owner, &user, &sealed.unwrap_or_default()],
            get,
        );
        let length = if version == 1 { 5 } else { usize::try_from(bits / 8).ok()? };
        Some(Self { key, length, strings, streams })
    }

    /// The key of a file that opens without a password.
    #[allow(clippy::too_many_arguments)]
    fn key(
        dict: &Dict,
        version: i64,
        revision: i64,
        bits: i64,
        permissions: i32,
        id: &[u8],
        [owner, user, sealed]: [&[u8]; 3],
        get: impl Fn(&Dict, &str) -> Option<Object>,
    ) -> Option<Vec<u8>> {
        if version == 5 {
            let hash = |salt: &[u8]| if revision < 6 { Sha256::digest(salt).to_vec() } else { hash6(b"", salt) };
            if user.len() < 48 || hash(&user[32..40]) != user[..32] {
                return None;
            }
            return cbc::Decryptor::<aes::Aes256>::new_from_slices(&hash(&user[40..48]), &[0; 16])
                .ok()?
                .decrypt_padded_vec_mut::<NoPadding>(sealed)
                .ok();
        }
        let length = usize::try_from(bits / 8).ok()?.min(16);
        let mut hash = Md5::new();
        hash.update(PADDING);
        hash.update(owner);
        hash.update(permissions.to_le_bytes());
        hash.update(id);
        if revision >= 4 && matches!(get(dict, "EncryptMetadata"), Some(Object::Bool(false))) {
            hash.update([0xFF; 4]);
        }
        let mut key = hash.finalize().to_vec();
        if revision >= 3 {
            for _ in 0..50 {
                key = Md5::digest(&key[..length]).to_vec();
            }
        }
        key.truncate(length);
        if key.is_empty() {
            return None;
        }
        if revision < 3 {
            return (user == rc4(&key, &PADDING)).then_some(key);
        }
        let mut value = rc4(&key, &Md5::digest([&PADDING[..], id].concat()));
        for i in 1..20u8 {
            value = rc4(&key.iter().map(|b| b ^ i).collect::<Vec<_>>(), &value);
        }
        (user.get(..16)? == value).then_some(key)
    }

    /// Whether the file needs a password.
    pub fn is_locked(&self) -> bool {
        self.key.is_none()
    }

    fn undo(&self, method: Method, id: Id, data: &[u8]) -> Vec<u8> {
        let Some(key) = self.key.as_deref().filter(|_| method != Method::None) else { return data.to_vec() };
        if method == Method::Aes256 {
            return aes(key, data);
        }
        let mut hash = Md5::new();
        hash.update(&key[..key.len().min(self.length)]);
        hash.update(&id.0.to_le_bytes()[..3]);
        hash.update(id.1.to_le_bytes());
        if method == Method::Aes128 {
            hash.update(b"sAlT");
        }
        let key = hash.finalize();
        let key = &key[..(self.length + 5).min(16)];
        if method == Method::Rc4 { rc4(key, data) } else { aes(key, data) }
    }

    /// Decrypts every string and stream in an object.
    pub fn open(&self, id: Id, object: &mut Object) {
        match object {
            Object::Str(value) => *value = self.undo(self.strings, id, value),
            Object::Array(items) => items.iter_mut().for_each(|item| self.open(id, item)),
            Object::Dict(dict) => dict.0.iter_mut().for_each(|(_, item)| self.open(id, item)),
            Object::Stream(stream) => {
                if stream.dict.raw("Type").is_some_and(|t| t.is_name("XRef")) {
                    return;
                }
                stream.dict.0.iter_mut().for_each(|(_, item)| self.open(id, item));
                stream.raw = self.undo(self.streams, id, &stream.raw);
            }
            _ => {}
        }
    }
}
