
struct Solution;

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

fn main() {
    let matrix1 = vec![
        vec!['1', '0', '1', '0', '0'],
        vec!['1', '0', '1', '1', '1'],
        vec!['1', '1', '1', '1', '1'],
        vec!['1', '0', '0', '1', '0'],
    ];

    let matrix2 = vec![
        vec!['0'],
    ];

    let matrix3 = vec![
        vec!['1'],
    ];

    println!(
        "Test Case 1: {}",
        Solution::maximal_rectangle(matrix1)
    );

    println!(
        "Test Case 2: {}",
        Solution::maximal_rectangle(matrix2)
    );

    println!(
        "Test Case 3: {}",
        Solution::maximal_rectangle(matrix3)
    );
}
