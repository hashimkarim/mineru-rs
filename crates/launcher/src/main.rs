//! Archives for Windows cannot hold links. So `mineru.exe` and the others are
//! copies of this small program, which runs the `mineru-kit.exe` next to it and
//! says how it was called itself.

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    let run = || {
        let own = std::env::current_exe()?;
        let mut kit = std::process::Command::new(own.with_file_name("mineru-kit.exe"));
        kit.arg("run-as").arg(own.file_stem().unwrap_or_default()).args(std::env::args_os().skip(1));
        // It gets copies of these. The originals would go on to a server that it
        // starts, and who reads the output of this program would wait for that.
        cores::children::keep_output();
        // Ctrl-C also reaches the other program, which decides what to do.
        // SAFETY: this only changes how the system treats this process.
        unsafe { SetConsoleCtrlHandler(Some(ignore), 1) };
        let mut kit = kit.spawn()?;
        let _tie = cores::children::tie(&kit);
        kit.wait()
    };
    match run() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("mineru-kit.exe, which has to be in the same folder, does not run: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn ignore(_: u32) -> i32 {
    1
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("This program is only for Windows; elsewhere a link does the same.");
    ExitCode::FAILURE
}
