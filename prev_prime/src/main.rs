pub fn prev_prime(nbr: u64) -> u64  {

    let mynbr=nbr as i64;

    let mut x=mynbr-1 ;

    while x>=2{
        if isprime(x)==true{
            return x as u64;
        }
        x-=1

    }
    return 0;
}


pub fn isprime(nbr:i64)->bool{
    if nbr==2{
        return true;
    }

    if nbr%2==0{
        return false;
    }
    if nbr <2{
        return false;



    }

    let mut i=3;
    while i*i<nbr{

        if nbr%i==0{
            return false;
        }

        i=i+2;
    } 


    return true



}




fn main() {
    println!("The previous prime number before 34 is: {}", prev_prime(34));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prev_prime_test() {
        assert_eq!(0, prev_prime(0));
        assert_eq!(0, prev_prime(2));
        assert_eq!(2, prev_prime(3));
        assert_eq!(3, prev_prime(5));
        assert_eq!(31, prev_prime(34));
        assert_eq!(631, prev_prime(633));
        assert_eq!(478139, prev_prime(478152));
    }
}