fn product_fib(prod: u64) -> (u64, u64, bool) {
    let mut f=(1,1);
    while f.0*f.1<prod{
        f.1+=f.0;
        f=(f.1,f.0);
    }
    if f.0*f.1==prod {
        (f.1,f.0,true)
    }else{
        (f.1,f.0,false)
    }
}
fn dotest(prod: u64, exp: (u64, u64, bool)) -> () {
    assert_eq!(product_fib(prod), exp)
}

#[test]
fn basics_product_fib() {
    dotest(4895, (55, 89, true));
    dotest(5895, (89, 144, false));
}