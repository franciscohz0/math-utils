pub mod math_utils {

    pub fn factorial(x: u128) -> Result<u128, &'static str> {
    
        // 34! is the largest factorial that fits into a u128
        if x > 34 {
            return Err("Overflow: the number does not fit in [u128]");
        }
    
        let mut fact = 1;
    
        for n in 1..=x {
            fact *= n;
        }
    
        Ok(fact)
    }
}

#[cfg(test)]
mod tests {
    use super::math_utils::factorial;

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
}