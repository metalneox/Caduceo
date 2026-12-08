//! Collatz conjecture and Armstrong numbers.

/// Computes how many steps it takes to reach 1 with the Collatz conjecture.
///
/// The sequence is `n → n/2` if `n` is even, otherwise `n → 3n + 1`.
/// Returns [`None`] for `0` and if the computation overflows.
///
/// See the [Collatz conjecture](https://en.wikipedia.org/wiki/Collatz_conjecture).
///
/// ```
/// use caduceo::math::number_theory::collatz_steps;
///
/// assert_eq!(collatz_steps(1), Some(0));
/// assert_eq!(collatz_steps(6), Some(8));
/// assert_eq!(collatz_steps(0), None);
/// ```
pub fn collatz_steps(mut n: u64) -> Option<u64> {
    if n == 0 {
        return None;
    }

    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 {
            n / 2
        } else {
            n.checked_mul(3)?.checked_add(1)?
        };
        steps += 1;
    }

    Some(steps)
}

/// Checks whether `num` is an Armstrong (or narcissistic) number.
///
/// A number is an Armstrong number if it equals the sum of its digits raised
/// to the number of digits. For example `153 = 1³ + 5³ + 3³`.
///
/// See [Narcissistic number](https://en.wikipedia.org/wiki/Narcissistic_number).
///
/// ```
/// use caduceo::math::number_theory::is_armstrong_number;
///
/// assert!(is_armstrong_number(153));
/// assert!(!is_armstrong_number(154));
/// ```
pub fn is_armstrong_number(num: u32) -> bool {
    let digits = if num == 0 { 1 } else { num.ilog10() + 1 };

    let mut sum = 0u64;
    let mut value = num;

    while value > 0 {
        let digit = value % 10;
        sum += u64::from(digit).pow(digits);
        value /= 10;
    }

    sum == u64::from(num)
}
