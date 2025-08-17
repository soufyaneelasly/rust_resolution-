pub fn rpn(str: &str){
    let mut myvec :Vec<i64>=Vec::new();
    let m=str.split_whitespace();

    for x in m{   
if x=="+"|| x=="-" || x=="*"||x=="/" || x=="%"{


    if myvec.len()<2{
        println!("Error");
        
        return;
    }


    // let x1=myvec.pop().unwrape();
    let x2=myvec.pop().unwrap();
    let x1=myvec.pop().unwrap();
    if x=="+"{
    let o=x1+x2;
    myvec.push(o);

    }else if x=="-"{
            let o=x1-x2;
    myvec.push(o);


    }else if x=="*"{
            let o=x1*x2;
    myvec.push(o);

        }else if x=="/"{
            if x2==0{
println!("Error");
        return;

            }
            let o=x1/x2;

    myvec.push(o);

    }else if x=="%"{
        if x2==0{
println!("Error");
        return;
  
}
            let o=x1%x2;


    myvec.push(o);



        }
    



}else{

    let nbr=x.parse();


    if nbr.is_ok(){

    myvec.push(nbr.unwrap());
        
    }else{
        println!("Error");
return ;
    }


}
        
        }

    if myvec.len()!=1{
println!("Error");
return;
    
}else{
    // println!("{}",myvec.len());
    println!("{}",myvec[0]);
}

}







    fn main() {
        let args: Vec<String> = std::env::args().collect();

        rpn(&args[1]);
    }