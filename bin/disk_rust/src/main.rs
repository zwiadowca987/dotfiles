use std::{env,fs};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    for arg in &args {
        let path = Path::new(arg);

        if path.is_dir() {
            println!("{arg} - Katalog");
        }
    }
}
