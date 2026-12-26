
# 214. Shortest Palindrome | KMP Algorithm | Rust

## Intuition

The goal is to convert the given string into the shortest possible palindrome by adding characters only at the beginning.

We can use the KMP (Knuth-Morris-Pratt) algorithm to efficiently find the longest palindromic prefix.

By reversing the original string and combining it with the original string using a separator (`#`), we can calculate the LPS (Longest Prefix Suffix) array.

The last value of the LPS array gives us the length of the longest palindromic prefix.

We reverse the remaining characters and prepend them to the original string to obtain the shortest palindrome.

## Approach

1. Create a reversed copy of the original string.
2. Build a combined string using `s + "#" + reverse(s)`.
3. Convert the combined string into bytes for efficient indexing.
4. Initialize an LPS array with zeros.
5. Calculate the LPS array using the KMP algorithm.
6. Get the longest palindromic prefix length from the last element of the LPS array.
7. Extract the remaining characters from the original string.
8. Reverse the remaining characters.
9. Prepend them to the original string and return the result.

## Complexity

- **Time complexity:** O(n) — Reversing the string, constructing the combined string, calculating the LPS array, and building the result take linear time.

- **Space complexity:** O(n) — The reversed string, combined string, and LPS array require linear extra space.

## Code

```rust
impl Solution {
    pub fn shortest_palindrome(s: String) -> String {
        let rev: String = s.chars().rev().collect();

        let combined = format!("{}#{}", s, rev);
        let bytes = combined.as_bytes();

        let mut lps = vec![0; bytes.len()];

        let mut length = 0;
        let mut i = 1;

        while i < bytes.len() {
            if bytes[i] == bytes[length] {
                length += 1;
                lps[i] = length;
                i += 1;
            } else {
                if length != 0 {
                    length = lps[length - 1];
                } else {
                    lps[i] = 0;
                    i += 1;
                }
            }
        }

        let longest_palindrome = lps[bytes.len() - 1];

        let remaining: String = s[longest_palindrome..]
            .chars()
            .rev()
            .collect();

        remaining + &s
    }
}
```
