fn expanded_form(mut n: u64) -> String {
    let mut ans=String::new();
    let n=n.to_string();
    for (i,c) in n.chars().enumerate(){
        if c=='0'{
            continue;
        }
        if i!=0{
            ans.push_str(" + ");
        }
        ans.push_str(&format!("{}{}",c,"0".repeat(n.len()-1-i)));
    
    }
    ans
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(expanded_form(12), "10 + 2");
        assert_eq!(expanded_form(42), "40 + 2");
        assert_eq!(expanded_form(70304), "70000 + 300 + 4");
    }
}