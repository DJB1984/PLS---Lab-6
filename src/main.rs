use std::fs::File;
use std::io::{self, BufRead};

fn main() {

    // Ensure the file path works
    if let Ok(bible_iter) = read_lines("Bible.txt") {

        for line in bible_iter.map_while(Result::ok) {
            println!("{}", line);
        }
    }
    else {
        println!("there was an error!");
    }
}


fn read_lines(filename: &str) -> io::Result<io::Lines<io::BufReader<File>>> {

    println!("Creating iter");
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
