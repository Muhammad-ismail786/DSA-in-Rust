
use std::collections::HashMap;

impl Solution {
    pub fn is_scramble(s1: String, s2: String) -> bool {

        fn solve(
            a: &str,
            b: &str,
            memo: &mut HashMap<(String, String), bool>
        ) -> bool {

            // Case 1: Both strings are equal
            if a == b {
                return true;
            }

            // Case 2: Different lengths
            if a.len() != b.len() {
                return false;
            }

            // Case 3: Check character frequencies
            let mut count = [0i32; 26];

            for (x, y) in a.bytes().zip(b.bytes()) {
                count[(x - b'a') as usize] += 1;
                count[(y - b'a') as usize] -= 1;
            }

            if count.iter().any(|&x| x != 0) {
                return false;
            }

            // Case 4: Check memoization
            let key = (a.to_string(), b.to_string());

            if let Some(&result) = memo.get(&key) {
                return result;
            }

            let n = a.len();

            // Try every possible split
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
