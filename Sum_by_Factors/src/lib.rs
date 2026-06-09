fn sum_of_divided(l: Vec<i64>) -> Vec<(i64, i64)> {
    let max=l.iter().max_by_key(|x| x.abs()).unwrap();
    let mut divides=vec![true;usize::try_from(max.unsigned_abs()).unwrap()+1];
    for i in 2..divides.len(){
        if divides[i]==true{
            erats(&mut divides,i);
        }
    }
    let mut ret:Vec<(i64,i64)>=Vec::new();
    
    for i in 2..divides.len(){
        let mut used=false;
        let mut value=0;
        if divides[i]==true{
            for num in &l{
                if num%i as i64==0{
                    used=true;
                    value+=num;
                }
            }
        }
        if used{
            ret.push((i as i64,value));
        }
    }

    ret

}
fn erats(divides:&mut Vec<bool>,num:usize){
    let mut i=num*2;
    while i<divides.len(){
        divides[i]=false;
        i+=num;
    }
}   
fn testing(l: Vec<i64>, exp: Vec<(i64, i64)>) -> () {
    assert_eq!(sum_of_divided(l), exp)
}

#[test]
fn basics_sum_of_divided() {
    
    testing(vec![12, 15], vec![ (2, 12), (3, 27), (5, 15) ]);
    testing(vec![15,21,24,30,45], vec![ (2, 54), (3, 135), (5, 90), (7, 21) ]);
  
}