pub fn inv_pyramid(v: String, i: u32) -> Vec<String> {
let mut  myvec =Vec::new();

    if i==0{
        return myvec;
    }
    

let mut temp1=String::new();
let mut temp2=String::new();

// let mut i=0;
for l in 1..=i{
    temp1=" ".repeat(l as usize);
    
    temp2=v.repeat(l as usize);
    myvec.push(format!("{}{}",temp1,temp2));

}
for l in 1..=i-1{
    temp1=" ".repeat((i-l) as usize);
    
    temp2=v.repeat((i-l) as usize);
    myvec.push(format!("{}{}",temp1,temp2));

}


return myvec;




}



fn main() {
    println!("{:?}", inv_pyramid(String::from("&"), 8));
}

#[test]
fn it_works() {
    let data_sets = vec![
        vec![],
        vec![" #"],
        vec![" a", "  aa", " a"],
        vec![
            " >",
            "  >>",
            "   >>>",
            "    >>>>",
            "     >>>>>",
            "    >>>>",
            "   >>>",
            "  >>",
            " >",
        ],
        vec![
            " &",
            "  &&",
            "   &&&",
            "    &&&&",
            "     &&&&&",
            "      &&&&&&",
            "       &&&&&&&",
            "        &&&&&&&&",
            "       &&&&&&&",
            "      &&&&&&",
            "     &&&&&",
            "    &&&&",
            "   &&&",
            "  &&",
            " &",
        ],
    ];
    assert_eq!(inv_pyramid(String::from("#"), 0), data_sets[0]);
    assert_eq!(inv_pyramid(String::from("#"), 1), data_sets[1]);
    assert_eq!(inv_pyramid(String::from("a"), 2), data_sets[2]);
    assert_eq!(inv_pyramid(String::from(">"), 5), data_sets[3]);
    assert_eq!(inv_pyramid(String::from("&"), 8), data_sets[4]);
}