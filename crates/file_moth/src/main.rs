mod utils;
mod external;
mod structs;

//use crate::structs::structs::{Config, Settings, Project, General};

use crate::utils::{ edit_projects, file_check, menu_print, menu_print_intro, safe_dir, view_projects, open_toml};


fn main() {

    //external::com::menubar_app();

    file_check();   // checking if config file exists
    //art();  // ascii art is printed

    let mut input = menu_print_intro();  // menu is printed

    //utils::open_log();

    let mut start = 1;

    loop {
        if start != 1 {
            input = utils::print_input("");
        }
        start = 0;

        match input.trim() {
            "q" => break,
            "1" => {
                // safe all projects
                match open_toml() {
                    Ok(config) => {
                        //string to int
                        safe_dir("y" ,config);

                    },
                    Err(()) => println!("Error while opening config file."),
                }
            },
            "2" => {
                // safe a project
                match open_toml() {
                    Ok(config) => {
                        //string to int
                        safe_dir("n" ,config);

                    },
                    Err(()) => println!("Error while opening config file."),
                }
            },
            "3" => {
                edit_projects();
            },
            "4" => {

                view_projects("y"); // "y" means that the full overview is printed. "n" -> shortened overview
            },
            "5" => {
                utils::settings();
            }
            _ => println!("Choose valid input!"),
        }

        menu_print();
    }


}
