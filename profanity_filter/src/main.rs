pub fn check_ms(message: &str) -> Result<&str, &str> {
    // todo!()

if message.is_empty()|| message.contains("stupid"){
    return Err("ERROR: illegal");
}else{
    return Ok(message);
}

}






 #[test]
fn test_error_ms() {
    ["", "stupid", "you are stupid"]
        .into_iter()
        .for_each(|m| assert_eq!(Err("ERROR: illegal"), check_ms(m)));
}

#[test]
fn test_ok_ms() {
    [
        "get out of the car",
        "no!",
        "get the werewolf",
        "wait the what...",
    ]
    .into_iter()
    .for_each(|m| assert_eq!(Ok(m), check_ms(m)));
}
