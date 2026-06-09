fn multiply(a: &str, b: &str) -> String {
    let mut ret=vec![0;a.len()+b.len()+1];
    let a:Vec<u32>=a.chars().rev().map(|c| c.to_digit(10).unwrap()).collect();
    let b:Vec<u32>=b.chars().rev().map(|c| c.to_digit(10).unwrap()).collect();
    for (i,anum) in a.iter().enumerate(){
        for (j,bnum) in b.iter().enumerate(){
            let num=anum*bnum;
            ret[i+j]+=num%10;
            ret[i+j+1]+=num/10;
        }
    }
    for i in 0..ret.len()-1{
        ret[i+1]+=ret[i]/10;
        ret[i]%=10;
    }
    let ret=ret.iter()
        .rev()
        .map(|x| char::from_digit(*x,10).unwrap())
        .collect::<String>()
        .trim_start_matches('0')
        .to_string();
    if ret.is_empty(){
        "0".to_string()
    }else{
        ret
    }

}

// Add your tests here.
// See https://doc.rust-lang.org/stable/rust-by-example/testing/unit_testing.html

#[cfg(test)]
mod sample_tests {
    use super::multiply;
    
    fn do_test(a: &str, b: &str, expected: &str) {
        let actual = multiply(&a, &b);
        assert_eq!(actual, expected,
               "\n\nMultiplying a*b with\na = {a}\nb = {b}\nshould return: {expected}\ninstead got: {actual}");
    }

    #[test]
    fn simple_cases() {
        //        input       expected
        do_test("2",  "3",     "6");
        do_test("30", "69",    "2070");
        do_test("11", "85",    "935");
    }
    
    #[test]
    fn edge_cases() { 
        do_test("2", "0",       "0");
        do_test("0", "30",      "0");
        do_test("0000001", "3", "3");
        do_test("1009", "03",   "3027");
    }
    
    #[test]
    fn big_numbers() {
        do_test("98765", "56894", "5619135910");
        do_test("9007199254740991", "9007199254740991", "81129638414606663681390495662081");
        do_test("1020303004875647366210", "2774537626200857473632627613", 
                "2830869077153280552556547081187254342445169156730");
        do_test("58608473622772837728372827", "7586374672263726736374",
                "444625839871840560024489175424316205566214109298");
    }
}
