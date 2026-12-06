
fn min_window(s: String, t: String) -> String {
    if s.len() < t.len() {
        return String::new();
    }

    let s = s.as_bytes();
    let t = t.as_bytes();

    let mut freq = [0i32; 128];

    for &ch in t {
        freq[ch as usize] += 1;
    }

    let mut left = 0;
    let mut required = t.len();

    let mut min_length = usize::MAX;
    let mut start = 0;

    for right in 0..s.len() {
        if freq[s[right] as usize] > 0 {
            required -= 1;
        }

        freq[s[right] as usize] -= 1;

        while required == 0 {
            let window_length = right - left + 1;

            if window_length < min_length {
                min_length = window_length;
                start = left;
            }

            freq[s[left] as usize] += 1;

            if freq[s[left] as usize] > 0 {
                required += 1;
            }

            left += 1;
        }
    }

    if min_length == usize::MAX {
        return String::new();
    }

    String::from_utf8(s[start..start + min_length].to_vec()).unwrap()
}

fn main() {
    let s = String::from("ADOBECODEBANC");
    let t = String::from("ABC");

    let result = min_window(s.clone(), t.clone());

    println!("String s: {}", s);
    println!("String t: {}", t);
    println!("Minimum Window: {}", result);
}
