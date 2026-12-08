# 87. Scramble String

**Difficulty:** Hard

**Topics:** String, Recursion, Dynamic Programming, Memoization

**Language:** Rust

## Intuition

We need to check whether `s2` can be obtained by recursively splitting and swapping the substrings of `s1`.

We use **Recursion + Memoization (Dynamic Programming)** to solve this problem.

At every possible splitting position, we have two choices:

1. **Without Swapping:** Keep both substrings in their original order.
2. **With Swapping:** Swap the two substrings.

If either possibility produces a valid scramble string, return `true`.

We also use a HashMap to store previously calculated results and avoid repeated calculations.

## Approach

1. If both strings are equal, return `true`.
2. Check whether both strings have the same length.
3. Compare character frequencies. If they are different, return `false`.
4. Create a memoization key using both strings.
5. If the result already exists in the HashMap, return the stored result.
6. Try every possible splitting position from `1` to `n - 1`.
7. Check both possibilities:
   - Without swapping.
   - With swapping.
8. If either possibility returns `true`, store and return `true`.
9. If no splitting works, store and return `false`.

## Complexity

- **Time complexity:** Approximately \(O(n^4)\), considering recursive states, splitting operations and substring comparisons.
- **Space complexity:** \(O(n^3)\) for memoization and recursion-related storage.

## Code

```rust
use std::collections::HashMap;

impl Solution {
    pub fn is_scramble(s1: String, s2: String) -> bool {

        fn solve(
            a: &str,
            b: &str,
            memo: &mut HashMap<(String, String), bool>
        ) -> bool {

            if a == b {
                return true;
            }

            if a.len() != b.len() {
                return false;
            }

            let mut count = [0i32; 26];

            for (x, y) in a.bytes().zip(b.bytes()) {
                count[(x - b'a') as usize] += 1;
                count[(y - b'a') as usize] -= 1;
            }

            if count.iter().any(|&x| x != 0) {
                return false;
            }

            let key = (a.to_string(), b.to_string());

            if let Some(&result) = memo.get(&key) {
                return result;
            }

            let n = a.len();

            for i in 1..n {

                // Without swapping
                let without_swap =
                    solve(&a[..i], &b[..i], memo) &&
                    solve(&a[i..], &b[i..], memo);

                if without_swap {
                    memo.insert(key, true);
                    return true;
                }

                // With swapping
                let with_swap =
                    solve(&a[..i], &b[n-i..], memo) &&
                    solve(&a[i..], &b[..n-i], memo);

                if with_swap {
                    memo.insert(key, true);
                    return true;
                }
            }

            memo.insert(key, false);
            false
        }

        let mut memo = HashMap::new();

        solve(&s1, &s2, &mut memo)
    }
}
```

## Example 1

**Input:**
```text
s1 = "great"
s2 = "rgeat"
```

**Output:**
```text
true
```

## Example 2

**Input:**
```text
s1 = "abcde"
s2 = "caebd"
```

**Output:**
```text
false
```

## Example 3

**Input:**
```text
s1 = "a"
s2 = "a"
```

**Output:**
```text
true
```
