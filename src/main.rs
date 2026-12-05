use std::fs::File;
use std::io::{self, BufRead, Write, stdin};

fn main() {

    println!("Please enter the verse you'd like");
    let book = input_string("The book: ");
    let chapter = input_string("The chapter: ");
    let verse = input_string("The verse: ");

    println!("{book} {chapter}:{verse}");

    // Ensure the file path works
    let bible_iter = read_lines("Bible.txt").unwrap();

    //for line in bible_iter.map_while(Result::ok) {
    //}
    
}


// Returns an iterator for reading lines from a text file
fn read_lines(filename: &str) -> io::Result<io::Lines<io::BufReader<File>>> {

    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

// Reads a string from input
fn input_string(msg: &str) -> String {

    let mut buffer = String::new();

    print!("{msg}");
    io::stdout().flush().unwrap();
    stdin().read_line(&mut buffer).unwrap();
    buffer.pop();

    buffer
}
