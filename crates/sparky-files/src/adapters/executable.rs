use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

const OWNER_EXECUTE: u32 = 0o100;
const OTHERS_READ: u32 = 0o044;
const READ_TO_EXECUTE: u32 = 2;

pub fn run(program: &Path) -> io::Result<()> {
    make_executable(program)?;
    let mut command = Command::new(program);
    if let Some(folder) = program.parent() {
        command.current_dir(folder);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

pub fn make_executable(program: &Path) -> io::Result<()> {
    let mut permissions = fs::metadata(program)?.permissions();
    let mode = permissions.mode();
    if mode & OWNER_EXECUTE != 0 {
        return Ok(());
    }
    permissions.set_mode(mode | OWNER_EXECUTE | ((mode & OTHERS_READ) >> READ_TO_EXECUTE));
    fs::set_permissions(program, permissions)
}
