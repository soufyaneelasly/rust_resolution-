pub fn rot21(input: &str) -> String {
let mut rslt=String::new();
    for char in input.chars(){

        let asciin=char as usize;
        println!("{}",asciin);
        if asciin >=65 && asciin<=(65+26){
            // let  newchar=(((asciin-65+21)%25)+65);
        let  newchar=((asciin-65+21)%26)+65;
            
            // println!("{}",newchar as u8 as char);
            
            let toascii=newchar as u8 as char ;
                rslt.push(toascii);
            
            
        }else if asciin >=97 && asciin<=(97+26){
        let  newchar=((asciin-97+21)%26)+97;
            
            // println!("{}",newchar as u8 as char);
            
            let toascii=newchar as u8 as char ;
                rslt.push(toascii);




        }else{
                            rslt.push(char);

        }

    }
    


return rslt;
}



mod test {
    use super::*;

    #[test]
    fn test_rot21_multiple_cases() {
        assert_eq!("ocdn dn v ozno", rot21("this is a test"));
        assert_eq!("mviyjh ndhkgz rjmyn", rot21("random simple words"));
        assert_eq!(
            "ojj  hpxc    nkvxzn      rjmfn",
            rot21("too  much    spaces      works")
        );
        assert_eq!("mv😋w", rot21("ra😋b"));
        assert_eq!("12Â nãj ábpv", rot21("12Â são água"));

        assert_eq!("VWXY", rot21("ABCD"));
        assert_eq!("GJJFDIB BJJY", rot21("LOOKING GOOD"));
        assert_eq!("WTZ", rot21("BYE"));
    }
}