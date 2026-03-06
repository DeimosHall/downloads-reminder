use std::{fs, io};

use cmd_lib::{CmdResult, run_cmd};

#[cmd_lib::main]
fn main() -> CmdResult {
    let dir = "/home/deimos/Downloads";

    match is_dir_empty(dir) {
        Ok(false) => {
            let msg = "Clean the Downloads folder!";
            run_cmd!(notify-send $msg)?;
        }
        Ok(true) => {}
        Err(err) => eprintln!("Error: ${err}"),
    }

    Ok(())
}

fn is_dir_empty(path: &str) -> io::Result<bool> {
    let mut entries = fs::read_dir(path)?;
    Ok(entries.next().is_none())
}
