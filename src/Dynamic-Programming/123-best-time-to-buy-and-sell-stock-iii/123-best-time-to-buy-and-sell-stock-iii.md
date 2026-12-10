
# 123. Best Time to Buy and Sell Stock III

## Intuition

We need to find the maximum profit using at most two stock transactions.

We can buy and sell stocks twice, but we must sell the first stock before buying again.

We use four variables to track the best buying and selling opportunities.

## Approach

We use four variables:

- `buy1`: Minimum price to buy the stock for the first transaction.
- `sell1`: Maximum profit from the first transaction.
- `buy2`: Minimum effective cost for the second transaction.
- `sell2`: Maximum total profit from at most two transactions.

For every price in the array:

1. Update `buy1` with the minimum buying price.
2. Update `sell1` with the maximum first transaction profit.
3. Update `buy2` by considering the first transaction profit.
4. Update `sell2` with the maximum total profit.

Finally, return `sell2`.

## Complexity

- Time Complexity: O(n)
  We traverse the prices array only once.

- Space Complexity: O(1)
  We use only four variables.

## Code

impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut buy1 = prices[0];
        let mut sell1 = 0;
        let mut buy2 = prices[0];
        let mut sell2 = 0;

        for price in prices {
            buy1 = buy1.min(price);
            sell1 = sell1.max(price - buy1);
            buy2 = buy2.min(price - sell1);
            sell2 = sell2.max(price - buy2);
        }

        sell2
    }
}
