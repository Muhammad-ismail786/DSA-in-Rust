use std::collections::BinaryHeap;

impl Solution {
    pub fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut events: Vec<(i32, i32, i32)> = Vec::new();

        // Create start and end events.
        for building in &buildings {
            let left = building[0];
            let right = building[1];
            let height = building[2];

            events.push((left, -height, right));
            events.push((right, 0, 0));
        }

        // Sort events.
        events.sort_unstable();

        // Max heap: (height, right).
        let mut heap: BinaryHeap<(i32, i32)> = BinaryHeap::new();

        // Ground-level sentinel.
        heap.push((0, i32::MAX));

        let mut result: Vec<Vec<i32>> = Vec::new();

        for (x, height, right) in events {
            // Add starting building.
            if height < 0 {
                heap.push((-height, right));
            }

            // Remove expired buildings.
            while let Some(&(_, top_right)) = heap.peek() {
                if top_right <= x {
                    heap.pop();
                } else {
                    break;
                }
            }

            // Current maximum height.
            let current_height = heap.peek().unwrap().0;

            // Record only height changes.
            if result.is_empty()
                || result.last().unwrap()[1] != current_height
            {
                result.push(vec![x, current_height]);
            }
        }

        result
    }
}
