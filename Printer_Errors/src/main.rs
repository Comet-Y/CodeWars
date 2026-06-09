fn printer_error(s: &str) -> String {
    let s2=s.to_lowercase();
    let acc=s2.chars().fold(0,|mut acc,x|{
        if x>'m'{
            acc+=1;
    }
    acc
});
format!("{}/{}",acc,s.len())
}