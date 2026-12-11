
use std::cell::RefCell;
use std::cmp::max;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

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

        let left = max(0, max_gain(left_node, max_sum));
        let right = max(0, max_gain(right_node, max_sum));

        let current_sum = val + left + right;

        *max_sum = max(*max_sum, current_sum);

        return val + max(left, right);
    }

    0
}

fn max_path_sum(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    let mut max_sum = i32::MIN;

    max_gain(root, &mut max_sum);

    max_sum
}

fn main() {
    let root = Rc::new(RefCell::new(TreeNode::new(-10)));

    let left = Rc::new(RefCell::new(TreeNode::new(9)));
    let right = Rc::new(RefCell::new(TreeNode::new(20)));

    let right_left = Rc::new(RefCell::new(TreeNode::new(15)));
    let right_right = Rc::new(RefCell::new(TreeNode::new(7)));

    right.borrow_mut().left = Some(right_left);
    right.borrow_mut().right = Some(right_right);

    root.borrow_mut().left = Some(left);
    root.borrow_mut().right = Some(right);

    println!("Maximum Path Sum: {}", max_path_sum(Some(root)));
}
