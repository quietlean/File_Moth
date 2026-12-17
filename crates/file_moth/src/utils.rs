use std::io::{self, stdout};
use std::fmt::{Write as _, format};
use std::io::Write;
use std::fs::OpenOptions;
use std::{error::Error, fs::File};
use std::time::{Duration, Instant};
use std::sync::mpsc;
use indicatif::ProgressBar;
use std::process::Command;
use std::path::{Path, PathBuf}; //, PathBuf
use std::{fs, thread};
use toml_edit::{Array, DocumentMut, Item, Table, Value}; //, value
use rand;
//use mac_notification_sys::*; // Sending System Notifications
use dirs; // Finding the platform specific config folder

use crossterm::{
    cursor::{MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};


//mod external;
use crate::external::com;
use crate::structs::{Config}; // Only Config needs to be imported

// colour for sub menus
const COLOUR_SUB_MENU: &str = "38;5;112;1m"; // 1;38;5;190m (hellgrün)
const COLOUR_MENU: &str = "38;5;112;1m"; // 1;92m (normal green)
const COLOUR_HEADING: &str = "38;5;190;1m";

pub fn print_input(message: &str) -> String{

    //If the message is empty it wont be printed
    if message.len() > 0 {
        println!("{}", message);
    }

    print!(">  ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    if let Err(error) = io::stdin().read_line(&mut input) {
        println!("Error while reading input: {}", error);
    }

    // trim creates a &str so you need to turn it into a String again
    input.trim().to_string()

    //if input.chars().any(char::is_whitespace) == true {
    //    println!("++ containing spaces -> not valid");
    //    return "error".to_string();
    //} else {
    //    return input;
    //}
}

fn debug_write (text: &String) {
    let out = OpenOptions::new()
            .append(true)
            .create(true)      // Datei anlegen, falls sie nicht existiert
            .open("wtf.txt");

    let mut datei = match out {
        Ok(dat) => dat,
        Err(e) => {
            println!("error while writing debug file: {e}");
            return;
        }
    };

    writeln!(datei, "{}", text).unwrap();
}

fn print_heading (text: &str){
    //let colour = "38;5;190;1m";
    println!("╚════╡\x1b[{COLOUR_HEADING} {text}\x1b[0m");
}

fn moth_traj (pos_x: &mut u8, pos_y: &mut u8, motion: &mut Vec<u8>) {
    // A new x position for the moth is generated. It can move in 2 directions if free:
    // 1<-*->2
    //    3 (3 = stay)

    if motion[1] != 0 {
        motion[1] = motion[1] - 1;
        return;
    }

    if *pos_x == 0 || *pos_x == 14 {
        // 1 of 3 times the moth touches the wall it takes a chill
        let chill = rand::random_range(1..=4);
        //let chill = 3;
        if chill == 2 {
            motion[1] = 5;
            return;
        }
    }

    let pos_x_move: u8 = rand::random_range(1..=3);
    //println!("++ x pos move = {new_pos_x}");

    match pos_x_move {
        1 => {
            // 1 = left
            // moth can't move further left if it's already at left wall
            if *pos_x == 0 {

                *pos_x = *pos_x + 1;
            }else{

                *pos_x = *pos_x - 1;
                debug_write(&format!("l motion: {}, pos_x: {}", motion[1], pos_x));
            }
        }
        2 => {
            //2 = right
            // 16 is last before right wall. Because = [0..16].len = 17
            if *pos_x == 14 {

                *pos_x = *pos_x - 1;
            }else{
                *pos_x = *pos_x + 1;
                debug_write(&format!("r motion: {}, pos_x: {}", motion[1], pos_x));
            }
        }
        3 => {
            // moth stays in x position
        }
        _ => {
            // Wildcard needs to be there
        }
    }

    // New y position is generated
    //  1
    //  *
    //  2

    let pos_y_move: u8 = rand::random_range(1..=2);

    match pos_y_move {
        1 => {
            // 1 = up
            // moth can't move further up if it's at the top
            if *pos_y == 0 {

                *pos_y = *pos_y + 1;
            }else{
                *pos_y = *pos_y - 1;
            }
        }
        2 => {
            //2 = down
            // moth can't move further down if it's at the bottom
            if *pos_y == 5 {

                *pos_y = *pos_y - 1;
            }else{
                *pos_y = *pos_y + 1;
            }
        }
        3 => {
            // moth stays in y position
        }
        _ => {
            // Wildcard needs to be there
        }
    }
}

fn moth_fly (line: u8, motion: &mut Vec<u8>, pos_x: &mut u8, pos_y: &mut u8) -> String{

    // A good overview of how referencing (&mut) and derefercing (*) work:
    // https://medium.com/@nidhinakranii/understanding-references-and-dereferencing-in-rust-2d48e82a56be

    let mut moth_band = String::from("");

    // If the moth is not in the current line a String with 17 spaces is returned
    if line != *pos_y {
        return "                 ".to_string();
    }

    //moth_band.push_str(&format!("\x1b[78m"));

    // New band is generated.
    for _ in 0..*pos_x {
        moth_band.push(' ');
    }

    //let moth = "\x1b[91m*\x1b[0m";
    // The escape codes are extra characters that we don't want considered in the amount of fillers
    //let extra_len = moth.len() - 1;
    //


    if motion[1] != 0 {
        // moth is in chill mode
        if *pos_x == 0 {
            moth_band.push_str("*3");
        } else if *pos_x == 14 {
            moth_band.push_str(" 4*");
        }
    } else {
        // Moth is not in chill mode
        if motion[0] == 1 {
            moth_band.push_str("<*>"); //ε*з
            motion[0] = 0;
        } else {
            moth_band.push_str("(*)");
            motion[0] = 1;
        }
    }



    // We still need some spaces to fill up the moth_band so it equals 17
    let filler_spaces = 17 - moth_band.len();
    //let filler_spaces = 0;
    for _ in 0..filler_spaces {
        moth_band.push(' ');
    }

    //moth_band.push_str(&format!("\x1b[0m"));

    moth_band
}

pub fn menu_print_intro() -> String{

    // muss das glaube alles nochmal umbauen mit crossterm: https://docs.rs/crossterm/latest/crossterm/

    //User options are printed.
    //let mut count = String::new();
    let count = match open_toml() {
        Ok(config) => {
            //string to int
            config.general.amount
        },
        Err(()) => {
            println!("error while opening config.");
            0
        },
    };

    //let count_int: u32 = count.parse().unwrap();

    // Depending on the magnitude of "amount" I have to change the amount of spaces in the line where the "amount" is printed.
    // If amount gets bigger then 9 (x > 10 takes two spaces "--") I need less spaces ... the same with 100
    // Amount should be limited to 999 or the output will bug if amount is > 999
    let mut spaces = "";
    if count < 10 {
        spaces = "  ";
    } else if count < 100 {
        spaces = " ";
    }

    // Escape Codes: https://gist.github.com/fnky/458719343aabd01cfb17a3a4f7296797
    // ASCII Symboles: https://www.ee.ucl.ac.uk/mflanaga/java/HTMLandASCIItableC1.html
    println!("\n");

    let mut stdout = io::stdout();

    crossterm::terminal::enable_raw_mode().expect("failed to enable raw mode");
    execute!(stdout, Clear(ClearType::All)).unwrap();

    let mut pos_x: u8 = rand::random_range(0..14); // 14 spaces + 3 columns moth = 17 columns
    let mut pos_y: u8 = rand::random_range(0..5);
    //let mut start: u8 = 1;
    let mut input = String::new();
    let frame_time = Duration::from_millis(200);
    let mut dirty = false;

    let mut motion = Vec::from([1, 0]); // This Vec stores data for the motion of the moth. The motions are easier to extend that way
    // [0] = The wing flaps. Constantly alternating between 1 and 0
    // [1] = Chill pause. The moth takes a chill on the wall and says something. 0 = not chilling

    let input = 'frames: loop {
        let mut frame = String::with_capacity(1024);
        write!(frame, "{}{}", MoveTo(0, 0), Clear(ClearType::FromCursorDown)).unwrap();

        let lines = [
            &format!("╚════╡\x1b[{COLOUR_HEADING} Welcome to File Moth\x1b[0m"),
            "┌──────────────────────────╥────────┬────────╖",
            &format!("│You have \x1b[1;95m{}\x1b[0m projects.    {}║        │        ║", count, spaces),
            "├──────────────────────────╢       ⋌⊠⋋       ║",
            &format!("│\x1b[{COLOUR_MENU}1:\x1b[0m safe all projects      ║{}║", moth_fly(0, &mut motion, &mut pos_x, &mut pos_y)),
            &format!("│\x1b[{COLOUR_MENU}2:\x1b[0m safe a project         ║{}║", moth_fly(1, &mut motion, &mut pos_x, &mut pos_y)),
            &format!("│\x1b[{COLOUR_MENU}3:\x1b[0m edit projects          ║{}║", moth_fly(2, &mut motion, &mut pos_x, &mut pos_y)),
            &format!("│\x1b[{COLOUR_MENU}4:\x1b[0m view projects          ║{}║", moth_fly(3, &mut motion, &mut pos_x, &mut pos_y)),
            &format!("│\x1b[{COLOUR_MENU}5:\x1b[0m Settings               ║{}║", moth_fly(4, &mut motion, &mut pos_x, &mut pos_y)),
            &format!("│\x1b[{COLOUR_MENU}q:\x1b[0m quit application       ║{}║", moth_fly(5, &mut motion, &mut pos_x, &mut pos_y)),
            "└──────────────────────────╨─────────────────╜"
        ];

        for line in lines {
            frame.push_str(line);
            frame.push_str("\r\n");          // CR + LF — required in raw mode
        }

        write!(frame, ">  {}", input).unwrap();   // prompt line: NO trailing newline

        stdout.write_all(frame.as_bytes()).unwrap();
        stdout.flush().unwrap();

        let deadline = Instant::now() + frame_time;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if !event::poll(remaining).unwrap_or(false) { break; }
            match event::read().unwrap() {
                Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                    KeyCode::Enter => break 'frames input,
                    KeyCode::Backspace => { input.pop(); dirty = true}
                    KeyCode::Char(c) if !c.is_control() => { input.push(c); dirty = true; },
                    _ => {}
                },
                Event::Resize(..) => break,
                _ => {}
            }
            if dirty {
                    redraw_prompt(&mut stdout, &input);
                    dirty = false;
                }
        }
        moth_traj(&mut pos_x, &mut pos_y, &mut motion);
    };

    while event::poll(Duration::ZERO).unwrap_or(false) { let _ = event::read(); }
    crossterm::terminal::disable_raw_mode().unwrap();
    execute!(stdout, Show).unwrap();
    println!("");
    input
    // TerminalGuard::drop restores raw mode off, cursor on, leaves alt screen

}

