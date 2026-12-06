# 76. Minimum Window Substring

## Intuition

We need to find the smallest substring in `s` that contains all characters of `t`, including duplicate characters.

We can solve this problem using the **Sliding Window** technique with two pointers (`left` and `right`).

## Approach

1. Create a frequency array of size 128 to store character frequencies of `t`.
2. Initialize two pointers, `left` and `right`, to maintain the current window.
3. Expand the window by moving `right` and decrease the frequency of the current character.
4. If the current character is required, decrease `required`.
5. When `required == 0`, the current window contains all characters of `t`.
6. Move `left` forward to shrink the window and find the smallest valid substring.
7. Update the minimum window whenever a smaller valid substring is found.
8. Return the minimum substring. If no valid window exists, return an empty string.

## Complexity

- **Time Complexity:** \(O(m+n)\)
  - `m` is the length of `s`.
  - `n` is the length of `t`.
  - Both pointers traverse the string at most once.

- **Space Complexity:** \(O(1)\)
  - We use a fixed-size frequency array of 128 characters.

---

## Rust — LeetCode Solution

```rust
impl Solution {
    pub fn min_window(s: String, t: String) -> String {
        if s.len() < t.len() {
            return String::new();
        }

        let s = s.as_bytes();
        let t = t.as_bytes();

        let mut freq = [0i32; 128];

        for &ch in t {
            freq[ch as usize] += 1;
        }

        let mut left = 0;
        let mut required = t.len();

        let mut min_length = usize::MAX;
        let mut start = 0;

        for right in 0..s.len() {
            if freq[s[right] as usize] > 0 {
                required -= 1;
            }

            freq[s[right] as usize] -= 1;

            while required == 0 {
                let window_length = right - left + 1;

                if window_length < min_length {
                    min_length = window_length;
                    start = left;
                }

                freq[s[left] as usize] += 1;

                if freq[s[left] as usize] > 0 {
                    required += 1;
                }

                left += 1;
            }
        }

        if min_length == usize::MAX {
            return String::new();
        }

        String::from_utf8(s[start..start + min_length].to_vec()).unwrap()
    }
}
```

## Example

**Input:**

```text
s = "ADOBECODEBANC"
t = "ABC"
```

**Output:**

```text
"BANC"
```

**Explanation:**

The smallest substring containing all characters `A`, `B`, and `C` is `"BANC"`.

---

**Technique:** Sliding Window + Two Pointers + Frequency Array
