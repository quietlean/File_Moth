use rfd;
use std::io::{self,Write};


fn main() {
    // Finder is opend
    //let mut new_path = String::new();
    let folder = rfd::FileDialog::new()
            .set_title("Pick a folder")
            .pick_folder();

    let new_path = match folder {
            Some(p) => p.display().to_string(),
            None => String::new(),   // user cancelled
        };

    print!("{}", new_path);
    let _ = io::stdout().flush();
}
