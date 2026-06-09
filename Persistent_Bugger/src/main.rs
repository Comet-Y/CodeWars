fn persistence(mut num: u64) -> u64 {
    let mut cnt=0;
    while num>9{
        let mut newnum:u64=1;
        while num!=0{
            newnum*=num%10;
            num/=10;
        }
        num=newnum;
        cnt+=1;
    }
    cnt
}
