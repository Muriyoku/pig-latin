use std::io; 
fn main() {
    let mut word: String = String::new();

    io::stdin().read_line(&mut word).expect("An error occured");
    word = word.trim().to_string();
    
    let vowals: Vec<&'static str> = vec!["a","e", "i", "o","u"]; 
    let first_char = &word[0..1];
    let mut flow_control: u32 = 0; 

    for char in vowals {
        flow_control += 1; 

        if first_char == char {
            let word = format!("{word}-hay");

            print!("vowal: {}", word);

            break;
        } else {
            if flow_control == 5 {
                let char_idx = get_first_char(&word);
                let char_removed = word.remove(char_idx);
                
                let word = format!("{word}-{char_removed}ay");

                print!("consonant - {}", word);

                break; 
            };
        };
    };
}

fn get_first_char(word: &str) -> usize {
    let byte_index: Option<(usize, char)> = word.char_indices().nth(0);
    return byte_index.unwrap().0;
}