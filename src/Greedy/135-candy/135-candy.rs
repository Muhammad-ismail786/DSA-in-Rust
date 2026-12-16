
fn candy(ratings: Vec<i32>) -> i32 {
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

fn main() {
    let ratings1 = vec![1, 0, 2];
    let ratings2 = vec![1, 2, 2];

    println!("Example 1: {}", candy(ratings1));
    println!("Example 2: {}", candy(ratings2));
}
