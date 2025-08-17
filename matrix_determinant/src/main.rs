

pub fn matrix_determinant(matrix: [[isize; 3]; 3]) -> isize {
let [a,b,c]=matrix[0];
let [d,e,f]=matrix[1];
let [g,h,i]=matrix[2];
return a*(e*i-f*h)-b*(d*i-g*f) + c*(d*h-e*g);


}







fn main() {
    let matrix = [[1, 2, 4], [2, -1, 3], [4, 0, 1]];

    println!(
        "The determinant of the matrix:\n|1  2  4|\n|2 -1  3|  = {}\n|4  0  1|",
        matrix_determinant(matrix)
    );
}