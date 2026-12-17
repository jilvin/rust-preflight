/// Adds two numbers.
///
/// ```
/// assert_eq!(fixture_crate::add(2, 3), 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_correctly() {
        assert_eq!(add(1, 2), 3);
    }
}
