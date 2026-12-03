
# 60. Permutation Sequence

**Difficulty:** Hard

**Topics:** Math, Combinatorics

**Language:** Rust

## Intuition

Instead of generating all possible permutations, we directly find the kth permutation using factorial mathematics.

Each position has a fixed number of possible permutations. We use factorial to determine which number should be selected at each position.

## Approach

1. Create a vector containing numbers from 1 to n.
2. Calculate the factorial of (n-1).
3. Convert k into zero-based indexing by subtracting 1.
4. Divide k by factorial to find the index of the next digit.
5. Convert the selected number into a string and add it to the answer.
6. Remove the selected number from the vector using remove().
7. Update k using the modulo operator.
8. Divide factorial by the remaining vector size.
9. Repeat until all numbers are selected.

## Complexity

- **Time Complexity:** O(n²) — Removing elements from a vector requires shifting elements.
- **Space Complexity:** O(n) — We use a vector to store numbers and a string for the result.

## Example

**Input:**
```text
n = 3, k = 3
```

**Output:**
```text
"213"
```

## Code

```rust
impl Solution {
    pub fn get_permutation(n: i32, k: i32) -> String {

        let mut nums: Vec<i32> = (1..=n).collect();

        let mut fact = 1;

        for i in 1..n {
            fact *= i;
        }

        let mut k = k - 1;

        let mut ans = String::new();

        while !nums.is_empty() {

            let index = (k / fact) as usize;

            ans.push_str(&nums[index].to_string());

            nums.remove(index);

            if nums.is_empty() {
                break;
            }

            k %= fact;

            fact /= nums.len() as i32;
        }

        ans
    }
}
```
