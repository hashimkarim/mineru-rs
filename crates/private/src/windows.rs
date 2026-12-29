//! Lists of rights on Windows.

use std::ffi::c_void;
use std::io::{Error, Result};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GetTokenInformation, PROTECTED_DACL_SECURITY_INFORMATION, SECURITY_ATTRIBUTES,
    SetFileSecurityW, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// What the system has to free.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: the system made it for this process, and it is freed once.
        unsafe { LocalFree(self.0) };
    }
}

fn wide(text: impl Iterator<Item = u16>) -> Vec<u16> {
    text.chain([0]).collect()
}

fn checked(is_done: i32) -> Result<()> {
    if is_done == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

/// Rights by their description in the system's language for them.
fn rights(text: &str) -> Result<Local> {
    let (text, mut out) = (wide(text.encode_utf16()), null_mut());
    // SAFETY: the text ends with a zero, and the call gives a new list.
    checked(unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(text.as_ptr(), SDDL_REVISION_1, &mut out, null_mut())
    })?;
    Ok(Local(out))
}

/// The number of the user that runs this process, as text.
fn user() -> Result<String> {
    // SAFETY: the buffer has the length that the first call gives, and the
    // alignment of the pointers in it. The text ends with a zero.
    unsafe {
        let mut token = null_mut();
        checked(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token))?;
        let token = OwnedHandle::from_raw_handle(token);
        let mut size = 0;
        GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut size);
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        checked(GetTokenInformation(token.as_raw_handle(), TokenUser, buffer.as_mut_ptr().cast(), size, &mut size))?;
        let mut text = null_mut();
        checked(ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut text))?;
        let _text = Local(text.cast());
        let length = (0..).take_while(|at| *text.add(*at) != 0).count();
        Ok(String::from_utf16_lossy(std::slice::from_raw_parts(text, length)))
    }
}

/// Makes a folder with the rights that Python's `mkdir(0o700)` gives: for its
/// owner, administrators and the system, also what is made in it.
pub fn create(path: &Path) -> Result<()> {
    let rights = rights("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;OW)")?;
    let path = wide(path.as_os_str().encode_wide());
    let attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: rights.0,
        bInheritHandle: 0,
    };
    // SAFETY: the path ends with a zero, and the rights live until after the call.
    checked(unsafe { CreateDirectoryW(path.as_ptr(), &attributes) })
}

/// Leaves a file to this user and the system.
pub fn protect(path: &Path) -> Result<()> {
    let rights = rights(&format!("D:P(A;;FA;;;{})(A;;FA;;;SY)", user()?))?;
    let path = wide(path.as_os_str().encode_wide());
    let what = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
    // SAFETY: as above.
    checked(unsafe { SetFileSecurityW(path.as_ptr(), what, rights.0) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `icacls` says about the rights, one entry in each line.
    fn entries(path: &Path) -> Vec<String> {
        let output = std::process::Command::new("icacls").arg(path).output().unwrap();
        let text = String::from_utf8_lossy(&output.stdout).replace(&*path.to_string_lossy(), "");
        text.lines().map(str::trim).filter(|line| line.contains(":(")).map(Into::into).collect()
    }

    #[test]
    fn others_have_no_rights() {
        let folder = crate::Folder::new("private-rights-").unwrap();
        let found = entries(folder.path());
        assert_eq!(found.len(), 3, "{found:?}");
        let file = folder.path().join("file");
        std::fs::write(&file, "x").unwrap();
        protect(&file).unwrap();
        let found = entries(&file);
        // `(I)` marks what the folder has given.
        assert!(found.len() == 2 && found.iter().all(|entry| entry.ends_with(":(F)")), "{found:?}");
        assert_eq!(std::fs::read(&file).unwrap(), b"x");
    }
}
