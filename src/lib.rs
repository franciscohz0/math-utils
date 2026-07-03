pub mod math_utils {

    /// Computes the factorial of x (x!), i.e. the product of all positive
    /// integers from 1 up to x. Returns an error if the result would
    /// overflow a u128 (x > 34).
    pub fn factorial(x: u128) -> Result<u128, &'static str> {
        // 34! is the largest factorial that fits into a u128
        if x > 34 {
            return Err("Overflow: the number does not fit in [u128]");
        }

        let mut fact = 1;

        // Multiply from x down to 2 (multiplying by 1 doesn't change anything)
        for n in (2..=x).rev() {
            fact *= n;
        }

        Ok(fact)
    }

    /// Permutations: P(n, r) = n! / (n - r)!
    /// How many ways to arrange r elements taken from a set of n
    pub fn permutations(n: u128, r: u128) -> Result<u128, &'static str> {
        if r > n {
            return Err("r cannot be greater than n");
        }

        let n_fact = factorial(n)?;
        let n_minus_r_fact = factorial(n - r)?;

        Ok(n_fact / n_minus_r_fact)
    }

    /// Combinations: C(n, r) = n! / (r! * (n - r)!)
    /// How many ways to choose r elements from a set of n, order doesn't matter
    pub fn combinations(n: u128, r: u128) -> Result<u128, &'static str> {
        if r > n {
            return Err("r cannot be greater than n");
        }

        let n_fact = factorial(n)?;
        let r_fact = factorial(r)?;
        let n_minus_r_fact = factorial(n - r)?;

        Ok(n_fact / (r_fact * n_minus_r_fact))
    }

    /// Returns the nth Fibonacci number (fib(0) = 0, fib(1) = 1)
    /// Iterative approach, avoids recursion overhead and stack issues
    pub fn fibonacci(n: u128) -> u128 {
        if n == 0 {
            return 0;
        }

        let (mut a, mut b) = (0u128, 1u128);

        for _ in 1..n {
            let temp = b;
            b = a + b;
            a = temp;
        }

        b
    }

    /// Greatest common divisor, using the Euclidean algorithm
    pub fn gcd(a: u128, b: u128) -> u128 {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }

    /// Least common multiple, derived from gcd
    pub fn lcm(a: u128, b: u128) -> u128 {
        if a == 0 || b == 0 {
            return 0;
        }

        (a / gcd(a, b)) * b
    }

    /// Checks if a number is prime
    pub fn is_prime(n: u128) -> bool {
        if n < 2 {
            return false;
        }
        if n == 2 {
            return true;
        }
        if n % 2 == 0 {
            return false;
        }

        let mut i = 3;
        while i * i <= n {
            if n % i == 0 {
                return false;
            }
            i += 2;
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::math_utils::*;

    #[test]
    fn basic_fact_test() {
        assert_eq!(factorial(0).unwrap(), 1);
        assert_eq!(factorial(1).unwrap(), 1);
        assert_eq!(factorial(5).unwrap(), 120);
    }

    #[test]
    fn overflow_fact_test() {
        assert!(factorial(35).is_err());
    }

    #[test]
    fn permutations_test() {
        assert_eq!(permutations(5, 2).unwrap(), 20);
        assert!(permutations(2, 5).is_err());
    }

    #[test]
    fn combinations_test() {
        assert_eq!(combinations(5, 2).unwrap(), 10);
        assert!(combinations(2, 5).is_err());
    }

    #[test]
    fn fibonacci_test() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn gcd_lcm_test() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(lcm(4, 6), 12);
    }

    #[test]
    fn is_prime_test() {
        assert!(is_prime(2));
        assert!(is_prime(17));
        assert!(!is_prime(1));
        assert!(!is_prime(15));
    }
}
