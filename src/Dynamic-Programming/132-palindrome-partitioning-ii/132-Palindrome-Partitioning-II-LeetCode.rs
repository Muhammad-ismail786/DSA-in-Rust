
impl Solution {
    pub fn min_cut(s: String) -> i32 {
        let bytes = s.as_bytes();
        let n = bytes.len();

        let mut palindrome = vec![vec![false; n]; n];
        let mut dp = vec![0; n];

        for i in 0..n {
            dp[i] = i as i32;

            for j in 0..=i {
                if bytes[j] == bytes[i]
                    && (i - j <= 2 || palindrome[j + 1][i - 1])
                {
                    palindrome[j][i] = true;

                    if j == 0 {
                        dp[i] = 0;
                    } else {
                        dp[i] = dp[i].min(dp[j - 1] + 1);
                    }
                }
            }
        }

        dp[n - 1]
    }
}
