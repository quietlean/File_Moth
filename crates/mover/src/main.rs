use std::process::Command;

fn main() {
    println!("----> Building");

    match Command::new("cargo").arg("build").output() {
        Err(e) => {
            println!("Error while building: {e}");
        }
        Ok(out) => {
            if out.status.success() {
                println!("build");
            } else {
                println!("error");
            }
        }
    }

    println!("----> Moving Files");

    match Command::new("cp").args(["target/debug/file_pick", "./file_pick"]).output() {
        Err(e) => {
            println!("Error while moving file: {e}");
        }
        Ok(out) => {
            if out.status.success() {
                println!("files have been moved");
            } else {
                println!("error: {}", String::from_utf8_lossy(&out.stderr));
            }
        }
    }
}