fn redraw_prompt(stdout: &mut io::Stdout, input: &str) {
    let mut line = String::with_capacity(64 + input.len());
    write!(
        line,
        "{}>  {}{}",
        MoveTo(0, 11),
        input,
        Clear(ClearType::FromCursorDown) // erases rest of line + below (backspace residue)
    )
    .unwrap();
    stdout.write_all(line.as_bytes()).unwrap();
    stdout.flush().unwrap();
}

pub fn menu_print () {
    //println!("\n");
    //println!("\x1b[107;30mBack to the main menu.\x1b[0m");
    print_heading("Menu");
    //println!("┌─┐ \x1b[{COLOUR_MENU}1:\x1b[0m safe all projects      ");
    //println!("│M│ \x1b[{COLOUR_MENU}2:\x1b[0m safe a project         ");
    //println!("│E│ \x1b[{COLOUR_MENU}3:\x1b[0m edit projects          ");
    //println!("│N│ \x1b[{COLOUR_MENU}4:\x1b[0m view projects          ");
    //println!("│U│ \x1b[{COLOUR_MENU}5:\x1b[0m Settings               ");
    //println!("└─┘ \x1b[{COLOUR_MENU}q:\x1b[0m quit application       ");

    println!("\x1b[0m \x1b[{COLOUR_MENU}1:\x1b[0m safe all projects      ");
    println!("\x1b[0m \x1b[{COLOUR_MENU}2:\x1b[0m safe a project         ");
    println!("\x1b[0m \x1b[{COLOUR_MENU}3:\x1b[0m edit projects          ");
    println!("\x1b[0m \x1b[{COLOUR_MENU}4:\x1b[0m view projects          ");
    println!("\x1b[0m \x1b[{COLOUR_MENU}5:\x1b[0m Settings               ");
    println!("\x1b[0m \x1b[{COLOUR_MENU}q:\x1b[0m quit application       ");

}



