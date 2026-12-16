
use std::collections::HashSet;

fn solve(
    s: &str,
    start: usize,
    word_set: &HashSet<String>,
    memo: &mut Vec<Option<Vec<String>>>,
) -> Vec<String> {
    if start == s.len() {
        return vec![String::new()];
    }

    if let Some(cached) = &memo[start] {
        return cached.clone();
    }

    let mut result = Vec::new();

    for end in start + 1..=s.len() {
        let word = &s[start..end];

        if word_set.contains(word) {
            let suffixes = solve(s, end, word_set, memo);

            for suffix in suffixes {
                if suffix.is_empty() {
                    result.push(word.to_string());
                } else {
                    result.push(format!("{} {}", word, suffix));
                }
            }
        }
    }

    memo[start] = Some(result.clone());

    result
}

fn word_break(s: String, word_dict: Vec<String>) -> Vec<String> {
    let word_set: HashSet<String> = word_dict.into_iter().collect();

    let mut memo = vec![None; s.len()];

    solve(&s, 0, &word_set, &mut memo)
}

fn main() {
    let s = String::from("catsanddog");

    let word_dict = vec![
        String::from("cat"),
        String::from("cats"),
        String::from("and"),
        String::from("sand"),
        String::from("dog"),
    ];

    let result = word_break(s, word_dict);

    println!("Possible sentences:");

    for sentence in result {
        println!("{}", sentence);
    }
}
