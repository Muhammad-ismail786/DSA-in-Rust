
# 140. Word Break II | Backtracking + Memoization | Top-Down Dynamic Programming | Rust

## Intuition

We need to generate all possible sentences by splitting the given string into valid dictionary words.

At every position, we try different prefixes of the string.

If a prefix exists in the dictionary, we recursively solve the remaining substring.

We use memoization to store previously calculated results and avoid solving the same position repeatedly.

## Approach

1. Store all dictionary words in a `HashSet` for fast lookup.
2. Create a recursive function `solve(s, start)` to generate valid sentences from the current index.
3. Try every possible substring starting from the current position.
4. Check whether the substring exists in the dictionary.
5. If it exists, recursively find all valid sentences from the remaining substring.
6. Combine the current word with every valid suffix.
7. Store the generated sentences in `memo[start]`.
8. Use `Option<Vec<String>>` to distinguish between an uncomputed position and a position with no valid sentences.
9. Return `solve(s, 0)` to generate all possible sentences.

## Complexity

- Time complexity: Output-sensitive and can be exponential in the length of the string because the number of valid sentences can be exponential.
- Space complexity: O(n) auxiliary recursion and memoization states, excluding the memory required to store generated sentences. The output and memoized sentences can require exponential space.

## Code

```rust
use std::collections::HashSet;

impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> Vec<String> {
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

        let word_set: HashSet<String> = word_dict.into_iter().collect();

        let mut memo = vec![None; s.len()];

        solve(&s, 0, &word_set, &mut memo)
    }
}
```
