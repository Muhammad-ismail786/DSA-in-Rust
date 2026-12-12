
# Intuition

We need to find all shortest transformation sequences from `begin_word` to `end_word`.

Each transformation can change only one character, and the resulting word must exist in `word_list`.

We use BFS (Breadth-First Search) because BFS explores words level by level and helps us find the shortest transformation sequences.

To find all shortest paths, we store all possible parents of each word in a HashMap.

After BFS, we use DFS (Depth-First Search) with backtracking to generate all shortest transformation sequences.

# Approach

1. Convert `word_list` into a `HashSet` for fast word lookup.

2. Check whether `end_word` exists in the dictionary. If not, return an empty vector.

3. Start BFS using a `VecDeque`, beginning with `begin_word`.

4. Generate neighboring words by changing one character at a time from `'a'` to `'z'`.

5. If a generated word exists in the dictionary and has not been visited in a previous level:
   - Store the current word as its parent in the HashMap.
   - Add the generated word to `level_visited`.
   - Add it to the queue only once per level.

6. Update the `visited` set after processing the entire current level. This preserves all possible parents from the same level.

7. Stop BFS after completely processing the level in which `end_word` is found.

8. Use DFS to move backward from `end_word` to `begin_word` through the stored parents.

9. Use backtracking to explore every possible shortest path.

10. Reverse each path and add it to the final answer.

# Complexity

- Time complexity:
  - BFS: `O(N * 26 * L^2)`
  - DFS: `O(P * D * L)`
  - Total: `O(N * 26 * L^2 + P * D * L)`

- Space complexity:
  - Auxiliary space: `O(N * L + E * L + D * L)`
  - Output space: `O(P * D * L)`

Where:
- `N` = Number of words in the dictionary.
- `L` = Length of each word.
- `E` = Number of parent relationships.
- `P` = Number of shortest transformation sequences.
- `D` = Length of a shortest transformation sequence.

# Code

```rust
use std::collections::{HashMap, HashSet, VecDeque};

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
        let mut ans = Vec::new();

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
```
