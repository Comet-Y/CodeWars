fn high_and_low(numbers: &str) -> String {
  let numsv:Vec<i32>=numbers.split_whitespace().map(|x| x.parse::<i32>().unwrap()).collect();
  let mut maxi=i32::MIN;
  let mut mini=i32::MAX;
  for num in numsv{
    maxi=maxi.max(num);
    mini=mini.min(num);
  }
  format!("{} {}",maxi,mini)
}