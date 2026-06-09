use std::io::SeekFrom::Current;

fn increment_string(s: &str) -> String {
    let mut number:String=s.chars().fold("".to_string(),|mut acc,c| {
        if c.is_ascii_digit(){
            acc.push(c);
        }else{
            acc="".to_string();
        }
        acc
    });
    let text:String=s.chars().take(s.len()-number.len()).collect();
    if number.len()==0{
        number.push('0');
    }
    let len=number.len();
    let mut remain=1;
   let mut number:String=number.chars().rev().map(|c|{
        if remain==0{
            c
        }else{
            match c{
                '9'=>'0',
                _=>{
                    remain-=1;
                    ((c as u8)+1) as char
                }
            }
        }

    }).collect();
    if remain==1{
        number.push('1');
    }
    let number:String=number.chars().rev().collect();
    format!("{}{:0len$}",&text,number)
}

// Add your tests here.
// See https://doc.rust-lang.org/stable/rust-by-example/testing/unit_testing.html

#[cfg(test)]
mod tests {
    use super::increment_string;

    fn dotest(s: &str, expected: &str) {
        let actual = increment_string(s);
        assert!(actual == expected, 
            "Test failed with s = \"{s}\"\nExpected \"{expected}\"\nBut got \"{actual}\"")
    }
    
    #[test]
    fn sample_tests() {
        dotest("foo", "foo1");
        dotest("foobar001", "foobar002");
        dotest("foobar1", "foobar2");
        dotest("foobar00", "foobar01");
        dotest("foobar99", "foobar100");
        dotest("foobar099", "foobar100");
        dotest("", "1");
    }
}