// Checks whether or not the config file exists.
pub fn file_check(){

    //let path_folder: PathBuf = dir::home_dir().expect("home directory not found").join(".config/file_moth");
    //let path_config: PathBuf = dir::home_dir().expect("home directory not found").join(".config/file_moth/file_moth_config.toml");
    let path_folder: PathBuf = dirs::config_dir().expect("Config directory not found").join("file_moth");
    let path_config: PathBuf = dirs::config_dir().expect("Config directory not found").join("file_moth/file_moth_config.toml");

    //println!("++ Path: {}", &path_config.display());

    //let path = "projects_test.toml";
    //let path_folder = Path::new("~/.config/file_moth");
    //let path_config = Path::new("~/.config/file_moth/file_moth_config.toml");
    //let path_config_check = Path::new(path_config);

    //println!("test");
    if path_folder.exists(){
        //If the log file is found the amount of projects needs to be checked.
        //println!{"++ folder exists."};
    } else {
        // If the log file isn't found a new one is created.
        println!("config folder not found.");
        if let Err(e) = fs::create_dir(path_folder) {
            println!("error while creating folder: {}", e);
        }
    }

    if path_config.exists() {
        //println!("++ config file exists");
    }else {
        println!("config file doesn't exist.");

        if let Err(error) = File::create(&path_config) {
            println!("Error while creating config file: {}", error);
        }
    }

    // If the config isn't correct Err is returned and a new one is created
    match open_toml() {
        Ok(_) => {
            //string to int

        },
        Err(()) => {
            println!("New config file needs to be build.");
            write_new_config(&path_config);
            println!("New config file has been created.");
        },
    };
}

// bundles and compresses files
fn bundle_compress (dest: &Vec<String>, origin: &String) -> Option<String>{

    let mut origin_path;

    match dest[2].as_str() {
        "zip" => {
            origin_path = String::from(origin);
            origin_path.push_str(".zip");

            match Command::new("zip"). args(["-r", &origin_path.as_str(), origin]).output() {
                Err(e) => {

                    println!("Error while calling zip. Check if zip is available.");
                    println!("error: {}", e);
                }
                Ok(out) => {

                    if out.status.success() {
                        //println!("++ zip has been succsesfully created: {}", String::from_utf8_lossy(&out.stdout));
                    } else {
                        eprintln!("\x1b[1mError during zip creation:\x1b[0m {}", String::from_utf8_lossy(&out.stderr));
                    }
                }
            }

            Some(origin_path)
        }
        "tar" => {
            // tar -czf furz.tar furz
            origin_path = String::from(origin);
            origin_path.push_str(".tar");

            match Command::new("tar"). args(["-czf", &origin_path.as_str(), origin]).output() {
                Err(e) => {
                    println!("Error while calling tar. Check if tar is available.");
                    println!("error: {}", e);
                }
                Ok(out) => {
                    if out.status.success() {
                        println!("++ tar has been succsesfully created: {}", String::from_utf8_lossy(&out.stdout));
                    } else {
                        eprintln!("\x1b[1mError during tar creation:\x1b[0m {}", String::from_utf8_lossy(&out.stderr));
                    }
                }
            }

            Some(origin_path)
        }
        "tar-gzip" => {
            origin_path = String::from(origin);
            origin_path.push_str(".tgz");

            match Command::new("tar"). args(["-czf", &origin_path.as_str(), origin]).output() {
                Err(e) => {
                    println!("Error while calling tar. Check if tar is available.");
                    println!("error: {}", e);
                }
                Ok(out) => {
                    if out.status.success() {
                        println!("++ tgz has been succsesfully created: {}", String::from_utf8_lossy(&out.stdout));
                    } else {
                        eprintln!("\x1b[1mError during tar creation:\x1b[0m {}", String::from_utf8_lossy(&out.stderr));
                    }
                }
            }

            Some(origin_path)
        }
        _ => {
            println!("config file is corrupted.");
            None
        }
    }
}

