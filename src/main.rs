fn main() {
    let s1= String::from("Red dead redemption 2");

    let word = first_word(&s1);

    println!("word: {word}");
    
    
}

fn first_word(s: &String) -> &str {
    let bytes= s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    &s
}