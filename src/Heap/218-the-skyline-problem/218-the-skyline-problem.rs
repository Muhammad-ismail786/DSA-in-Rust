use std::collections::BinaryHeap;

fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    // Each event: (x, negative_height, right)
    let mut events: Vec<(i32, i32, i32)> = Vec::new();

    // Create start and end events.
    for building in &buildings {
        let left = building[0];
        let right = building[1];
        let height = building[2];

        // Negative height means building starts.
        events.push((left, -height, right));

        // Zero height means building ends.
        events.push((right, 0, 0));
    }

    // Sort events by x-coordinate, then height.
    events.sort_unstable();

    // Max heap stores (height, right).
    let mut heap: BinaryHeap<(i32, i32)> = BinaryHeap::new();

    // Ground-level sentinel.
    heap.push((0, i32::MAX));

    let mut result: Vec<Vec<i32>> = Vec::new();

    // Process all events.
    for (x, height, right) in events {
        // Add a new building.
        if height < 0 {
            heap.push((-height, right));
        }

        // Remove expired buildings.
        while let Some(&(top_height, top_right)) = heap.peek() {
            if top_right <= x {
                heap.pop();
            } else {
                break;
            }
        }

        // Get current maximum height.
        let current_height = heap.peek().unwrap().0;

        // Add a point only when height changes.
        if result.is_empty()
            || result.last().unwrap()[1] != current_height
        {
            result.push(vec![x, current_height]);
        }
    }

    result
}

fn main() {
    // Example 1
    let buildings1 = vec![
        vec![2, 9, 10],
        vec![3, 7, 15],
        vec![5, 12, 12],
        vec![15, 20, 10],
        vec![19, 24, 8],
    ];

    let expected1 = vec![
        vec![2, 10],
        vec![3, 15],
        vec![7, 12],
        vec![12, 0],
        vec![15, 10],
        vec![20, 8],
        vec![24, 0],
    ];

    let result1 = get_skyline(buildings1);

    println!("Example 1:");
    println!("Output:   {:?}", result1);
    println!("Expected: {:?}", expected1);
    println!("Passed:   {}\n", result1 == expected1);

    // Example 2
    let buildings2 = vec![
        vec![0, 2, 3],
        vec![2, 5, 3],
    ];

    let expected2 = vec![
        vec![0, 3],
        vec![5, 0],
    ];

    let result2 = get_skyline(buildings2);

    println!("Example 2:");
    println!("Output:   {:?}", result2);
    println!("Expected: {:?}", expected2);
    println!("Passed:   {}", result2 == expected2);
}