// Function that safes the projects
pub fn safe_dir (all: &str, config: Config){

    // check if there are any projects
    if config.general.amount == 0 {
        println!("You don't have any projects.");
        return;
    }

    // Overview of all projects
    if all == "n" {
        println!("");
        print_heading("Project Overview");
        println!("\n\x1b[1mEnter the Number of the project you want to safe. Enter [b] to go back.\x1b[0m");
        //println!("\n\x1b[107;30mProject Overview:\x1b[0m");
        //println!("\n");
        view_projects("n");
        //println!("\n");
        //println!("Type [b] if you want to go back.");
    }


    // retrieving the amount of projects
    // Array entrys can only be selected with usize numbers but amount is i64 -> its converted to usize
    let amount = match usize::try_from(config.general.amount) {
        Ok(v) => v,
        Err(_) => {
            println!("error during conversion of 'amount'");
            return
        },
    };

    // The index of the project in the array
    let mut index = 0;
    let count;

    // when user chooses to only safe one project
    if all == "n" {
        let mut input = print_input("");

        loop {

            if input == "b" {
                println!("\n");
                return;
            }

            match input.parse::<usize>() {
                Ok(num) => {


                    // checking if the number is bigger then amount or smaller then one -> invalid
                    if num > amount || num < 1 {
                        input = print_input("\x1b[1mEnter valid input!\x1b[0m");
                        continue;
                    }
                     // index is calculated
                    index = num - 1;
                    count = index;
                    break;
                }
                Err(_) => {
                    input = print_input("\x1b[1mEnter valid input!\x1b[0m");
                    continue;
                }
            };
        }
    } else {
        count = amount - 1;
    }


    // The safe ------------------------------------------------
    while index <= count {
        // Looping through all destinations of a single project
        for dest in &config.project.destination[index] {

            com::walkdir_hashmap(&config.project.origin[index]);

            // Depending on what number is in the mode-entry (dest[0]) of the Vector the right safe is selected
            // dest = ["1", "/user/path/", "zip"]
            match dest[0].as_str() {
                "1" => {
                    // normal safe
                    // copy via rsync
                    let _ = match Command::new("rsync").args(["-a", "--delete", config.project.origin[index].as_str(), dest[1].as_str()]).output() {
                        Ok(out) => out,
                        Err(e) => {
                            eprintln!("failed to run rsync: {e}");
                            return;
                        }
                    };
                    //println!("{}", out.status);
                }
                "2" => {
                    // Tailscale
                    //println!("++ safe via tailscale");

                    // the path of the bundled directory will be safed in there
                    let origin_path;

                    // bundling / compression
                    match bundle_compress(dest, &config.project.origin[index]) {
                        Some(path) => {
                            origin_path = path;
                        }
                        None => {
                            return;
                        }
                    }

                    // destination string needs to be created before because the ":" needs to be appended just after the dest like: "my-device:"
                    let mut destination = String::from(&dest[1]);
                    destination.push(':');

                    //spinner from the "indicatif" crate
                    let spinner = ProgressBar::new_spinner();
                    spinner.enable_steady_tick(Duration::from_millis(100));

                    match Command::new("tailscale").args(["file", "cp", &origin_path, destination.as_str()]).output() {
                        Err(e) => {
                            spinner.finish();
                            eprintln!("error while calling calling tailscale: {}", e);
                        }
                        Ok(out) => {
                            spinner.finish();
                            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
                            let stdout = String::from_utf8_lossy(&out.stdout).into_owned();

                            //println!("++ status:{}", out.status);
                            if out.status.success() {
                                println!("++ tailscale call succsesfull: {}", stdout);
                            } else {
                                eprintln!("\x1b[1mTailscale couldn't safe the project:\x1b[0m {}", stderr);
                                return;
                            }


                            //println!("++ stdout length: {}", stdout.len());
                            //let message: Vec<&str> = stdout.split_whitespace().collect();
                        }
                    }
                }
                "3" => {
                    // SSH
                    println!("++ safe via SSH");
                }
                _ => {
                    println!("corrupted config file.");
                    return;
                }
            }
        }

        index = index + 1;
    }

    // loop through the destinations in the array

    if all == "n" {
        println!("The project has been safed.");
        //system_message("Project safed");
    } else {
        println!("All projects have been safed.");
    }
}

fn read_toml(path: &str) -> Result<Config, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("can't read file: {e}"))?;
    toml::from_str(&content)
        .map_err(|e| format!("invalid TOML: {e}"))
}

//open up the project toml
pub fn open_toml()-> Result<Config,()> {

    let path_config: PathBuf = dirs::config_dir().expect("Config directory not found").join("file_moth/file_moth_config.toml");

    let path_str;
    match path_config.to_str() {
        Some(s) => {
            path_str = s;
        }
        None => {
            eprintln!("Path is not valid UTF-8");
            return Err(())
        },
    }

    match read_toml(&path_str) {
        Ok(config) => {

            //println!("{config:#?}");
            Ok(config)

        },
        Err(e) => {
            eprintln!("config error: {e}");
            Err(())
        },
    }
}

// Pause until enter is pressed
pub fn pause() {
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("failed to read input");
}

// Vectos are transformed into arrays
// With <T: Into<Value>> both Strings and i64 can be passed  to the function
fn vec_to_array<T: Into<Value>>(vec: Vec<T>) -> Array{
    let mut arr = Array::new();
    for x in vec {
        arr.push(x);
    }

    return arr;
}

