
struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    word: Option<String>,
}

impl TrieNode {
    fn new() -> Self {
        Self {
            children: std::array::from_fn(|_| None),
            word: None,
        }
    }
}

impl Solution {
    pub fn find_words(
        mut board: Vec<Vec<char>>,
        words: Vec<String>,
    ) -> Vec<String> {
        if board.is_empty() || board[0].is_empty() {
            return Vec::new();
        }

        let m = board.len();
        let n = board[0].len();

        // Build Trie
        let mut root = TrieNode::new();

        for word in words {
            let mut node = &mut root;

            for ch in word.chars() {
                let index = (ch as usize) - ('a' as usize);

                node = node.children[index]
                    .get_or_insert_with(|| Box::new(TrieNode::new()));
            }

            node.word = Some(word);
        }

        let mut result = Vec::new();

        // Start DFS from every cell
        for r in 0..m {
            for c in 0..n {
                Self::dfs(&mut board, r, c, &mut root, &mut result);
            }
        }

        result
    }

    fn dfs(
        board: &mut Vec<Vec<char>>,
        r: usize,
        c: usize,
        node: &mut TrieNode,
        result: &mut Vec<String>,
    ) {
        let ch = board[r][c];

        if ch == '#' {
            return;
        }

        let index = (ch as usize) - ('a' as usize);

        let Some(child) = node.children[index].as_mut() else {
            return;
        };

        board[r][c] = '#';

        if let Some(word) = child.word.take() {
            result.push(word);
        }

        let m = board.len();
        let n = board[0].len();

        if r > 0 {
            Self::dfs(board, r - 1, c, child, result);
        }

        if r + 1 < m {
            Self::dfs(board, r + 1, c, child, result);
        }

        if c > 0 {
            Self::dfs(board, r, c - 1, child, result);
        }

        if c + 1 < n {
            Self::dfs(board, r, c + 1, child, result);
        }

        // Restore original character
        board[r][c] = ch;
    }
}
