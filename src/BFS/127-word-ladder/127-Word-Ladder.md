# LeetCode 127: Word Ladder (Rust)

## Intuition

We need to find the shortest transformation sequence from `begin_word` to `end_word`.

We can use **Breadth-First Search (BFS)** because BFS explores all possible transformations level by level and guarantees the shortest path in an unweighted graph.

Each word represents a node, and two words are connected if they differ by exactly one character.

## Approach

1. Store all dictionary words in a `HashSet` for fast lookup.
2. Check if `end_word` exists in the dictionary. If not, return `0`.
3. Initialize a `VecDeque` queue with `begin_word` and step count `1`.
4. Use a `visited` HashSet to avoid processing the same word multiple times.
5. For each word:
   - Convert the word into a mutable byte array.
   - Change each character from `b'a'` to `b'z'`.
   - Generate a new word.
   - Check whether the new word exists in the dictionary and has not been visited.
   - If valid, add it to the queue with `steps + 1`.
6. If the current word equals `end_word`, return the number of steps.
7. If no transformation is possible, return `0`.

## Complexity

- Time complexity: \(O(N \times L^2 \times 26)\)

- Space complexity: \(O(N \times L)\)

Where:
- `N` = Number of words in `word_list`.
- `L` = Length of each word.
- `26` = Number of lowercase English letters.

Note: Cloning the byte array and converting it into a String takes \(O(L)\) time for each generated word.

## Code

```rust
use std::collections::{HashSet, VecDeque};

impl Solution {
    pub fn ladder_length(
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
}
```
