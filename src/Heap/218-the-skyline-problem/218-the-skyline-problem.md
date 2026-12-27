# LeetCode 218: The Skyline Problem | Sweep Line Algorithm + Max Heap | Rust Solution

## Problem Description

You are given an array of buildings where each building is represented as:

`[left, right, height]`

Each building has:

- `left`: The x-coordinate of the left edge.
- `right`: The x-coordinate of the right edge.
- `height`: The height of the building.

The skyline is the outer contour formed by all buildings when viewed from a distance.

Return the skyline as a list of key points `[x, y]`, sorted by x-coordinate.

A key point represents a change in the skyline's height.

## Example 1

**Input:**

```text
buildings = [[2,9,10],[3,7,15],[5,12,12],[15,20,10],[19,24,8]]
```

**Output:**

```text
[[2,10],[3,15],[7,12],[12,0],[15,10],[20,8],[24,0]]
```

## Example 2

**Input:**

```text
buildings = [[0,2,3],[2,5,3]]
```

**Output:**

```text
[[0,3],[5,0]]
```

## Intuition

Imagine multiple buildings standing next to each other.

We need to find the maximum building height at every important x-coordinate.

Instead of checking every coordinate individually, we use the **Sweep Line Algorithm**.

Imagine a vertical line moving from left to right across all buildings.

Whenever the line reaches a building boundary, we check:

- Does a new building start?
- Does an existing building end?
- Has the maximum visible height changed?

To efficiently find the tallest active building, we use a **Max Heap**.

Rust provides `BinaryHeap`, which works as a Max Heap by default.

## Approach

### 1. Create Events

For every building `[left, right, height]`, create two events:

- Building starts: `(left, -height, right)`
- Building ends: `(right, 0, 0)`

We use negative height to distinguish starting events from ending events.

### 2. Sort Events

Sort all events by x-coordinate.

When multiple events have the same x-coordinate, starting events come before ending events because negative heights are smaller than zero.

This ensures buildings starting at the same coordinate are processed correctly.

### 3. Initialize Max Heap

We use Rust's:

`BinaryHeap<(i32, i32)>`

Each heap entry stores:

`(height, right)`

Where:

- `height` is the building's height.
- `right` is the building's ending coordinate.

Rust's `BinaryHeap` automatically keeps the largest tuple at the top.

We initially insert:

`(0, i32::MAX)`

This represents the ground level.

### 4. Process Events

For every event:

1. If a building starts, insert it into the heap.
2. Remove expired buildings from the top.
3. Get the maximum active height.
4. If the maximum height changes, add a new skyline point.

A building is expired when:

`right <= currentX`

We use lazy removal, meaning expired buildings are removed only when they reach the top of the heap.

### 5. Build Skyline

We compare the current maximum height with the previous result.

If the height changes, we add:

`[x, current_height]`

Otherwise, we skip that coordinate.

Finally, return the result.

## Rust Concepts Used

### 1. BinaryHeap

`BinaryHeap` is a priority queue provided by Rust.

It is a Max Heap by default.

The largest element is always available through:

`heap.peek()`

### 2. Tuple Ordering

Rust compares tuples lexicographically.

For example:

`(15, 7) > (10, 20)`

First, Rust compares the first element. If both first elements are equal, it compares the second element.

We store `(height, right)` so the tallest building stays at the top.

### 3. Vec

`Vec` is Rust's growable array.

We use it to store:

- Building events.
- Skyline points.

### 4. Lazy Removal

Instead of removing every expired building immediately, we remove it when it reaches the top of the heap.

This avoids unnecessary heap operations.

## Complexity Analysis

Let `n` be the number of buildings.

### Time Complexity

`O(n log n)`

Explanation:

- Creating events takes `O(n)`.
- Sorting `2n` events takes `O(n log n)`.
- Each building is inserted into the heap once.
- Each building is removed from the heap at most once.
- Heap operations take `O(log n)`.

Therefore, overall time complexity is:

`O(n log n)`

### Space Complexity

`O(n)`

Explanation:

- We create two events for every building.
- The heap can contain up to `O(n)` buildings.
- The result can contain up to `O(n)` key points.

Therefore, space complexity is:

`O(n)`

## Rust LeetCode Solution

```rust
use std::collections::BinaryHeap;

impl Solution {
    pub fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut events: Vec<(i32, i32, i32)> = Vec::new();

        for building in &buildings {
            let left = building[0];
            let right = building[1];
            let height = building[2];

            events.push((left, -height, right));
            events.push((right, 0, 0));
        }

        events.sort_unstable();

        let mut heap: BinaryHeap<(i32, i32)> = BinaryHeap::new();

        heap.push((0, i32::MAX));

        let mut result: Vec<Vec<i32>> = Vec::new();

        for (x, height, right) in events {
            if height < 0 {
                heap.push((-height, right));
            }

            while let Some(&(_, top_right)) = heap.peek() {
                if top_right <= x {
                    heap.pop();
                } else {
                    break;
                }
            }

            let current_height = heap.peek().unwrap().0;

            if result.is_empty()
                || result.last().unwrap()[1] != current_height
            {
                result.push(vec![x, current_height]);
            }
        }

        result
    }
}
```

## Key Takeaways

1. Sweep Line processes building boundaries in sorted order.
2. BinaryHeap provides an efficient Max Heap in Rust.
3. Negative heights help distinguish starting events from ending events.
4. Tuple ordering helps prioritize taller buildings.
5. Lazy removal removes expired buildings only when necessary.
6. We only add a skyline point when the maximum height changes.

## LeetCode Information

- **Problem:** 218. The Skyline Problem
- **Difficulty:** Hard
- **Category:** Heap, Sorting, Sweep Line
- **Language:** Rust
- **Time Complexity:** `O(n log n)`
- **Space Complexity:** `O(n)`

**Problem Link:** https://leetcode.com/problems/the-skyline-problem/
