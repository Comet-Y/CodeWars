fn is_solved(board: &[&[u8; 3]; 3]) -> i8 {
    for i in 0..3{
        if board[i][0]!=0&&board[i][0]==board[i][1]&&board[i][1]==board[i][2]{
            return board[i][0] as i8;
        }
    }
    for i in 0..3{
        if board[0][i]!=0&&board[0][i]==board[1][i]&&board[1][i]==board[2][i]{
            return board[0][i] as i8
        }
    }
    if board[0][0]!=0&&board[0][0]==board[1][1]&&board[1][1]==board[2][2]{
        return board[0][0] as i8;
    }
    if board[0][2]!=0&&board[0][2]==board[1][1]&&board[1][1]==board[2][0]{
        return board[0][2] as i8
    }
    for board in board{
        for &mass in board.iter(){
            if mass==0 {
                return -1;
            }
        }
    }
    0

}

// Add your tests here.
// See https://doc.rust-lang.org/stable/rust-by-example/testing/unit_testing.html

#[cfg(test)]
mod tests {
    use super::is_solved;
        
    fn dotest(board: &[&[u8; 3]; 3], expected: i8) {
        let actual = is_solved(board);
        assert!(actual == expected, "With board = {board:?}\nExpected {expected} but got {actual}")
    }

    #[test]
    fn fixed_tests() {
        for (board, expected) in [
            ([&[0, 0, 1], &[0, 1, 2], &[2, 1, 0]], -1),
            ([&[1, 1, 1], &[0, 2, 2], &[0, 0, 0]], 1),
            ([&[2, 1, 2], &[2, 1, 1], &[1, 1, 2]], 1),
            ([&[2, 1, 2], &[2, 1, 1], &[1, 2, 1]], 0),
            ([&[0,0,2],&[0,0,0],&[1,0,1]],-1),
            ([&[0, 2, 1], &[0, 0, 2], &[0, 1, 0]],-1),
        ] {
            dotest(&board, expected);
        }
    }
}