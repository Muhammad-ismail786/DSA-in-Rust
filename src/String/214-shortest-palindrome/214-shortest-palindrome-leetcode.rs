
impl Solution {
    pub fn shortest_palindrome(s: String) -> String {
        let rev: String = s.chars().rev().collect();

        let combined = format!("{}#{}", s, rev);
        let bytes = combined.as_bytes();

        let mut lps = vec![0; bytes.len()];

        let mut length = 0;
        let mut i = 1;

        while i < bytes.len() {
            if bytes[i] == bytes[length] {
                length += 1;
                lps[i] = length;
                i += 1;
            } else {
                if length != 0 {
                    length = lps[length - 1];
                } else {
                    lps[i] = 0;
                    i += 1;
                }
            }
        }

        let longest_palindrome = lps[bytes.len() - 1];

        let remaining: String = s[longest_palindrome..]
            .chars()
            .rev()
            .collect();

        remaining + &s
    }
}
