// you'll need these two imports to read input form the user
use std::io;
use std::io::Write;

fn main() {
    let words: [&str; 10] = ["cargo", "crate", "borrowing", "ownership", "trait",
    "lifetime", "macro", "pattern", "slice", "unsafe"];
    let word = words[0];
    let mut display: String = String::with_capacity(word.len());
    for _i in 0..word.len() {
        display.insert(_i, '-');
    }
    //println!("{}", word);
    //println!("{}", display);
    let mut guesses = 10;

    println!("Welcome to Rusty Hangman!");
    while guesses > 0 {
        println!("The word so far is {}", display);
        println!("You have {} guesses left", guesses);
        print!("Please guess a letter: ");
        io::stdout().flush().expect("Error flushing stdout.");
        let mut guess = String::new();
        io::stdin().read_line(& mut guess).expect("Error reading line.");
        let guess_char;
        let mut found: bool = false;
        match guess.chars().next() {
            Some(c) => {
                guess_char = c;
            },
            None => {
                println!("Error reading line.");
                return;
            }
        }
        for _i in 0..word.len() {
            match word.chars().nth(_i) {
                Some(c) => {
                    if c == guess_char {
                        found = true;
                        display.replace_range(_i.._i+1, &guess_char.to_string());
                    }
                },
                None => {
                    continue;
                }
            }
        }
        if !found {
            println!("Sorry, that letter is not in the word.")
        }
        if display == word {
            println!("You guessed it! The word was: {}", word);
            return;
        }
        println!("");
        guesses -= 1;
    }
    println!("Sorry, you ran out of guesses!");
}
