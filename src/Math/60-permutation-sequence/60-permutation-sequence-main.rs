
use std::io;

fn get_permutation(n: i32, k: i32) -> String {

    let mut nums: Vec<i32> = (1..=n).collect();

    let mut fact = 1;

    // Calculate factorial of (n-1)
    for i in 1..n {
        fact *= i;
    }

    // Convert k into zero-based indexing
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

fn main() {

    let mut input = String::new();

    println!("Enter n and k:");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let values: Vec<i32> = input
        .split_whitespace()
        .map(|x| x.parse().expect("Invalid number"))
        .collect();

    let n = values[0];
    let k = values[1];

    let result = get_permutation(n, k);

    println!("Kth Permutation: {}", result);
}
