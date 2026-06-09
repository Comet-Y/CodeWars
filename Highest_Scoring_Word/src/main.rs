fn high(input: &str) -> &str {
    let mut sv:Vec<&str>=input.split_whitespace().collect();
    let score=|mut acc:i32,c:char|{
        acc-=(c as u8-'a' as u8+1) as i32;
        acc
    };
    sv.sort_by_key(|s|s.chars().fold(0,score));
    sv.first().unwrap()
}