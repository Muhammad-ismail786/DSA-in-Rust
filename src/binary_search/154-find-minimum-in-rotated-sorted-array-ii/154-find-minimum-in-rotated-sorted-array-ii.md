# 154. Find Minimum in Rotated Sorted Array II

**Difficulty:** Hard

**Topic:** Binary Search

**Language:** Rust

**LeetCode:** [Find Minimum in Rotated Sorted Array II](https://leetcode.com/problems/find-minimum-in-rotated-sorted-array-ii/)

## Problem Description

Given a rotated sorted array that may contain duplicate elements, find and return the minimum element.

## Example 1

**Input:**
```text
nums = [1, 3, 5]
```

**Output:**
```text
1
```

## Example 2

**Input:**
```text
nums = [2, 2, 2, 0, 1]
```

**Output:**
```text
0
```

## Intuition

The array is sorted in ascending order but may be rotated, and it can contain duplicate elements.

We can use Binary Search to find the minimum element by comparing the middle element with the rightmost element.

- If `nums[mid] < nums[right]`, the minimum is at `mid` or in the left half.
- If `nums[mid] > nums[right]`, the minimum must be in the right half.
- If both values are equal, we decrement `right` to handle duplicates.

## Approach

1. Initialize two pointers: `left = 0` and `right = nums.len() - 1`.
2. Calculate the middle index using `left + (right - left) / 2`.
3. Compare `nums[mid]` with `nums[right]`.
4. If `nums[mid] < nums[right]`, update `right = mid`.
5. If `nums[mid] > nums[right]`, update `left = mid + 1`.
6. If both values are equal, decrement `right` by one.
7. Continue until `left == right`.
8. Return `nums[left]`.

## Complexity

- **Time Complexity:**
  - Average: $$O(\log n)$$
  - Worst Case: $$O(n)$$

- **Space Complexity:** $$O(1)$$

## Rust Solution

```rust
impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let mut left = 0;
        let mut right = nums.len() - 1;

        while left < right {
            let mid = left + (right - left) / 2;

            if nums[mid] < nums[right] {
                right = mid;
            } else if nums[mid] > nums[right] {
                left = mid + 1;
            } else {
                right -= 1;
            }
        }

        nums[left]
    }
}
```

## Key Learning

- Binary Search is useful for rotated sorted array problems.
- Duplicate elements can make it difficult to identify the correct half.
- Decrementing `right` handles ambiguous comparisons.
- Worst-case time complexity becomes $$O(n)$$ when duplicates prevent eliminating half of the search space.
