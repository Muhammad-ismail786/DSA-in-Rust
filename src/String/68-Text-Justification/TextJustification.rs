
fn full_justify(words: Vec<String>, max_width: i32) -> Vec<String> {
    let max_width = max_width as usize;
    let mut result = Vec::new();
    let mut i = 0;
    let n = words.len();

    while i < n {
        let mut j = i;
        let mut total_chars = 0;

        while j < n
            && total_chars + words[j].len() + (j - i) <= max_width
        {
            total_chars += words[j].len();
            j += 1;
        }

        let word_count = j - i;
        let spaces = max_width - total_chars;
        let mut line = String::new();

        if j == n || word_count == 1 {
            for k in i..j {
                line.push_str(&words[k]);

                if k < j - 1 {
                    line.push(' ');
                }
            }

            while line.len() < max_width {
                line.push(' ');
            }
        } else {
            let gaps = word_count - 1;
            let spaces_per_gap = spaces / gaps;
            let extra_spaces = spaces % gaps;

            for k in i..j - 1 {
                line.push_str(&words[k]);

                let mut current_spaces = spaces_per_gap;

                if k - i < extra_spaces {
                    current_spaces += 1;
                }

                for _ in 0..current_spaces {
                    line.push(' ');
                }
            }

            line.push_str(&words[j - 1]);
        }

        result.push(line);
        i = j;
    }

    result
}

fn main() {
    let words = vec![
        "This", "is", "an", "example",
        "of", "text", "justification."
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let max_width = 16;

    let result = full_justify(words, max_width);

    for line in result {
        println!("|{}|", line);
    }
}
