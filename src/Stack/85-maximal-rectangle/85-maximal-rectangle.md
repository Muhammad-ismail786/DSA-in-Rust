
# 85. Maximal Rectangle

## Intuition

We need to find the largest rectangle containing only 1s in a binary matrix.

We can solve this problem by converting each row into a histogram.

For every row:
- If the current cell is '1', increase its height.
- If the current cell is '0', reset its height to 0.
- Calculate the largest rectangle in the histogram.
- Update the maximum area.

We use a monotonic increasing stack to calculate the largest rectangle in each histogram.

## Approach

1. Check whether the matrix is empty.
2. Create a heights vector with the same number of columns.
3. Traverse each row of the matrix.
4. Update histogram heights:
   - For '1', increase the corresponding height.
   - For '0', reset the corresponding height to 0.
5. Use a monotonic increasing stack to calculate the largest rectangle area.
6. Update and return the maximum rectangle area.

### Histogram Calculation

For each histogram:
- Store indexes in an increasing monotonic stack.
- When the current height is smaller than the height at the stack's top, pop the index.
- Calculate the rectangle width and area.
- Update the maximum area.

We use an extra iteration with height 0 to process all remaining stack elements.

## Complexity

- Time complexity: O(rows * cols)
- Space complexity: O(cols)

Where:
- rows = number of rows in the matrix.
- cols = number of columns in the matrix.

## Code

```rust
impl Solution {
    fn largest_rectangle_area(heights: &[i32]) -> i32 {
        let mut stack: Vec<usize> = Vec::new();
        let mut max_area = 0;
        let n = heights.len();

        for i in 0..=n {
            let current_height = if i < n {
                heights[i]
            } else {
                0
            };

            while let Some(&top) = stack.last() {
                if heights[top] <= current_height {
                    break;
                }

                let height = heights[stack.pop().unwrap()];

                let width = if let Some(&new_top) = stack.last() {
                    i - new_top - 1
                } else {
                    i
                };

                let area = height * width as i32;
                max_area = max_area.max(area);
            }

            stack.push(i);
        }

        max_area
    }

    pub fn maximal_rectangle(matrix: Vec<Vec<char>>) -> i32 {
        if matrix.is_empty() || matrix[0].is_empty() {
            return 0;
        }

        let rows = matrix.len();
        let cols = matrix[0].len();

        let mut heights = vec![0; cols];
        let mut max_area = 0;

        for i in 0..rows {
            for j in 0..cols {
                if matrix[i][j] == '1' {
                    heights[j] += 1;
                } else {
                    heights[j] = 0;
                }
            }

            let area = Self::largest_rectangle_area(&heights);
            max_area = max_area.max(area);
        }

        max_area
    }
}
```

## Example

Input:

```text
matrix = [
  ["1","0","1","0","0"],
  ["1","0","1","1","1"],
  ["1","1","1","1","1"],
  ["1","0","0","1","0"]
]
```

Output:

```text
6
```

## Key Concepts

- Matrix
- Histogram
- Monotonic Stack
- Stack
- Dynamic Height
- Largest Rectangle in Histogram
