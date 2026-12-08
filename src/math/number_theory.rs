//! Congettura di Collatz e numeri di Armstrong.

/// Calcola quanti passi servono per arrivare a 1 con la congettura di Collatz.
///
/// La sequenza è `n → n/2` se `n` è pari, altrimenti `n → 3n + 1`.
/// Restituisce [`None`] per `0` e se il calcolo va in overflow.
///
/// Vedi [Collatz conjecture](https://it.wikipedia.org/wiki/Congettura_di_Collatz).
///
/// ```
/// use caduceo::math::number_theory::collatz;
///
/// assert_eq!(collatz(1), Some(0));
/// assert_eq!(collatz(6), Some(8));
/// assert_eq!(collatz(0), None);
/// ```
pub fn collatz(mut n: u64) -> Option<u64> {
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

/// Verifica se `num` è un numero di Armstrong (o narcisistico).
///
/// Un numero è di Armstrong se è uguale alla somma delle sue cifre elevate al
/// numero di cifre. Ad esempio `153 = 1³ + 5³ + 3³`.
///
/// Vedi [Narcissistic number](https://it.wikipedia.org/wiki/Numero_di_Armstrong).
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
