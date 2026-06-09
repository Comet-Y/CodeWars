fn solution(s: &str) -> String {
    let mut ret=String::new();
    for c in s.chars(){
        if c.is_uppercase(){
            ret.push_str(" ");
            ret.push_str(&c.to_string());
        }
        else {
            ret.push_str(&c.to_string());
        }
        }
    ret
}