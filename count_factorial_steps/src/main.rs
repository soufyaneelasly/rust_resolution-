pub fn count_factorial_steps(factorial: u64) -> u64 {

    let mut fac=1;
    let mut i=1;
    while fac<=factorial{

            if fac==factorial{
        return i-1;
    }


        fac*=i;
    i=i+1;

    }
    return 0;
}










fn main() {
    println!("The factorial steps of 720 = {}", count_factorial_steps(720));
    println!("The factorial steps of 13 = {}", count_factorial_steps(13));
    println!("The factorial steps of 6 = {}", count_factorial_steps(6));
}