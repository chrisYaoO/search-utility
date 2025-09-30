use colored::*;
use std::env;
use std::fs;
use walkdir::WalkDir;
const HELP_TEXT: &str = "Usage: grep [OPTIONS] <pattern> <files...>

Options:
-i                Case-insensitive search
-n                Print line numbers
-v                Invert match (exclude lines that match the pattern)
-r                Recursive directory search
-f                Print filenames
-c                Enable colored output
-h, --help        Show help information";

// #[derive(Debug)]
// add bool options directly to config struct
struct Config {
    pattern: String,
    files: Vec<String>,
    help: bool,
    case_insensitive: bool,
    print_line_numbers: bool,
    invert_match: bool,
    recursive: bool,
    print_filenames: bool,
    color: bool,
}

fn main() {
    //config init
    let mut config = Config {
        pattern: String::new(),
        files: Vec::new(),
        help: false,
        case_insensitive: false,
        print_line_numbers: false,
        invert_match: false,
        recursive: false,
        print_filenames: false,
        color: false,
    };

    //parse args
    let args: Vec<String> = env::args().collect();
    // dbg!(&args);
    parse_input(&args, &mut config);
    // println!("{:?}", config);

    //print help msg
    if config.help {
        println!("{}", HELP_TEXT);
    }

    // enter search function
    config.search();
}

// parse args input
fn parse_input(args: &Vec<String>, config: &mut Config) {
    for arg in args[1..].iter() {
        match arg.as_str() {
            "-h" | "--help" => config.help = true,
            "-i" => config.case_insensitive = true,
            "-n" => config.print_line_numbers = true,
            "-v" => config.invert_match = true,
            "-r" => config.recursive = true,
            "-f" => config.print_filenames = true,
            "-c" => config.color = true,
            _ => {
                //if not option
                if config.pattern.is_empty() {
                    // no pattern add pattern else push to filenames
                    config.pattern = arg.clone();
                } else {
                    config.files.push(arg.clone());
                }
            }
        }
    }
}

impl Config {
    fn search(&self) {
        // if -r obtain all files in folder else directly search filenames
        if self.recursive {
            for entry in WalkDir::new(&self.files[0])
                .into_iter()
                .filter_map(|e| e.ok())
            {
                // exclude folders
                if entry.file_type().is_file() {
                    self.basic_search(&entry.path().display().to_string());
                }
            }
        } else {
            for file_path in &self.files {
                self.basic_search(file_path);
            }
        }
    }

    // basic search func depend on option and file
    fn basic_search(&self, file_path: &String) {
        // read file
        let contents = fs::read_to_string(file_path).expect("Unable to read the file");

        // init counter
        let mut line_count: i32 = 1;
        let mut pattern = self.pattern.clone();

        for line in contents.lines() {
            // if -i compare both in lowercases
            let mut line_new = line.to_string();
            if self.case_insensitive {
                line_new = line.to_lowercase();
                pattern = self.pattern.to_lowercase();
            }

            // get current line match flag
            let mut matched = line_new.contains(&pattern);

            //if -v reverse match flag
            if self.invert_match {
                matched = !matched;
                if matched {
                    //print depend on options
                    if self.print_line_numbers {
                        print!("{}: ", line_count);
                    }
                    if self.print_filenames {
                        print!("{}: ", file_path);
                    }
                    if self.color {
                        self.highlight(line);
                    } else {
                        println!("{}", line);
                    }
                }
            } else {
                if matched {
                    if self.print_line_numbers {
                        print!("{}: ", line_count);
                    }
                    if self.print_filenames {
                        print!("{}: ", file_path);
                    }
                    if self.color {
                        self.highlight(line);
                    } else {
                        println!("{}", line);
                    }
                }
            }
            // increment counter
            line_count += 1;
        }
    }

    //highlight the pattern in red
    fn highlight(&self, line: &str) {
        let highlighted = line.replace(&self.pattern, &self.pattern.red().to_string());
        println!("{}", highlighted);
    }
}