fn write_new_config (path: &PathBuf) {

    //let path = "projects_test.toml";
    let mut doc = DocumentMut::new();

    // empty arrays which can be filled afterwards
    let empty_array = || Item::Value(Value::Array(Array::new()));

    // [General] Table
    let mut table_general = Table::new();
    table_general.insert("amount", 0.into());
    table_general.insert("daytime", empty_array());
    table_general.insert("weekday", empty_array());
    table_general.insert("monthday", empty_array());

    // [Settings]
    let mut table_settings = Table::new();
    table_settings.insert("notifications", 1.into());
    table_settings.insert("manual_input", 0.into());

    // [Project]
    let mut table_project = Table::new();
    table_project.insert("name", empty_array());
    table_project.insert("origin", empty_array());
    table_project.insert("destination", empty_array());
    table_project.insert("daemon", empty_array());

    // The tables are added to the Document
    doc["general"] = Item::Table(table_general);
    doc["settings"] = Item::Table(table_settings);
    doc["project"] = Item::Table(table_project);

    // The Document is written into the toml
    if let Err(error) = std::fs::write(path, doc.to_string()) {
        println!("Config File couldnt be renewt: {}", error);
    }
}

fn change_toml (config: Config) -> Result<(), Box<dyn Error>>{
    //let path = "~/.config/file_moth/file_moth_config.toml";
    //let proj = config.project;
    //let amount = config.general.amount;

    let path_config: PathBuf = dirs::config_dir().expect("Config directory not found").join("file_moth/file_moth_config.toml");

    let path_str;
    match path_config.to_str() {
        Some(s) => {
            path_str = s;
        }
        None => {
            eprintln!("Path is not valid UTF-8");
            return Err("Error while reading path".into());
        },
    }
    // 1. Read the raw file as a string
    let content = std::fs::read_to_string(&path_str).map_err(|e| format!("read error: {e}"))?;

    // 2. Parse into a mutable document
    let mut doc = content.parse::<DocumentMut>().map_err(|e| format!("parse error: {e}"))?;

    //println!("++ toml has been read");

    // turning Vec into Array
    // Toml can only take Arrays

    let mut arr = Array::new();

    // proj.destination = [[["1", "/user/path/"], ["2", "device-in-tailnet"]], ...]
    // destinations = [["1", "/user/path/"], ["2", "device-in-tailnet"]]
    for destinations in config.project.destination {
        // dest = ["1", "/user/path/"]
        let mut arr_sub = Array::new();
        for dest in destinations {
            arr_sub.push(vec_to_array(dest));
        }

        arr.push(arr_sub);
    }


    // The struct is serealized to toml table
    //let mut doc = DocumentMut::new();

    //creating General table
    let mut table_general = Table::new();
    table_general.insert("amount", config.general.amount.into());
    table_general.insert("daytime", vec_to_array(config.general.daytime).into());
    table_general.insert("weekday", vec_to_array(config.general.weekday).into());
    table_general.insert("monthday", vec_to_array(config.general.monthday).into());

    // creating Settings table
    let mut table_settings = Table::new();
    table_settings.insert("notifications", config.settings.notifications.into());
    table_settings.insert("manual_input", config.settings.manual_input.into());

    // creating Project table
    let mut table_proj = Table::new();
    table_proj.insert("name", vec_to_array(config.project.name).into());
    table_proj.insert("origin", vec_to_array(config.project.origin).into());
    table_proj.insert("destination", arr.into());
    table_proj.insert("daemon", vec_to_array(config.project.daemon).into());

    //println!("++ struct to table");
    // New Table General
    doc["general"] = Item::Table(table_general);

    // New Table Settigns
    doc["settings"] = Item::Table(table_settings);

    // New Table is inserted into the document
    doc["project"] = Item::Table(table_proj);


    //println!("++ create new doc");
    std::fs::write(&path_str, doc.to_string())?;

    //println!("++ wrtiten to toml");

    Ok(())
}

