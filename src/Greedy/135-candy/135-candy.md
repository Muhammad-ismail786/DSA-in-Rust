
# 135. Candy

## Intuition

We need to distribute candies to children based on their ratings while following two rules:

1. Every child must receive at least one candy.
2. A child with a higher rating than their neighbor must receive more candies.

We need to find the minimum total number of candies.

We can solve this problem using a Two-Pass Greedy Algorithm.

## Approach

1. Initialize a `candies` vector with `1` for every child.
2. **Left to Right:** If the current child's rating is greater than the previous child's rating, give the current child one more candy than the previous child.
3. **Right to Left:** If the current child's rating is greater than the next child's rating, update the candies using `.max()` to preserve the previous assignment.
4. Calculate and return the total number of candies using `.iter().sum()`.

## Complexity

- Time complexity:
  $$O(n)$$

- Space complexity:
  $$O(n)$$

## Code

```rust
impl Solution {
    pub fn candy(ratings: Vec<i32>) -> i32 {
        let n = ratings.len();

        let mut candies = vec![1; n];

        // First pass: Left to Right
        for i in 1..n {
            if ratings[i] > ratings[i - 1] {
                candies[i] = candies[i - 1] + 1;
            }
        }

        // Second pass: Right to Left
        for i in (0..n.saturating_sub(1)).rev() {
            if ratings[i] > ratings[i + 1] {
                candies[i] = candies[i].max(candies[i + 1] + 1);
            }
        }

        // Calculate total candies
        candies.iter().sum()
    }
}
```
