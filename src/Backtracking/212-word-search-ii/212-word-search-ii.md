
# 212. Word Search II — Trie + DFS + Backtracking

## Intuition

We need to find multiple words inside a 2D character board.

Searching every word independently using DFS would repeat many operations.

To optimize the search, we use a Trie (Prefix Tree).

A Trie stores words by their prefixes, allowing us to search for multiple words simultaneously.

## Approach

1. Build a Trie using all given words.
2. Start DFS from every cell in the board.
3. Check whether the current character exists in the Trie.
4. If it does not exist, stop exploring that path.
5. Mark the current cell as visited using `'#'`.
6. If a complete word is found, add it to the result.
7. Explore all four directions:
   - Up
   - Down
   - Left
   - Right
8. Restore the original character using backtracking.
9. Use `word.take()` to remove a found word from the Trie and avoid duplicate results.

## Complexity

Let:

- `S` = Total number of characters in all words.
- `m` = Number of board rows.
- `n` = Number of board columns.
- `L` = Maximum length of a word.
- `K` = Total characters in the resulting words.

### Time Complexity

`O(S + m * n * 4 * 3^(L - 1))`

- Building the Trie takes `O(S)`.
- DFS starts from every board cell.
- After the first move, there are at most three possible directions because we cannot revisit the previous cell.

### Space Complexity

`O(S + L + K)`

- Trie requires `O(S)` space.
- DFS recursion requires up to `O(L)` space.
- Result storage requires `O(K)` space.

## Code

See `212-word-search-ii-leetcode.rs` for the Rust LeetCode solution.
