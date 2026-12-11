# 124. Binary Tree Maximum Path Sum

## Intuition

We need to find the maximum path sum in a binary tree. The path can start and end at any node; it does not need to pass through the root.

We use DFS recursion to calculate the maximum path sum from each node.

Negative path sums are ignored because they decrease the total sum. We use `max(0, value)` to ignore negative contributions.

## Approach

1. Use a recursive function `max_gain()` to calculate the maximum path sum from each node.
2. Calculate the maximum gain from the left subtree.
3. Calculate the maximum gain from the right subtree.
4. Calculate the current path sum using the current node and both subtree gains.
5. Update the variable `max_sum` if we find a larger path sum.
6. Return the current node value plus the maximum of the left and right gains.

We use `max_sum` to store the maximum path sum found so far.

## Complexity

- Time complexity: O(n) — We visit each node exactly once.
- Space complexity: O(h) — Recursion stack space, where h is the height of the tree. In the worst case, it is O(n).

## Code

```rust
use std::rc::Rc;
use std::cell::RefCell;
use std::cmp::max;

impl Solution {
    fn max_gain(
        node: Option<Rc<RefCell<TreeNode>>>,
        max_sum: &mut i32,
    ) -> i32 {
        if let Some(node) = node {
            let (val, left_node, right_node) = {
                let borrowed = node.borrow();

                (
                    borrowed.val,
                    borrowed.left.clone(),
                    borrowed.right.clone(),
                )
            };

            let left = max(0, Self::max_gain(left_node, max_sum));
            let right = max(0, Self::max_gain(right_node, max_sum));

            let current_sum = val + left + right;

            *max_sum = max(*max_sum, current_sum);

            return val + max(left, right);
        }

        0
    }

    pub fn max_path_sum(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> i32 {
        let mut max_sum = i32::MIN;

        Self::max_gain(root, &mut max_sum);

        max_sum
    }
}
```
