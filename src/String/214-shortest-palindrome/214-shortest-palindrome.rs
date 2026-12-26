
fn shortest_palindrome_runnable(s: String) -> String {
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

fn main() {
    let test_cases = vec![
        ("aacecaaa", "aaacecaaa"),
        ("abcd", "dcbabcd"),
        ("a", "a"),
        ("", ""),
        ("abb", "bbabb"),
    ];

    for (i, (input, expected)) in test_cases.iter().enumerate() {
        let result = shortest_palindrome_runnable(input.to_string());

        let status = if result == *expected {
            "PASSED"
        } else {
            "FAILED"
        };

        println!("Test Case {}: {}", i + 1, status);
        println!("Input: {:?}", input);
        println!("Output: {:?}", result);
        println!("Expected: {:?}", expected);
        println!("------------------------");
    }
}
