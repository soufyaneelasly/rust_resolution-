pub fn next_prime(nbr: u64) -> u64 {
    let mynbr=nbr as i64;

    let mut x=mynbr ;

    while x>=0{
        if isprime(x)==true{
            return x as u64;
        }
        x+=1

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
    println!("The next prime after 4 is: {}", next_prime(4));
    println!("The next prime after 11 is: {}", next_prime(11));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_tests() {
        assert_eq!(2, next_prime(0));
        assert_eq!(5, next_prime(5));
        assert_eq!(37, next_prime(32));
        assert_eq!(641, next_prime(633));
        assert_eq!(478157, next_prime(478152));
    }
}