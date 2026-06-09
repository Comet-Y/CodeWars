
fn xo(s: &str) -> bool {
    s.chars().filter(|&x| x=='x'||x=='X').count()==s.chars().filter(|&x| x=='o'||x=='O').count()
}