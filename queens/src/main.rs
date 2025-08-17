#[derive(Debug)]
pub struct ChessPosition {
    pub rank: i32,
    pub file: i32,
}

#[derive(Debug)]
pub struct Queen {
    pub position: ChessPosition,
}

impl ChessPosition {
    pub fn new(rank: i32, file: i32) -> Option<Self> {

        if rank>=0 && rank<=7 && file>=0 && file<=7{
        return Some(ChessPosition{rank,file})
        } else{
           return  None;
        }

    }
}

impl Queen {
    pub fn new(position: ChessPosition) -> Self { Self{position}}

    pub fn can_attack(&self, other: &Queen) -> bool {

    if (self.position.rank-other.position.rank).abs()==(self.position.file-other.position.file).abs(){
        return true ;
    }else{
        return false;
    }

    }
}



fn main() {
    let white_queen = Queen::new(ChessPosition::new(2, 2).unwrap());
    let black_queen = Queen::new(ChessPosition::new(0, 4).unwrap());

    println!(
        "Is it possible for the queens to attack each other? => {}",
        white_queen.can_attack(&black_queen)
    );

    let white_queen = Queen::new(ChessPosition::new(1, 2).unwrap());
    let black_queen = Queen::new(ChessPosition::new(0, 4).unwrap());

    println!(
        "Is it possible for the queens to attack each other? => {}",
        white_queen.can_attack(&black_queen)
    );
}