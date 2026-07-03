# math-basics

A small Rust library with useful mathematical functions.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
math-basics = "0.1.1"
```

## Functions

- **`factorial(x)`** - Computes x! (factorial of x). Returns error if x > 34.
- **`permutations(n, r)`** - Computes P(n, r) = n! / (n - r)!
- **`combinations(n, r)`** - Computes C(n, r) = n! / (r! * (n - r)!)
- **`fibonacci(n)`** - Returns the nth Fibonacci number.
- **`gcd(a, b)`** - Greatest common divisor using Euclidean algorithm.
- **`lcm(a, b)`** - Least common multiple.
- **`is_prime(n)`** - Checks if n is a prime number.

## Examples

```rust
use math_basics::math_utils::*;

fn main() {
    // Factorial
    println!("{}", factorial(5).unwrap());  // 120

    // Permutations and combinations
    println!("{}", permutations(5, 2).unwrap());  // 20
    println!("{}", combinations(5, 2).unwrap());  // 10

    // Fibonacci
    println!("{}", fibonacci(10));  // 55

    // GCD and LCM
    println!("{}", gcd(48, 18));  // 6
    println!("{}", lcm(4, 6));
