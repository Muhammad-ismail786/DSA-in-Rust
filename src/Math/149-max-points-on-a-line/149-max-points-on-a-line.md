
# 149. Max Points on a Line

## Intuition

We need to find the maximum number of points that lie on the same straight line.

We can use the slope between two points to determine whether they lie on the same line. If multiple points have the same slope from a fixed starting point, they belong to the same straight line.

We use GCD (Greatest Common Divisor) to simplify the slope so equivalent slopes have the same representation.

## Approach

1. Iterate through each point and consider it as the starting point.
2. Calculate `dx` and `dy` between the starting point and every other point.
3. Use GCD to simplify the slope.
4. Normalize the slope to handle negative, horizontal, and vertical lines.
5. Store each normalized slope as a tuple in a HashMap.
6. Count the frequency of each slope.
7. Update the maximum number of points found on the same line.

Finally, return the maximum count.

## Complexity

- Time complexity: O(n² log C)

  We iterate through every pair of points and use GCD to normalize their slopes, where C represents the maximum coordinate difference.

- Space complexity: O(n)

  The HashMap stores at most n-1 different slopes for each starting point.

## Rust Code

```rust
use std::collections::HashMap;

impl Solution {
    pub fn max_points(points: Vec<Vec<i32>>) -> i32 {
        fn gcd(mut a: i32, mut b: i32) -> i32 {
            while b != 0 {
                let temp = b;
                b = a % b;
                a = temp;
            }

            a
        }

        let n = points.len();

        if n <= 2 {
            return n as i32;
        }

        let mut ans = 0;

        for i in 0..n {
            let mut slope_count: HashMap<(i32, i32), i32> = HashMap::new();
            let mut current_max = 0;

            for j in (i + 1)..n {
                let mut dx = points[j][0] - points[i][0];
                let mut dy = points[j][1] - points[i][1];

                let g = gcd(dx.abs(), dy.abs());

                dx /= g;
                dy /= g;

                if dx < 0 {
                    dx = -dx;
                    dy = -dy;
                }

                if dx == 0 {
                    dy = 1;
                }

                if dy == 0 {
                    dx = 1;
                }

                let slope = (dy, dx);

                let count = slope_count.entry(slope).or_insert(0);
                *count += 1;

                current_max = current_max.max(*count);
            }

            ans = ans.max(current_max + 1);
        }

        ans
    }
}
```
