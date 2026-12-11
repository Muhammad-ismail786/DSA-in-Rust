
// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }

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
