//! What macOS tells about the machine and its processes.

use std::ffi::CStr;

/// A number that the system keeps under a name.
pub fn number(name: &CStr) -> Option<u64> {
    let (mut value, mut size) = (0u64, size_of::<u64>());
    // SAFETY: the call writes at most `size` bytes to the number. Some numbers
    // have four bytes, which are the lower ones on these processors.
    let state =
        unsafe { libc::sysctlbyname(name.as_ptr(), (&raw mut value).cast(), &mut size, std::ptr::null_mut(), 0) };
    (state == 0).then_some(value)
}

/// The memory that is free or can be made free without swapping: copies of
/// files, and what its owner has given up. The system has no number for it; the
/// Activity Monitor shows the rest as used.
pub fn available() -> Option<u64> {
    #[allow(deprecated)] // in favour of another crate for this one number
    // SAFETY: zeros are valid counts; the call gets the size of the structure.
    unsafe {
        let mut pages: libc::vm_statistics64 = std::mem::zeroed();
        let mut count = libc::HOST_VM_INFO64_COUNT;
        let state =
            libc::host_statistics64(libc::mach_host_self(), libc::HOST_VM_INFO64, (&raw mut pages).cast(), &mut count);
        let size = u64::try_from(libc::sysconf(libc::_SC_PAGESIZE)).ok()?;
        // Pages that were read ahead count as free and as copies of files.
        let free = u64::from(pages.free_count.saturating_sub(pages.speculative_count));
        let kept = u64::from(pages.external_page_count) + u64::from(pages.purgeable_count);
        (state == 0).then_some((free + kept) * size)
    }
}

/// The memory that is there only for a process, also what was compressed. The
/// system's own limits for apps count the same.
pub fn used_by(process: u32) -> Option<u64> {
    let process = libc::c_int::try_from(process).ok()?;
    // SAFETY: zeros are valid, and the call fills the version that it is told.
    unsafe {
        let mut usage: libc::rusage_info_v0 = std::mem::zeroed();
        let state = libc::proc_pid_rusage(process, libc::RUSAGE_INFO_V0, (&raw mut usage).cast());
        // One that has ended and was not waited for has none.
        (state == 0 && usage.ri_phys_footprint > 0).then_some(usage.ri_phys_footprint)
    }
}
