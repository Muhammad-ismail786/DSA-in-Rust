
use std::collections::{HashMap, HashSet, VecDeque};

struct Solution;

impl Solution {
    fn dfs(
        word: &str,
        begin_word: &str,
        parents: &HashMap<String, Vec<String>>,
        path: &mut Vec<String>,
        ans: &mut Vec<Vec<String>>,
    ) {
        if word == begin_word {
            let mut result = path.clone();
            result.reverse();
            ans.push(result);
            return;
        }

        if let Some(parent_list) = parents.get(word) {
            for parent in parent_list {
                path.push(parent.clone());

                Self::dfs(
                    parent,
                    begin_word,
                    parents,
                    path,
                    ans,
                );

                path.pop();
            }
        }
    }

    pub fn find_ladders(
        begin_word: String,
        end_word: String,
        word_list: Vec<String>,
    ) -> Vec<Vec<String>> {
        let mut parents: HashMap<String, Vec<String>> = HashMap::new();
        let mut ans: Vec<Vec<String>> = Vec::new();

        if begin_word == end_word {
            return vec![vec![begin_word]];
        }

        let dict: HashSet<String> = word_list.into_iter().collect();

        if !dict.contains(&end_word) {
            return ans;
        }

        let mut queue = VecDeque::new();
        queue.push_back(begin_word.clone());

        let mut visited = HashSet::new();
        visited.insert(begin_word.clone());

        let mut found = false;

        while !queue.is_empty() && !found {
            let level_size = queue.len();
            let mut level_visited = HashSet::new();

            for _ in 0..level_size {
                let current = queue.pop_front().unwrap();

                let mut chars: Vec<char> = current.chars().collect();

                for i in 0..chars.len() {
                    let original = chars[i];

                    for c in b'a'..=b'z' {
                        let new_char = c as char;

                        if new_char == original {
                            continue;
                        }

                        chars[i] = new_char;

                        let next_word: String = chars.iter().collect();

                        if dict.contains(&next_word)
                            && !visited.contains(&next_word)
                        {
                            parents
                                .entry(next_word.clone())
                                .or_default()
                                .push(current.clone());

                            if level_visited.insert(next_word.clone()) {
                                if next_word == end_word {
                                    found = true;
                                } else {
                                    queue.push_back(next_word);
                                }
                            }
                        }
                    }

                    chars[i] = original;
                }
            }

            visited.extend(level_visited);
        }

        if found {
            let mut path = vec![end_word.clone()];

            Self::dfs(
                &end_word,
                &begin_word,
                &parents,
                &mut path,
                &mut ans,
            );
        }

        ans
    }
}

fn main() {
    let begin_word = "hit".to_string();
    let end_word = "cog".to_string();

    let word_list = vec![
        "hot".to_string(),
        "dot".to_string(),
        "dog".to_string(),
        "lot".to_string(),
        "log".to_string(),
        "cog".to_string(),
    ];

    let result = Solution::find_ladders(
        begin_word,
        end_word,
        word_list,
    );

    for path in result {
        println!("{}", path.join(" -> "));
    }
}
