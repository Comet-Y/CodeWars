pub fn to_roman(r: u32) -> String {
    let thousands=r/1000;
    let hundreds=(r%1000)/100;
    let tens=(r%100)/10;
    let ones=r%10;
    let mut ret=String::new();
    for _ in 0..thousands{
        ret.push('M');
    }
    ret.push_str(&to_roman_support("C","D","M",&(hundreds as usize)));
    ret.push_str(&to_roman_support("X","L","C",&(tens as usize)));
    ret.push_str(&to_roman_support("I","V","X",&(ones as usize)));
    ret
}
fn to_roman_support(small:&str,big:&str,next:&str,num:&usize)->String{
    let mut ret=String::new();
    match num{
        0=>{},
        1..=3=>ret.push_str(&small.repeat(*num)),
        4=>ret.push_str(&format!("{}{}",small,big)),
        5..=8=>ret.push_str(&format!("{}{}",big,small.repeat(*num%5))),
        9=>ret.push_str(&format!("{}{}",small,next)),
        _=>{return "".to_string();}
    }
    ret
}
pub fn from_roman(s: &str) -> u32 {
    s.chars().zip(format!("{}{}",s,"I").chars().skip(1)).map(|(cur,nex)|{
        match (cur,nex){
            ('I','V'|'X')=>-1,
            ('I',_)=>1,
            ('V',_)=>5,
            ('X','L'|'C')=>-10,
            ('X',_)=>10,
            ('L',_)=>50,
            ('C','D'|'M')=>-100,
            ('C',_)=>100,
            ('D',_)=>500,
            ('M',_)=>1000,
            _=>0
        }

    }).sum::<i32>().try_into().unwrap()
}

// Add your tests here.
// See https://doc.rust-lang.org/stable/rust-by-example/testing/unit_testing.html

#[cfg(test)]
mod example_tests {
    use super::{from_roman, to_roman};

    fn assert_to_roman(r: u32, expected: &str) {
        let actual = to_roman(r);
        assert_eq!(
            actual, expected,
            "\nYour result (left) did not match the expected output (right)"
        )
    }

    fn assert_from_roman(s: &str, expected: u32) {
        let actual = from_roman(s);
        assert_eq!(
            actual, expected,
            "\nYour result (left) did not match the expected output (right)"
        )
    }

    #[test]
    fn _1_to_roman() {
        assert_to_roman(1000, "M");
        assert_to_roman(4, "IV");
        assert_to_roman(1, "I");
        assert_to_roman(1990, "MCMXC");
        assert_to_roman(2008, "MMVIII");
    }

    #[test]
    fn _2_from_roman() {
        assert_from_roman("XXI", 21);
        assert_from_roman("I", 1);
        assert_from_roman("IV", 4);
        assert_from_roman("MMVIII", 2008);
        assert_from_roman("MDCLXVI", 1666);
    }
}
