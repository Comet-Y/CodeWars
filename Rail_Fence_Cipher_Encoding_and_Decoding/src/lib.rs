fn encode_rail_fence_cipher(text: &str, num_rails: usize) -> String {
    let text=text.chars().collect::<Vec<_>>();
    let mut rails:Vec<Vec<char>>=vec![Vec::new();num_rails];
    for i in 0..text.len(){
        let index=get_index(&i,&num_rails);
        rails[index].push(text[i]);
    }
    let mut ret=String::new();
    for i in 0..num_rails{
        for j in 0..rails[i].len(){
            ret.push(rails[i][j]);
        }
    }
    ret
}

fn decode_rail_fence_cipher(text: &str, num_rails: usize) -> String {
    let mut ret=String::new();
    let text=text.chars().collect::<Vec<_>>();
    let mut railscnts=vec![0;num_rails];
     for i in 0..text.len(){
        let index=get_index(&i,&num_rails);
        railscnts[index]+=1;
    }
    let mut rails:Vec<Vec<char>>=vec![Vec::new();num_rails];
    let mut index:usize=0;
    let mut railsindex=vec![0;num_rails];
    for i in 0..num_rails{
        for _ in 0..railscnts[i]{
            rails[i].push(text[index]);
            index+=1;
        }
    }
    for i in 0..text.len(){
        let index=get_index(&i,&num_rails);
        ret.push(rails[index][railsindex[index]]);
        railsindex[index]+=1;
    }
    ret
}

fn get_index(i:&usize,num_rails:&usize)->usize{
    if i%(2*num_rails-2)<*num_rails{
        i%(2*num_rails-2)
    }
    else{
        num_rails-2-(i%(2*num_rails-2))%num_rails
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_tests() {
        assert_eq!(encode_rail_fence_cipher("WEAREDISCOVEREDFLEEATONCE", 3), "WECRLTEERDSOEEFEAOCAIVDEN");
        assert_eq!(decode_rail_fence_cipher("WECRLTEERDSOEEFEAOCAIVDEN", 3), "WEAREDISCOVEREDFLEEATONCE");
        assert_eq!(encode_rail_fence_cipher("Hello, World!", 3), "Hoo!el,Wrdl l");
        assert_eq!(decode_rail_fence_cipher("Hoo!el,Wrdl l", 3), "Hello, World!");
    }
}
