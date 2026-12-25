//! Thin console shim for `vvyc-host-cli.exe` that forwards CLI invocations to
//! the sibling `vvyc-host.exe --cli ...` (or `piulink-host-app.exe` in dev/test),
//! avoiding duplicating `piulink-host-core` across two multi-MiB executables.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

fn resolve_host_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for candidate in ["vvyc-host.exe", "piulink-host-app.exe"] {
        let path = dir.join(candidate);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn main() -> ExitCode {
    let Some(host_exe) = resolve_host_binary() else {
        eprintln!("vvyc-host-cli: unable to locate sibling vvyc-host.exe");
        return ExitCode::FAILURE;
    };

    let mut args: Vec<OsString> = Vec::with_capacity(8);
    args.push(OsString::from("--cli"));
    args.extend(std::env::args_os().skip(1));

    match Command::new(&host_exe)
        .args(&args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
    {
        Ok(status) => {
            let code = status.code().unwrap_or(1);
            ExitCode::from((code & 0xFF) as u8)
        }
        Err(err) => {
            eprintln!("vvyc-host-cli: failed to launch {}: {err}", host_exe.display());
            ExitCode::FAILURE
        }
    }
}
