
fn find_min(nums: Vec<i32>) -> i32 {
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

fn main() {
    let nums = vec![2, 2, 2, 0, 1];

    let result = find_min(nums);

    println!("Minimum Element: {}", result);
}