// Function for using the directory picker
pub fn pick_folder_ext () -> Option<String> {

    // The exectuable which opens the picker is called
    // It prints the path to stdout which is collected by ".output"
    // Depending on which platform is used to compile the compiler chooses the fitting part of code

    let out;

    if cfg!(target_os = "macos"){
        //macOS
        out = match Command::new("./file_pick").output() {
                Ok(out) => out,
                Err(e) => {
                    eprintln!("failed to pick folder: {e}");
                    return None;
                }
            };
    }else if cfg!(target_os = "windows"){
        // Windows
        out = match Command::new("./file_pick.exe").output() {
                Ok(out) => out,
                Err(e) => {
                    eprintln!("failed to pick folder: {e}");
                    return None;
                }
            };
    }else {
        // Linux
        // Die Linux Version muss noch erzeugt werden
        out = match Command::new("./file_pick_macos").output() {
                Ok(out) => out,
                Err(e) => {
                    eprintln!("failed to pick folder: {e}");
                    return None;
                }
            };
    }

    // check if the picking worked
    if !out.status.success() {
        eprintln!(
            "child_program failed with status {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        return None;
    }

    // out is converted from Option to a String
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();

    if path.is_empty() {
        None // user cancelled, or program printed nothing
    } else {
        Some(path)
    }
}



// === ADDING PROJECT ===

fn add_project(mut config: Config, manual: &str){

    // I cloud also just write into the config thats passed
    let mut new_proj = config.project.clone();
    let colour = "38;5;219;1m"; //38;5;50;1m (türkis)

    // 1
    println!("[1/4] \x1b[{colour}Please enter a projectname:\x1b[0m");
    let input_string = print_input("");
    new_proj.name.push(input_string);

    // This one is gonna be reused for destination
    let new_path;

    // 2
    // ORIGIN ---------------------------

    // If manual is turned off in the settings
    if manual == "n" {
        println!("[2/4] \x1b[{colour}Please select the directory you want to safe.\x1b[0m \x1b[1;37m[Press Enter]\x1b[0m");
        pause();

        // HIER JZ ANDERES PROGRAMM RUFEN

        let folder = pick_folder_ext();

        new_path = match folder {
            Some(path) => {
                println!("Selected origin: {}", path);
                path
            },
            None => {
                println!("New project cancled. Back to Menu.");
                return;
            },
        };
    } else {
        // Manual input of origin path
        println!("[2/4] \x1b[{colour}Please enter the full path to the directory you want to safe:\x1b[0m");
        let mut path_str = print_input("");

        loop {

            let path = Path::new(&path_str);
            match path.try_exists() {
                Ok(result) => {
                    if result == true {
                        break;
                    } else {
                        path_str = print_input("[2/4] \x1b[38;5;50;1mThe path you entered doesn't exist. Please enter another path:\x1b[0m");
                    }
                }
                Err(_)=> {
                    path_str = print_input("[2/4] \x1b[38;5;50;1mThe path you entered doesn't exist. Please enter another path:\x1b[0m");
                }
            }
        }

        new_path = path_str;
    }


    new_proj.origin.push(new_path);



    // 3
    // Destination -----------------------------------------------------------------------------------

    // Destination is gonna be safed in there in all cases
    let mut dest_vec = Vec::new();

    println!("\n[3/4] \x1b[{colour}Destination\x1b[0m");
    println!("\x1b[1mThere are multiple options where and how to safe your origin-directory. Select one:\x1b[0m");
    println!("  \x1b[1m1.\x1b[0m Safe to directory on your device or your network");
    println!("  \x1b[1m2.\x1b[0m Safe via Tailscale (using Taildrop)");
    println!("  \x1b[1m3.\x1b[0m Safe via SSH");

    let mut choice;

    // Loop that selects chosen destination selection
    loop {

        choice = print_input("");

        match choice.trim() {
            "1" => {
                match com::setup_destination(manual, &new_proj) {
                    Some(dest) => {

                        dest_vec.push(dest);
                    }
                    None => {
                        return;
                    }
                }
                //break;
            }
            "2" => {
                match com::setup_tailscale_ssh(2) {
                    Some(dest) => {
                        //println!("++ tailscale worked");
                        //println!("++ mode: {}, dest: {}", dest[0], dest[1]);

                        dest_vec.push(dest);

                    }
                    None => {
                        return;
                    }
                }
                //break;
            }
            "3" => {
                match com::setup_tailscale_ssh(3) {
                    Some(_) => {
                        println!("++ SSH worked");
                    }
                    None => {
                        return;
                    }
                }
                //break;
            }
            _ => {
            choice = print_input("\x1b[38;5;50;1mEnter valid input!\x1b[0m")
            }
        }

        //let mut choice = print_input("[3/4] \x1b[38;5;50;1mDo you want to add an additional Destination? [y/n]\x1b[0m");
        let mut choice = print_input("\x1b[1mDo you want to add an additional Destination? [y/n]\x1b[0m");

        loop {
            match choice.trim() {
                "y" => {
                    //println!("Adding additional Destionation");
                    println!("  \x1b[1m1.\x1b[0m Safe to directory on your device or your network");
                    println!("  \x1b[1m2.\x1b[0m Safe via Tailscale (using Taildrop)");
                    println!("  \x1b[1m3.\x1b[0m Safe via SSH");
                    break;
                },
                "n" => {
                    break;
                }
                _ => {
                    //println!("Enter valid Input!");
                    choice = print_input("[3/4] \x1b[38;5;50;1mEnter valid input! [y/n]\x1b[0m");
                }
            }
        }

        if choice == "n" {
            break;
        }
    }

    // If 1 (regular destination) was selected
    if choice == "1"{



    }




    new_proj.destination.push(dest_vec);

    // 4
    // Dameon mode --------------------------------------

    println!("[4/4] \x1b[{colour}Do you want to enable auto-safe? [y/n]\x1b[0m");
    let mut choice = print_input("");
    //println!("received = {}", choice);
    loop {
        match choice.trim() {
            "y" => {
                // Choices for the auto-safe/daemon mode
                println!("\x1b[1mThere are multiple options how to use auto-safe. Enter the number of the mode you want to use.\x1b[0m");
                println!("  \x1b[1m1.\x1b[0m Safe when the directory is modified");
                println!("  \x1b[1m2.\x1b[0m Safe once a day (time can be set)");
                println!("  \x1b[1m3.\x1b[0m Safe once a week (weekday and time can be set)");
                println!("  \x1b[1m4.\x1b[0m Safe once a month (day and time can be set)");
                println!("  \x1b[1m5.\x1b[0m Don't use auto-safe");

                loop {

                    let mode = print_input("");

                    match mode.trim() {
                        "1" => {
                            println!("mode 1");
                            break;
                        }
                        "2" => {
                            println!("mode 2");
                            break;
                        }
                        "3" => {
                            println!("mode 3");
                            break;
                        }
                        "4" => {
                            println!("mode 4");
                            break;
                        }
                        "5" => {
                            break;
                        }
                        _ => {
                            println!("\x1b[1mEnter valid input!\x1b[0m");
                        }
                    }
                }


                new_proj.daemon.push(1);
                break;
            },
            "n" => {
                new_proj.daemon.push(0);
                break;
            }
            _ => {
                //println!("Enter valid Input!");
                choice = print_input("\x1b[1mEnter valid input! [y/n]\x1b[0m");
            }
        }
    }

    // Config file is changed -----------------------------------------------------

    config.general.amount = config.general.amount + 1;

    let proj_pass = new_proj.clone();

    config.project = proj_pass;

    // the finished Project and the new amount are passed to adding function
    if let Err(error) = change_toml(config) {
        println!("error while adding: {}", error);
    }

    // Overview of the new project -----------------------------------------------

    // the position if the new project entrys in the Vectors
    // used to print the new entrys
    let position = &new_proj.name.len() - 1;

    println!("\n");
    println!("\x1b[30mA new project has been created.\x1b[0m");
    println!("name:  \x1b[1;95m{}\x1b[0m", &new_proj.name[position]);
    println!("origin:  \x1b[1;95m{}\x1b[0m", &new_proj.origin[position]);
    println!("destinations:");
    //println!("destination: \x1b[1;95m{}\x1b[0m", new_proj.destination);
    let mut count = 1;
    for dest in &new_proj.destination[position] {

        match dest[0].as_str() {
            "1" => println!("{}]  \x1b[1;95m{}\x1b[0m",count , dest[1]), // normal destination
            "2" => println!("{}]  \x1b[1;95m{}\x1b[0m (Tailscale + {})",count , dest[1], dest[2]), // Tailscale
            "3" => println!("{}]  \x1b[1;95m{}\x1b[0m (SSH)",count , dest[1]), // SSH
            _ => {
                println!("error while finishing up project");
                return;
            }
        }

        count = count + 1;
    }
    println!("");
}

// === DELETE PROJECT ===

fn delete_project (mut config: Config){

    if config.general.amount == 0 {
        println!("You don't have any projects.");
        return;
    }

    println!("");
    print_heading("Project Overview");
    println!("\n\x1b[1mEnter the Number of the project you want to delete. Enter [all] to delete all projects. Enter [b] to go back.\x1b[0m");
    view_projects("n");


    // Array entrys can only be selected with usize numbers but amount is i64 -> its converted to usize
    let amount = match usize::try_from(config.general.amount) {
        Ok(v) => v,
        Err(_) => {
            println!("error during conversion of 'amount'");
            return
        },
    };

    // The index of the project in the array
    let index;
    let mut choice_all = "n";
    let mut input = print_input("");

    loop {

        if input == "b" {
            println!("");
            return;
        }

        if input == "all" {
            choice_all = "y";
            index = amount - 1;
            break;
        }

        match input.parse::<usize>() {
            Ok(num) => {


                // checking if the number is valid
                if num > amount || num < 1 {
                    input = print_input("\x1b[1mEnter valid input!\x1b[0m");
                    continue;
                }
                 // index is calculated
                index = num - 1;
                break;
            }
            Err(_) => {
                input = print_input("\x1b[1mEnter valid input!\x1b[0m");
                continue;
            }
        };
    }

    // Case all delete and normal delete
    if choice_all == "y" {
        input = print_input("\x1b[1mAre you sure you want to delete all projects? [y/n]\x1b[0m");
    } else {
        println!("You have selected project {}.", index + 1);
        input = print_input("\x1b[1mAre you sure you want to delete this project? [y/n]\x1b[0m");
    }

    loop {
        match input.trim() {
            "y" => {

                if choice_all == "y" {
                    println!("++ first index = {}", index);
                    // Removing all projects
                    // They need to be removed in reversed order. Otherwise the indexes wont exist no more after half the Vec is gone.
                    for i in (0..=index).rev() {
                        println!("++ index = {}", i);

                        config.project.name.remove(i);
                        config.project.origin.remove(i);
                        config.project.destination.remove(i);
                        config.project.daemon.remove(i);
                    }
                    println!("All projects have been removed");
                    //amount = 0;
                    config.general.amount = 0;
                    break;
                } else {
                    // Removing project at index
                    config.project.name.remove(index);
                    config.project.origin.remove(index);
                    config.project.destination.remove(index);
                    config.project.daemon.remove(index);

                    println!("The project has been removed.");
                    //amount = amount - 1;
                    config.general.amount = config.general.amount - 1;
                    break;
                }

            },
            "n" => {
                println!("");
                return;
            }
            _ => {
                //println!("Enter valid Input!");
                input = print_input("\x1b[93;1mEnter valid input! [y/n]\x1b[0m");
            }
        }
    }

    //let amount_int: i64 = amount as i64;
    if let Err(error) = change_toml(config) {
        println!("Erorr while changing config file: {}", error);
    }

    println!("");
}

// === ADDING PROJECT OPTION MENU ===

pub fn edit_projects(){


    //Options for project editing are printed
    println!("  \x1b[{COLOUR_SUB_MENU}a:\x1b[0m add new project");
    println!("  \x1b[{COLOUR_SUB_MENU}d:\x1b[0m delete existing project");
    println!("  \x1b[{COLOUR_SUB_MENU}b:\x1b[0m go back");

    let input = print_input("");

    match input.trim(){
        "a" => {

            match open_toml() {
                Ok(config) => {
                    //string to int
                    add_project(config, "n");

                },
                Err(()) => println!("couldnt add"),
            }
        },
        "d" => {
            match open_toml() {
                Ok(config) => {
                    //string to int
                    delete_project(config);

                },
                Err(()) => println!("Error while opening config file."),
            }
        }
        "b" => {
            //println!{"back to main menu"};

        },
        _ => {
            println!("bruh");
        },
    }
}

// All the projectnames are printed
pub fn view_projects (addiotional: &str) {

    for _ in 1..=20 {
        print!("ε*з");
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(200));
        print!("\x1b[0G\x1b[2K");
        io::stdout().flush().unwrap();
        print!("⦅*⦆");
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(200));
        print!("\x1b[0G\x1b[2K");
        io::stdout().flush().unwrap();
    }

    //let mut count = 0;
    match open_toml() {
        Ok(config) => {

            if config.general.amount == 0 {
                println!("You don't have any projects yet.");
                return;
            }

            // Array entrys can only be selected with usize numbers but amount is i64 -> its converted to usize
            let amount = match usize::try_from(config.general.amount) {
                Ok(v) => v,
                Err(_) => {
                    println!("error during conversion of 'amount'");
                    return
                },
            };

            //println!("\n\x1b[107;30mProject Overview\x1b[0m");



            // Functions can print there own heading if the short overview is displayed
            if addiotional == "y" {
                println!("\n");
                print_heading("Project Overview");
            }

            for proj in 0 .. amount {
                println!("\x1b[1;95m{}]\x1b[0m {}", proj + 1, config.project.name[proj]);

                let mut count = 1;
                // In case only the names are wanted ("n")the rest is not printed
                if addiotional == "y" {
                    println!("  \x1b[1morigin:\x1b[0m ");
                    println!("     {}", config.project.origin[proj]);
                    println!("  \x1b[1mdestinations:\x1b[0m");

                    for dest in &config.project.destination[proj] {
                        //println!("  {}] {}", count, dest[1]);
                        match dest[0].as_str() {
                            "1" => println!("{}]  {}",count , dest[1]), // normal destination
                            "2" => println!("{}]  {} (Tailscale + {})",count , dest[1], dest[2]), // Tailscale
                            "3" => println!("{}]  {} (SSH)",count , dest[1]), // SSH
                            _ => {
                                println!("error while finishing up project");
                                return;
                            }
                        }
                        count = count + 1;
                    }
                    println!("\n");
                }


                //count = count + 1;
            }

        },
        Err(()) => println!("error while opening config file."),
    }
}

