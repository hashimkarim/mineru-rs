//! The standard security handler, for files that open without a password.

use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit, block_padding::NoPadding, block_padding::Pkcs7};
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
    key: Vec<u8>,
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

fn aes(key: &[u8], data: &[u8]) -> Vec<u8> {
    if data.len() < 32 {
        return Vec::new();
    }
    let (iv, body) = data.split_at(16);
    let body = &body[..body.len() / 16 * 16];
    let plain = if key.len() == 16 {
        cbc::Decryptor::<aes::Aes128>::new_from_slices(key, iv).map(|c| c.decrypt_padded_vec_mut::<Pkcs7>(body))
    } else {
        cbc::Decryptor::<aes::Aes256>::new_from_slices(key, iv).map(|c| c.decrypt_padded_vec_mut::<Pkcs7>(body))
    };
    plain.ok().and_then(Result::ok).unwrap_or_default()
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
    /// `None` if the file cannot be read without a password.
    pub fn new(dict: &Dict, id: &[u8], get: impl Fn(&Dict, &str) -> Option<Object>) -> Option<Self> {
        if !get(dict, "Filter")?.is_name("Standard") {
            return None;
        }
        let int = |key: &str| get(dict, key).and_then(|v| v.int());
        let text = |key: &str| match get(dict, key) {
            Some(Object::Str(value)) => Some(value),
            _ => None,
        };
        let (version, revision) = (int("V").unwrap_or(0), int("R")?);
        let (owner, user, permissions) = (text("O")?, text("U")?, int("P")? as i32);
        let method = |key: &str| {
            let Some(Object::Name(name)) = get(dict, key) else { return Method::None };
            let filter = get(dict, "CF").and_then(|f| f.dict().cloned());
            let filter = filter.and_then(|f| get(&f, std::str::from_utf8(&name).ok()?)).and_then(|f| f.dict().cloned());
            match filter.and_then(|f| get(&f, "CFM")).as_ref().and_then(|v| v.name()) {
                Some(b"V2") => Method::Rc4,
                Some(b"AESV2") => Method::Aes128,
                Some(b"AESV3") => Method::Aes256,
                _ => Method::None,
            }
        };
        let (strings, streams) =
            if version >= 4 { (method("StrF"), method("StmF")) } else { (Method::Rc4, Method::Rc4) };
        if revision >= 5 {
            let hash = |salt: &[u8]| if revision == 5 { Sha256::digest(salt).to_vec() } else { hash6(b"", salt) };
            if user.len() < 48 || hash(&user[32..40]) != user[..32] {
                return None;
            }
            let sealed = text("UE")?;
            let key = cbc::Decryptor::<aes::Aes256>::new_from_slices(&hash(&user[40..48]), &[0; 16])
                .ok()?
                .decrypt_padded_vec_mut::<NoPadding>(sealed.get(..32)?)
                .ok()?;
            return Some(Self { key, strings, streams });
        }
        let length = match version {
            1 => 5,
            4 => 16,
            _ => (int("Length").unwrap_or(40) / 8).clamp(5, 16) as usize,
        };
        let mut hash = Md5::new();
        hash.update(PADDING);
        hash.update(owner.get(..32)?);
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
        let expected = if revision == 2 {
            rc4(&key, &PADDING)
        } else {
            let mut value = rc4(&key, &Md5::digest([&PADDING[..], id].concat()));
            for i in 1..20u8 {
                value = rc4(&key.iter().map(|b| b ^ i).collect::<Vec<_>>(), &value);
            }
            value
        };
        let compared = if revision == 2 { 32 } else { 16 };
        (user.get(..compared)? == &expected[..compared]).then_some(Self { key, strings, streams })
    }

    fn undo(&self, method: Method, id: Id, data: &[u8]) -> Vec<u8> {
        if method == Method::None {
            return data.to_vec();
        }
        if method == Method::Aes256 {
            return aes(&self.key, data);
        }
        let mut hash = Md5::new();
        hash.update(&self.key);
        hash.update(&id.0.to_le_bytes()[..3]);
        hash.update(id.1.to_le_bytes());
        if method == Method::Aes128 {
            hash.update(b"sAlT");
        }
        let key = hash.finalize();
        let key = &key[..(self.key.len() + 5).min(16)];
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
