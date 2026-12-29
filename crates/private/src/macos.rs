//! Lists of rights on macOS, which go beyond the mode of a file.

use std::ffi::{CString, c_char, c_int, c_uint, c_void};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// `ACL_TYPE_EXTENDED` of `sys/acl.h`
const EXTENDED: c_uint = 0x100;

unsafe extern "C" {
    fn acl_init(count: c_int) -> *mut c_void;
    fn acl_set_file(path: *const c_char, kind: c_uint, list: *mut c_void) -> c_int;
    fn acl_free(list: *mut c_void) -> c_int;
}

/// Takes the rights from a file that its folder has given to others.
pub fn protect(path: &Path) -> io::Result<()> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: the list is new and empty, and is freed once.
    unsafe {
        let list = acl_init(0);
        if list.is_null() {
            return Err(io::Error::last_os_error());
        }
        let is_set = acl_set_file(path.as_ptr(), EXTENDED, list) == 0;
        let error = io::Error::last_os_error();
        acl_free(list);
        // A disk without such lists has no such rights either.
        if is_set || error.raw_os_error() == Some(libc::ENOTSUP) { Ok(()) } else { Err(error) }
    }
}
