//! Two pipes are the standard input and output of the process.

use std::fs::File;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle};
use std::process::{Child, Command};
use std::{fmt, mem};

use windows_sys::Win32::Foundation::{
    EXCEPTION_ACCESS_VIOLATION, EXCEPTION_IN_PAGE_ERROR, EXCEPTION_STACK_OVERFLOW, HANDLE, TRUE,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_PIPE, GetFileType};
use windows_sys::Win32::System::Console::{
    GetStdHandle, STD_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler, SetStdHandle,
};
use windows_sys::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, INFINITE, TerminateProcess, WaitForSingleObject,
};

use super::TIMED_OUT;

/// What is said between the processes goes over this.
pub struct Line {
    from: PipeReader,
    to: PipeWriter,
}

impl Line {
    pub fn try_clone(&self) -> io::Result<Self> {
        Ok(Self { from: self.from.try_clone()?, to: self.to.try_clone()? })
    }
}

impl Read for &Line {
    fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        (&self.from).read(data)
    }
}

impl Read for Line {
    fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        (&*self).read(data)
    }
}

impl Write for &Line {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        (&self.to).write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for Line {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        (&*self).write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A process that this one started.
pub struct Process(Child);

/// The status of a process that ended.
#[derive(Clone, Copy)]
pub struct How(u32);

impl How {
    /// Whether it used memory that is not its own, which more would not help.
    pub fn is_fault(self) -> bool {
        matches!(self.0 as i32, EXCEPTION_ACCESS_VIOLATION | EXCEPTION_IN_PAGE_ERROR | EXCEPTION_STACK_OVERFLOW)
    }

    pub fn is_late(self) -> bool {
        self.0 == TIMED_OUT as u32
    }
}

impl fmt::Display for How {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // The system's own reasons are known by these numbers.
        if self.0 > 0xffff { write!(f, "status {:#010X}", self.0) } else { write!(f, "status {}", self.0) }
    }
}

/// Starts this program again with one argument.
pub fn start(argument: &str) -> io::Result<(Process, Line)> {
    let (its_input, to) = io::pipe()?;
    let (from, its_output) = io::pipe()?;
    let mut command = Command::new(std::env::current_exe()?);
    let child = command.arg(argument).stdin(its_input).stdout(its_output).spawn()?;
    // Its input ends with this process, but it may hang.
    cores::children::tie(&child);
    Ok((Process(child), Line { from, to }))
}

impl Process {
    fn handle(&self) -> HANDLE {
        self.0.as_raw_handle()
    }

    pub fn id(&self) -> u32 {
        self.0.id()
    }

    pub fn kill(&self) {
        // SAFETY: the handle is open. If the process has ended, its status stays.
        unsafe { TerminateProcess(self.handle(), 1) };
    }

    /// Waits for its end: how it ended and the most memory that it had, in
    /// bytes. Removes what it could not.
    pub fn wait(&self) -> (How, u64) {
        let mut status = 0;
        // SAFETY: the handle is open, zeros are valid, and the call gets the
        // size of the structure.
        let memory = unsafe {
            WaitForSingleObject(self.handle(), INFINITE);
            GetExitCodeProcess(self.handle(), &mut status);
            let mut memory: PROCESS_MEMORY_COUNTERS = mem::zeroed();
            let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            K32GetProcessMemoryInfo(self.handle(), &mut memory, size);
            memory.PeakPagefileUsage as u64
        };
        pdfium::copy::clean_up(self.id());
        (How(status), memory)
    }
}

/// A standard handle, if it is a pipe.
fn pipe(which: STD_HANDLE) -> io::Result<OwnedHandle> {
    // SAFETY: the calls take any handle. A pipe is open as long as nobody closes
    // it, which only the owner does from here on.
    unsafe {
        let handle = GetStdHandle(which);
        if handle.is_null() || GetFileType(handle) != FILE_TYPE_PIPE {
            return Err(io::Error::other("its input and output are no connection"));
        }
        Ok(OwnedHandle::from_raw_handle(handle))
    }
}

/// The connection to the process that started this one. An error if there is
/// none. Only once, and before anything else uses the standard input and
/// output, which lead nowhere afterwards.
pub fn line() -> io::Result<Line> {
    let (from, to) = (pipe(STD_INPUT_HANDLE)?, pipe(STD_OUTPUT_HANDLE)?);
    for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE] {
        let nowhere = File::options().read(true).write(true).open("NUL")?;
        // SAFETY: the new handle stays open.
        unsafe { SetStdHandle(which, nowhere.into_raw_handle()) };
    }
    Ok(Line { from: from.into(), to: to.into() })
}

/// Ends this process at once. The exit handlers of PDFium would wait for
/// threads that are still at work.
pub fn end(status: i32) -> ! {
    // SAFETY: nothing here has to be written or removed at the end.
    unsafe { TerminateProcess(GetCurrentProcess(), status as u32) };
    std::process::abort()
}

/// Has the system treat this process as one that may end at any time.
pub fn settle() {
    /// Who presses Ctrl-C or closes the window means the process that started
    /// this one, which may want to finish this file.
    unsafe extern "system" fn ignore(_: u32) -> i32 {
        TRUE
    }
    // A crash is expected, and nobody has to close a window about it.
    // SAFETY: this only changes how the system treats this process.
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
        SetConsoleCtrlHandler(Some(ignore), TRUE);
    }
}
