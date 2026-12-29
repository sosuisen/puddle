/// A source of random numbers.
pub trait Random {
    /// Returns the next random number, from 0 up to but not including 1.
    fn unit(&mut self) -> f64;
}

#[cfg(test)]
pub(crate) mod testing {
    use super::Random;

    pub(crate) struct Fixed(pub f64);

    impl Random for Fixed {
        fn unit(&mut self) -> f64 {
            self.0
        }
    }
}
