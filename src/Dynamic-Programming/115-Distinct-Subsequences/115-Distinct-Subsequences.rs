
fn num_distinct(s: String, t: String) -> i32 {
    let m = s.len();
    let n = t.len();

    let s = s.as_bytes();
    let t = t.as_bytes();

    let mut dp = vec![vec![0i64; n + 1]; m + 1];

    // Empty string can be formed in exactly one way
    for i in 0..=m {
        dp[i][0] = 1;
    }

    for i in 1..=m {
        for j in 1..=n {

            // Skip current character of s
            dp[i][j] = dp[i - 1][j];

            // If characters match, include it too
            if s[i - 1] == t[j - 1] {
                dp[i][j] += dp[i - 1][j - 1];
            }
        }
    }

    dp[m][n] as i32
}

fn main() {
    let s = String::from("rabbbit");
    let t = String::from("rabbit");

    println!("{}", num_distinct(s, t));
}
