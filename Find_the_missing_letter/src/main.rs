fn find_missing_letter(chars: &[char]) -> char {
    match chars.iter().try_fold(*chars.first().unwrap() as u8,|prev,c|{
        if *c as u8-prev>1{
            std::ops::ControlFlow::Break(prev+1)
        }else{
            std::ops::ControlFlow::Continue(*c as u8)
        }
    }){
        std::ops::ControlFlow::Break(ans)=>ans as char,
        std::ops::ControlFlow::Continue(ans)=>ans as char

    }
}