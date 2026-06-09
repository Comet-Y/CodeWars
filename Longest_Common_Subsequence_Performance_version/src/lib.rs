fn lcs(x: &str, y: &str) -> String {
    let mut dp=vec![vec![0;y.len()+1];x.len()+1];
    for i in 1..=x.len(){
        for j in 1..=y.len(){
            dp[i][j]=dp[i-1][j].max(dp[i][j-1]);
            if x.as_bytes()[i-1]==y.as_bytes()[j-1]{
                dp[i][j]=dp[i][j].max(dp[i-1][j-1]+1);
            }
        }
    }
    let mut now:(usize,usize)=(x.len(),y.len());
    let mut ret=String::new();
    while now.0!=0&&now.1!=0{
        if dp[now.0][now.1]==dp[now.0-1][now.1]{
            now=(now.0-1,now.1);
        }
        else if dp[now.0][now.1]==dp[now.0][now.1-1]{
            now=(now.0,now.1-1);
        }
        else{
            ret.push(x.as_bytes()[now.0-1] as char);
            now=(now.0-1,now.1-1);
        }
    }
    ret.chars().rev().collect()
}

// Add your tests here.
// See https://doc.rust-lang.org/stable/rust-by-example/testing/unit_testing.html

#[cfg(test)]
mod tests {
    use super::lcs;

    #[test]
    fn fixed_tests() {
        assert_eq!(lcs("", ""), "");
        assert_eq!(lcs("abc", ""), "");
        assert_eq!(lcs("", "abc"), "");
        assert_eq!(lcs("a", "b"), "");
        assert_eq!(lcs("a", "a"), "a");
        assert_eq!(lcs("abc", "a"), "a");
        assert_eq!(lcs("abc", "ac"), "ac");
        assert_eq!(lcs("abcdef", "abc"), "abc");
        assert_eq!(lcs("abcdef", "acf"), "acf");
        assert_eq!(lcs("anothertest", "notatest"), "nottest");
        assert_eq!(lcs("132535365", "123456789"), "12356");
        assert_eq!(lcs("nothardlythefinaltest", "zzzfinallyzzz"), "final");
        assert_eq!(lcs("abcdefghijklmnopq", "apcdefghijklmnobq"), "acdefghijklmnoq");
    }
}
