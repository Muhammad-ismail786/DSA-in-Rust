
use std::collections::HashMap;

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }

    a
}

fn max_points(points: Vec<Vec<i32>>) -> i32 {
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

            // Normalize slope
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

fn main() {
    let points1 = vec![
        vec![1, 1],
        vec![2, 2],
        vec![3, 3],
    ];

    let points2 = vec![
        vec![1, 1],
        vec![3, 2],
        vec![5, 3],
        vec![4, 1],
        vec![2, 3],
        vec![1, 4],
    ];

    println!("Example 1 Output: {}", max_points(points1));
    println!("Example 2 Output: {}", max_points(points2));
}
