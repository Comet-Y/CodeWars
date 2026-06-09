fn exp_sum(n: u64) -> u64 {
    let mut v=vec![0;(n+1) as usize];
    v[0]=1;
    for i in 1..=n{
        for j in i..=n{
            v[j as usize]+=v[(j-i) as usize];
        }
    }
    v[n as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_sample_tests() {
        assert_eq!(exp_sum(1), 1);
        assert_eq!(exp_sum(2), 2);
        assert_eq!(exp_sum(3), 3);
        assert_eq!(exp_sum(4), 5);
        assert_eq!(exp_sum(5), 7);
        assert_eq!(exp_sum(10), 42);
    }
}
