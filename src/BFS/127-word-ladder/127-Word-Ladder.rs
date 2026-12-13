
use std::collections::{HashSet, VecDeque};

fn ladder_length(
    begin_word: String,
    end_word: String,
    word_list: Vec<String>,
) -> i32 {
    let words: HashSet<String> = word_list.into_iter().collect();

    if !words.contains(&end_word) {
        return 0;
    }

    let mut queue: VecDeque<(String, i32)> = VecDeque::new();
    queue.push_back((begin_word.clone(), 1));

    let mut visited: HashSet<String> = HashSet::new();
    visited.insert(begin_word);

    while let Some((word, steps)) = queue.pop_front() {
        if word == end_word {
            return steps;
        }

        let mut chars = word.into_bytes();

        for i in 0..chars.len() {
            let original = chars[i];

            for ch in b'a'..=b'z' {
                chars[i] = ch;

                let next_word = String::from_utf8(chars.clone()).unwrap();

                if words.contains(&next_word) && !visited.contains(&next_word) {
                    visited.insert(next_word.clone());

                    queue.push_back((next_word, steps + 1));
                }
            }

            chars[i] = original;
        }
    }

    0
}

fn main() {
    let begin_word = String::from("hit");
    let end_word = String::from("cog");

    let word_list = vec![
        String::from("hot"),
        String::from("dot"),
        String::from("dog"),
        String::from("lot"),
        String::from("log"),
        String::from("cog"),
    ];

    let result = ladder_length(begin_word, end_word, word_list);

    println!("Shortest Transformation Length: {}", result);
}
