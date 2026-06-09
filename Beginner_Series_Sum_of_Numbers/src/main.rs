fn get_sum(a: i64, b: i64) -> i64 {
    match a==b{
        true=>a,
        false=>((a-b).abs()+1)*(2*a.min(b)+(a-b).abs())/2
    }
}