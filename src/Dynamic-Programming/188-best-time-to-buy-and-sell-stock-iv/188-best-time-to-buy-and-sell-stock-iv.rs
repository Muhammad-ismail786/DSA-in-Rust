
fn max_profit_runnable(k: i32, prices: Vec<i32>) -> i32 {

    let n = prices.len();

    // Unlimited transactions optimization
    if k as usize >= n / 2 {
        let mut profit = 0;

        for i in 1..n {
            if prices[i] > prices[i - 1] {
                profit += prices[i] - prices[i - 1];
            }
        }

        return profit;
    }

    // Initialize DP arrays
    let k = k as usize;

    let mut buy = vec![i32::MIN; k + 1];
    let mut sell = vec![0; k + 1];

    for price in prices {

        for t in 1..=k {

            // Buying state
            buy[t] = buy[t].max(sell[t - 1] - price);

            // Selling state
            sell[t] = sell[t].max(buy[t] + price);
        }
    }

    sell[k]
}

fn main() {

    let k = 2;
    let prices = vec![3, 2, 6, 5, 0, 3];

    let result = max_profit_runnable(k, prices);

    println!("Maximum Profit: {}", result);
}
