fn sum_two_smallest_numbers(numbers: &[u32]) -> u32 {
    let mut mini=(u32::MAX,u32::MAX);
    for number in numbers{
        if &mini.0>number{
            mini.0=*number;
        }
        else if &mini.1>number{
            mini.1=*number;
        }
        if mini.1>mini.0{
            mini=(mini.1,mini.0);            
        }
    }
    mini.0+mini.1
}