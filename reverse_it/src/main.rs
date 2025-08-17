pub fn reverse_it(v: i32) -> String {

    let absv=(v as i64).abs();
    let rslt=rev(absv);

    if v<0{

return  format!("{}{}{}","-",rslt,-absv);

}


return  format!("{}{}",rslt,-absv);



}

pub fn rev(mut v:i64)->i64{

    let mut rslt=0;

    while v>=1{

        rslt=rslt*10+v%10;
        v=v/10 ;

    }
    return rslt


}






fn main() {
    println!("{}", reverse_it(123));
    println!("{}", reverse_it(i32::MIN));
} 