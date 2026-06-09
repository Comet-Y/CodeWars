fn nb_year(p0: i32, percent: f64, aug: i32, p: i32)-> i32 {
  let mut population:f64=p0 as f64;
  let mut passed=0;
  while population<p as f64{
    population+=population*(percent/100.0);
    population=population.floor();
    population+=aug as f64;
    passed+=1;
  }
  passed
}