pub fn settings () {

    let mut config = match open_toml() {
        Ok(config) => {
            config
        },
        Err(()) => {
            println!("error");
            return;
        },
    };

    let colour_on = "38;5;39m"; // 92m
    let colour_off = "38;5;27m"; //95m

    loop {

        println!("\n");
        print_heading("Settings");
        println!("\n  \x1b[1mEnter the number of the setting you want to adjust. Enter [b] to go back.\x1b[0m");

        // print settings depending on state
        if config.settings.notifications == 0  {
            // if "off"
           println!("  \x1b[{COLOUR_SUB_MENU}1:\x1b[0m notifications  [on/\x1b[{colour_off}off\x1b[0m]");
        } else {
            // if "on"
            println!("  \x1b[{COLOUR_SUB_MENU}1:\x1b[0m notifications  [\x1b[{colour_on}on\x1b[0m/off]");
        }

        if config.settings.manual_input == 0 {
            // if "off"
            println!("  \x1b[{COLOUR_SUB_MENU}2:\x1b[0m manual input   [on/\x1b[{colour_off}off\x1b[0m]");
        } else {
            // if "on"
            println!("  \x1b[{COLOUR_SUB_MENU}2:\x1b[0m manual input   [\x1b[{colour_on}on\x1b[0m/off]");
        }


        //println!("  \x1b[{COLOUR_SUB_MENU}b:\x1b[0m go back");


        loop {
            //let input = print_input("");

            println!(""); // This creates an empty line and a linebreak
            // That means we have
            // Enter the number etc.
            // 1:
            // 2:
            // (empty line)
            // (empty line)
            print!("\x1b[1A"); // This moves the cursor up to the upper empty line
            io::stdout().flush().unwrap();

            print!(">  "); // this is printed in the upper empty line
            io::stdout().flush().unwrap();
            // that way we already have an empty line below the input line before one is created by the user pressing enter
            // this prevents the sudden creation of an empty line below the input that is caused be ENTERING the input

            let mut input = String::new();

            if let Err(error) = io::stdin().read_line(&mut input) {
                println!("Error while reading input: {}", error);
            }



            match input.trim() {
                "1" => {
                    if config.settings.notifications == 0  {
                        // if "off" turn "on"
                       config.settings.notifications = 1;
                    } else {
                        // if "on" turn "off"
                        config.settings.notifications = 0;
                    }

                    break;
                }
                "2" => {
                    if config.settings.manual_input == 0  {
                        // if "off" turn "on"
                       config.settings.manual_input = 1;
                    } else {
                        // if "on" turn "off"
                        config.settings.manual_input = 0;
                    }
                    break;
                }
                "b" => {
                    println!("\n");
                    return;
                }
                _ => {
                    print!("\x1b[1A\x1b[2K"); // move up 1 and erase the line
                    print!("\x1b[3A\x1b[2K"); // move up 3 and erase the line
                    println!("  \x1b[1mEnter valid character! Enter [b] to go back.\x1b[0m"); //print new line
                    print!("\x1b[2B"); // go back down 3
                }
            }
        }

        // writing the new settings into the config file
        if let Err(e) = change_toml(config.clone()) {
            println!("error while adjusting settings: {}", e);
        }

        // refreshing the settings menu with escape codes
        // Go up one line (\x1b[1A) and delete the whole line (\x1b[2K)
        // needs to be adjustet if more lines are added to the settings menu

        for _ in 1..=8 {
            print!("\x1b[0A\x1b[2K");
        }
    }
}
