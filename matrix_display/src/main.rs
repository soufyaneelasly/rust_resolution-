pub struct Matrix(pub Vec<Vec<i32>>);

impl Matrix {
        let mut papa=Vec::new();

    pub fn new(slice: &[&[i32]]) -> Self {
        // Matrix(slice.iter())
        for x in slice{
            papa.push(x.to_vec());
            
        }

        return Self(papa);
    }
}

use std::fmt;

impl fmt::Display for Matrix {


    



}




fn main() {
    let matrix = Matrix::new(&[&[1, 2, 3], &[4, 5, 6], &[7, 8, 9]]);
    println!("{}", matrix);
}