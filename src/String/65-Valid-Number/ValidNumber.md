# 65. Valid Number

## Intuition

My first thought is to traverse the string character by character and validate each character according to the rules of a valid number.

We use three boolean variables:

- `num`: Checks whether a digit has been found.
- `exp`: Checks whether an exponent (`e` or `E`) has appeared.
- `dot`: Checks whether a decimal point has appeared.

## Approach

1. Convert the string into bytes using `as_bytes()`.
2. Traverse the bytes from left to right.
3. If the character is a digit, set `num = true`.
4. Allow `+` or `-` only at the beginning or immediately after `e/E`.
5. Allow a decimal point only once and before the exponent.
6. Allow `e/E` only once and only after a digit.
7. Return `false` if any invalid character or condition is found.
8. Finally, return `num` to ensure the number ends with a digit.

## Complexity

- Time complexity: \(O(n)\)
- Space complexity: \(O(1)\)

## Code

```rust
impl Solution {
    pub fn is_number(s: String) -> bool {
        let bytes = s.as_bytes();

        let mut num = false;
        let mut exp = false;
        let mut dot = false;

        for i in 0..bytes.len() {
            let c = bytes[i];

            if c.is_ascii_digit() {
                num = true;
            } else if c == b'+' || c == b'-' {
                if i != 0 && bytes[i - 1] != b'e' && bytes[i - 1] != b'E' {
                    return false;
                }
                num = false;
            } else if c == b'.' {
                if dot || exp {
                    return false;
                }
                dot = true;
            } else if c == b'e' || c == b'E' {
                if exp || !num {
                    return false;
                }
                exp = true;
                num = false;
            } else {
                return false;
            }
        }

        num
    }
}
```
