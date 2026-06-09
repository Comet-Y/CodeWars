fn order(sentence: &str) -> String {
    let v:Vec<&str>=sentence.split_whitespace().collect();
    let ret=v.iter().fold(vec!["";v.len()],|mut ret,s|{
        ret[s.chars().find(|c| c.is_ascii_digit()).unwrap().to_digit(10).unwrap() as usize-1]=s;
        ret
    });
    ret.join(" ")

}