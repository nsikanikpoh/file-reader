use std::io::{self, BufRead, BufReader};
use std::fs::{File};
use std::env;

fn  main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        let file_name = args[1].as_str();
        let file = File::open(file_name);
        match file {
            Ok(file) => {
                let buf = BufReader::new(file);
                for line in buf.lines() {
                    match line {
                        Ok(lin) => println!("{}", lin),
                        Err(err) => panic!("Could not read line {}", err)
                    }
                }
            },
            Err(error) => {
                match error.kind() {
                    io::ErrorKind::NotFound => panic!("File not found {}", error),
                    io::ErrorKind::PermissionDenied => panic!("Permmission denied {}", error),
                    _ => panic!("Problem opening file {}", error),
                }
            }
        }
    } else {
        panic!("No file name provided!");
    }


}