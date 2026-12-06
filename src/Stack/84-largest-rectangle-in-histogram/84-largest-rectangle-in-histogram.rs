
fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
    let mut stack: Vec<usize> = Vec::new();
    let n = heights.len();
    let mut max_area = 0;

    for i in 0..=n {
        let current_height = if i == n { 0 } else { heights[i] };

        while !stack.is_empty()
            && heights[*stack.last().unwrap()] > current_height
        {
            let top = stack.pop().unwrap();
            let height = heights[top];

            let width: usize;

            if stack.is_empty() {
                width = i;
            } else {
                width = i - stack.last().unwrap() - 1;
            }

            let area = height * width as i32;
            max_area = max_area.max(area);
        }

        if i < n {
            stack.push(i);
        }
    }

    max_area
}

fn main() {
    let heights = vec![2, 1, 5, 6, 2, 3];

    let result = largest_rectangle_area(heights);

    println!("Largest Rectangle Area: {}", result);
}
