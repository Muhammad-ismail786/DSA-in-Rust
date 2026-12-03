
impl Solution {
    pub fn get_permutation(n: i32, k: i32) -> String {

        let mut nums: Vec<i32> = (1..=n).collect();

        let mut fact = 1;

        // Step 1: Calculate factorial of (n-1)
        for i in 1..n {
            fact *= i;
        }

        // Step 2: Convert k into zero-based indexing
        let mut k = k - 1;

        let mut ans = String::new();

        // Step 3: Find each digit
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
