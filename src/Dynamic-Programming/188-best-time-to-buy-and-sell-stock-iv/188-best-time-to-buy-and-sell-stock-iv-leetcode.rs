
impl Solution {
    pub fn max_profit(k: i32, prices: Vec<i32>) -> i32 {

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

        let k = k as usize;

        let mut buy = vec![i32::MIN; k + 1];
        let mut sell = vec![0; k + 1];

        for price in prices {
            for t in 1..=k {

                // Update buying state
                buy[t] = buy[t].max(sell[t - 1] - price);

                // Update selling state
                sell[t] = sell[t].max(buy[t] + price);
            }
        }

        sell[k]
    }
}
