use std::fs::File;
use std::io::{self, BufRead, Write, stdin};
use std::collections::HashMap;
use std::fs::OpenOptions;
// use std::io::Write;

/**
 * Authors: Ben Roberts and Davis Brooks
 * Description: Bible lookup program implemented in Rust 
 * Date: 12/7/2026
 * limitations: Pretty print breaks if a word exceeds 80 characters.
 */

fn main() {
    
    let mut output_file = OpenOptions::new()
                                    .create(true)
                                    .append(true)
                                    .open("verses.txt")
                                    .expect("Should open file fine");

    let mut abbreviations = HashMap::new();
    let abb_iter = read_lines("Bible_Abbreviations.csv").unwrap();

    for line in abb_iter.map_while(Result::ok) {
        let (a, b) = line.split_once(',').unwrap();
        abbreviations.insert(a.to_string(), b.to_string());
    }

    let mut continue_input = "Y".to_string();

    while continue_input.chars().nth(0).unwrap() == 'Y' {
        
        // Read in the verse reference
        println!("Please enter the verse you'd like");
        let mut book = capitalize(input_string("The book: "));
        let chapter = input_string("The chapter: ");
        let mut chapter_type = "NOT A CHAPTER";
        let verse = input_string("The verse: ");
        let mut verse_text = "".to_string();

        //Turn the verse into an integer
        let verse_int_cast = verse.parse();
        let verse_int : i32;
        match verse_int_cast {
            Ok(n) => verse_int = n,
            Err(_) => verse_int = -1
        }

        let bible_iter = read_lines("Bible.txt").unwrap();

        let mut book_found = false;
        let mut chapter_found = false;
        let mut verse_found = false;

        book = convert_book(&abbreviations, &book).to_uppercase();

        for line in bible_iter.map_while(Result::ok) {

            // Check if the verse doesn't exist
            if chapter_found && (verse_int < 1 || line == "") {
                break;
            }
            // Check if the chapter doesn't exist
            if book_found && text_in_text(vec!["THE BOOK OF"], &line) {
                break;
            }

            // Search for the book, then chapter, then verse
            if text_in_text(vec![&format!("THE BOOK OF {book}")], &line) {
                book = (&line[12..]).trim().to_string().clone();
                book_found = true;

                if text_in_text(vec![&format!("PSALMS")], &book) {
                    chapter_type = "PSALM";
                }
                else {
                    chapter_type = "CHAPTER";
                }
            }
            if book_found && text_in_text(vec![&format!("{chapter_type} {chapter}")], &line) {
                chapter_found = true;
            }
            if chapter_found && verse != "" && text_in_text(vec![&format!("{verse}")], &line[..verse.len()]) {
                verse_found = true;
                let slice:&str = &line;
                writeln!(output_file, "{book} {chapter}:{slice}").unwrap();
                verse_text = pretty_print(line);
                break;
            }
        }

        let output;

        // Decide the output depending on how much of the reference was found
        if verse_found {
            output = format!("{book} {chapter}:{verse_text}");
        }
        else if chapter_found {
            output = format!("Chapter {chapter} of {book} doesn't have verse {verse}.");
        }
        else if book_found {
            output = format!("Chapter {chapter} doesn't exist in {book}.");
        }
        else {
            output = format!("The book of '{book}' is not in the Bible.");
        }
        println!("{output}");
        
        continue_input = capitalize(input_string("Would you like to search again (Y/N)? "));
    }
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
    buffer.trim().to_string()
}

// Capitalizes a given string
fn capitalize(string: String) -> String {

    let mut v: Vec<char> = string.chars().collect();
    for i in 0..v.len() {
        v[i] = v[i].to_uppercase().nth(0).unwrap();
    }
    let capitilized_str = v.into_iter().collect();
    capitilized_str
}

// Checks if any of the strings in a vector is contained in a string
fn text_in_text(strings: Vec<&str>, text: &str) -> bool {
    
    let mut contains_text = false;

    for string in strings.iter() {
        if text.contains(string) {
            contains_text = true;
        }
    }

    contains_text
}

// Pretty Prints the text
fn pretty_print(text: String) -> String {
    let mut new_text = vec![""];
    let mut first = 0;
    let mut last = 80; 

    while text.len() >= last {
        let index = text[first..last].rfind(" ").unwrap() + first;

        new_text.push(&text[first..index]);
        first = index;
        last = index + 80;
    }

    if new_text.len() < 2 {
        return text;
    }

    new_text.push(&text[first..]);

    let to_return = new_text[1..].join("\n");

    to_return
}

// Read the abbreviations into memory
fn convert_book(abbreviations: &HashMap<String, String>, input_book: &str) -> String {
    for (key, val) in abbreviations.iter() {
        if key.to_uppercase().contains("THE BOOK OF {input_book}") {
            return val.to_string();
        }
    }
    return input_book.to_string();
}