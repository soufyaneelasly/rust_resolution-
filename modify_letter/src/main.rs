pub fn remove_letter_sensitive(s: &str, letter: char) -> String {

    let mut rslt =String::new();
    for char in s.chars(){

        if char!=letter{
            rslt.push(char)
        }
    } 

    return rslt;


}

pub fn remove_letter_insensitive(s: &str, letter: char) -> String {
    let mut rslt =String::new();
    let letr=letter.to_ascii_lowercase();
    let mut rslt1 =String::new();
    
    for char in s.chars(){

        // if letter.is_ascii_lowercase(){
        
        let charr=char.to_ascii_lowercase();
        if charr==letr{
            rslt1.push(char);
        }else{
            rslt.push(char);
        }





        }

     
 return rslt;
    }

// 
pub fn swap_letter_case(s: &str, letter: char) -> String {

           let mut rslt =String::new();
    let letr=letter.to_ascii_lowercase();
    let  rslt1 =String::new();
    
    for char in s.chars(){

        // if letter.is_ascii_lowercase(){
        
        let charr=char.to_ascii_lowercase();
        if charr==letr{
            // rslt1.push(char)
            // ;
            if char.is_uppercase(){
            rslt.push(charr);

            }else if  char.is_lowercase(){
            rslt.push(char.to_ascii_uppercase());



            }
        }else{
            rslt.push(char);
        }





        }

     
 return rslt;


}





fn main() {
    println!("{}", remove_letter_sensitive("hEey hEey", 'e'));
    println!("{}", remove_letter_insensitive("hEye", 'e'));
    println!("{}", swap_letter_case("BbBb", 'b'));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_remove_letter_sensitive() {
        assert_eq!(
            remove_letter_sensitive("Jijm jis mijssjing", 'j'),
            "Jim is missing"
        );
        assert_eq!(
            remove_letter_sensitive("Jack is missing", 'j'),
            "Jack is missing"
        );
        assert_eq!(
            remove_letter_sensitive("Jjjijll jis mijssjjing", 'j'),
            "Jill is missing"
        );
    }

    #[test]
    fn test_remove_letter_insensitive() {
        assert_eq!(
            remove_letter_insensitive("JaillA ais swiaAmmingA", 'A'),
            "Jill is swimming"
        );
        assert_eq!(
            remove_letter_insensitive("Jim is swimming", 'A'),
            "Jim is swimming"
        );
        assert_eq!(
            remove_letter_insensitive("JoaseA ais swiaAAAmmingA", 'A'),
            "Jose is swimming"
        );
    }

    #[test]
    fn test_swap_letter_case() {
        assert_eq!(swap_letter_case("AaBbCcDdEe", 'e'), "AaBbCcDdeE");
        assert_eq!(swap_letter_case("AaBbCcDd", 'e'), "AaBbCcDd");
        assert_eq!(
            swap_letter_case("AaBbCcDdEEEeeeEeEe", 'e'),
            "AaBbCcDdeeeEEEeEeE"
        );
    }

    #[test]
    fn test_empty_arguments() {
        assert_eq!(remove_letter_sensitive("", 'a'), "");
        assert_eq!(remove_letter_insensitive("", 'b'), "");
        assert_eq!(swap_letter_case("", 'c'), "");
    }
}