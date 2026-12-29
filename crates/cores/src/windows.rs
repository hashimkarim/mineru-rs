//! What Windows tells about the machine and its processes, its limits for
//! them, and files in the address space.

use std::ffi::c_void;
use std::fs::File;
use std::io::{Error, Result};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, STILL_ACTIVE, SetHandleInformation};
use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_BREAKAWAY_OK, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    QueryInformationJobObject, SetInformationJobObject,
};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READONLY, UnmapViewOfFile,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::SystemInformation::{
    GetLogicalProcessorInformationEx, GlobalMemoryStatusEx, MEMORYSTATUSEX, RelationProcessorCore,
    SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};

/// How many cores there are.
pub fn cores() -> Option<usize> {
    let mut size = 0;
    // SAFETY: without a buffer the call only says how large it has to be. The
    // numbers in it need the alignment of `u64`.
    unsafe {
        GetLogicalProcessorInformationEx(RelationProcessorCore, std::ptr::null_mut(), &mut size);
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        if GetLogicalProcessorInformationEx(RelationProcessorCore, buffer.as_mut_ptr().cast(), &mut size) == 0 {
            return None;
        }
        let (mut count, mut at) = (0, 0);
        while at < size as usize {
            // Each entry is a core, and says how long it is.
            let entry = buffer.as_ptr().cast::<u8>().add(at).cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>();
            count += 1;
            at += (*entry).Size as usize;
        }
        Some(count).filter(|count| *count > 0)
    }
}

/// What is free of the memory, and of the memory together with the page file.
pub fn free() -> Option<(u64, u64)> {
    // SAFETY: zeros are valid, and the call gets the size of the structure.
    unsafe {
        let mut state: MEMORYSTATUSEX = std::mem::zeroed();
        state.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut state) != 0).then_some((state.ullAvailPhys, state.ullAvailPageFile))
    }
}

/// The handle that a call gave, if it did.
fn owned(handle: HANDLE) -> Result<OwnedHandle> {
    if handle.is_null() {
        return Err(Error::last_os_error());
    }
    // SAFETY: the handle is new, so nobody else closes it.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// The memory that the system has promised to a process, as [`limit`] counts it.
pub fn used_by(process: u32) -> Option<u64> {
    // SAFETY: a number that no process has gives no handle.
    let process =
        owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, process) }).ok()?;
    // SAFETY: zeros are valid, and the call gets the size of the structure.
    unsafe {
        // A process that has ended is there as long as somebody has a handle.
        let mut status = 0;
        if GetExitCodeProcess(process.as_raw_handle(), &mut status) == 0 || status != STILL_ACTIVE as u32 {
            return None;
        }
        let mut memory: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        (K32GetProcessMemoryInfo(process.as_raw_handle(), &mut memory, size) != 0)
            .then_some(memory.PagefileUsage as u64)
    }
}

/// A job, which is how Windows limits processes and ends them together.
struct Job(OwnedHandle);

impl Job {
    fn new() -> Result<Self> {
        // SAFETY: it has no name and the usual rights.
        owned(unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) }).map(Self)
    }

    fn set(&self, flags: u32, memory: usize) -> Result<()> {
        // SAFETY: zeros are valid, and the call gets the size of the structure.
        let is_set = unsafe {
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = flags;
            limits.ProcessMemoryLimit = memory;
            let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            let limits = (&raw const limits).cast::<c_void>();
            SetInformationJobObject(self.0.as_raw_handle(), JobObjectExtendedLimitInformation, limits, size)
        };
        if is_set == 0 { Err(Error::last_os_error()) } else { Ok(()) }
    }

    fn add(&self, process: HANDLE) -> Result<()> {
        // SAFETY: both handles are open.
        let is_inside = unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), process) };
        if is_inside == 0 { Err(Error::last_os_error()) } else { Ok(()) }
    }
}

/// Limits the memory that the system promises to this process.
pub fn limit(bytes: u64) -> bool {
    static OWN: OnceLock<Option<Job>> = OnceLock::new();
    let own = OWN.get_or_init(|| {
        let job = Job::new().ok()?;
        // SAFETY: this handle needs no closing.
        job.add(unsafe { GetCurrentProcess() }).ok()?;
        Some(job)
    });
    let bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
    own.as_ref().is_some_and(|job| job.set(JOB_OBJECT_LIMIT_PROCESS_MEMORY, bytes).is_ok())
}

/// The limit of this process, if it is in a job that has one.
pub fn own_limit() -> Option<u64> {
    // SAFETY: zeros are valid, and the call gets the size of the structure.
    unsafe {
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        let is_known = QueryInformationJobObject(
            std::ptr::null_mut(),
            JobObjectExtendedLimitInformation,
            (&raw mut limits).cast::<c_void>(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            std::ptr::null_mut(),
        ) != 0;
        let has_limit = limits.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_PROCESS_MEMORY != 0;
        (is_known && has_limit).then_some(limits.ProcessMemoryLimit as u64)
    }
}

/// Has a child end when this process does, however that is. The system closes
/// the only handle of the job then. Those that the child starts end too, unless
/// it asks for the opposite, as for a server that stays.
pub fn tie(child: &std::process::Child) -> Result<()> {
    static CHILDREN: OnceLock<Option<Job>> = OnceLock::new();
    let children = CHILDREN.get_or_init(|| {
        let job = Job::new().ok()?;
        job.set(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK, 0).ok()?;
        Some(job)
    });
    children.as_ref().ok_or_else(|| Error::other("there is no job for it"))?.add(child.as_raw_handle())
}

/// See [`crate::children::keep_output`].
pub fn keep_output() {
    for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: a handle that is none is refused.
        unsafe { SetHandleInformation(GetStdHandle(which), HANDLE_FLAG_INHERIT, 0) };
    }
}

/// Puts a file into the address space, to be read.
pub fn map(file: &File, length: usize) -> Result<*const u8> {
    // SAFETY: the file is open, and the system chooses a place that nothing else
    // uses. The view keeps what it shows.
    unsafe {
        let mapping =
            owned(CreateFileMappingW(file.as_raw_handle(), std::ptr::null(), PAGE_READONLY, 0, 0, std::ptr::null()))?;
        let view = MapViewOfFile(mapping.as_raw_handle(), FILE_MAP_READ, 0, 0, length).Value;
        if view.is_null() { Err(Error::last_os_error()) } else { Ok(view.cast()) }
    }
}

/// Takes it out again. Nothing may refer to it any more.
pub fn unmap(start: *const u8) {
    // SAFETY: it is where a view starts.
    unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: start.cast_mut().cast() }) };
}
