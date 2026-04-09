use std::collections::HashMap;

fn most_frequent_word(text: &str) -> (String, usize) {
    let mut counts = HashMap::new();
    
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut max_word = "";
    let mut max_count = 0;

    for (word, count) in counts {
        if count > max_count {
            max_word = word;
            max_count = count;
        }
    }
    (max_word.to_string(), max_count)
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the quick brown fox";
    let (word, count) = most_frequent_word(text);
    println!("Most frequent word: \"{}\" ({} times)", word, count);
}