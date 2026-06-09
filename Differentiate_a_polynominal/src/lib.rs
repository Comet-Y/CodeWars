pub fn differentiate(expr: &str, point: i64) -> i64 {
    todo!("Your code here!")

}
fn power(mut x:i64,p:u64)->i64{
    let mut ret=1;
    for _ in 0..p{
        ret*=x;
    }
    ret
}
// Add your tests here.
// See https://doc.rust-lang.org/stable/rust-by-example/testing/unit_testing.html

#[cfg(test)]
mod tests {
    use super::differentiate;

    #[test]
    fn sample_tests() {
        assert_eq!(differentiate("12x+2", 3), 12);
        assert_eq!(differentiate("x^2-x", 3), 5);
        assert_eq!(differentiate("-5x^2+10x+4", 3), -20);
    }
}
