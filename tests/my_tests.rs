//! Your tests of the board. Checkpoint 1 asks for at least three, on `score`.
//!
//!     cargo test --test my_tests
//!
//! Build a position with `Board::from_rows`, and assert what `score()` should say.
//! Think about what could go wrong in a `score` that passes a few easy cases: a
//! direction it forgets, an edge it runs off, a run it counts twice or not at all.

use tictactoe::board::Board;

#[test]
fn example_a_row_for_x() {
    let board = Board::from_rows(&["XXX", "OO.", "..."]);
    assert_eq!(board.score(), 1);
}

// Your tests go below. Give each one a name that says what it checks.


//Test 1: Tests that three O's in a row subracts a point
#[test]
fn three_O_in_a_row(){
    let board = Board::from_rows(&[
        "...",
        "OOO",
        "X.X",
    ]);
    assert_eq!(board.score(), -1);
}

//Test 2: Tests that a diagonal of three X's adds one point
#[test]
fn three_x_diagonally(){
    let board = Board::from_rows(&[
        "X..",
        ".X.",
        "..X",

    ]);
    assert_eq!(board.score(), 1);
}

//Test 3: Tests that four consecutive X's counts as 2 runs
#[test]
fn overlapping_x(){
    let board = Board::from_rows(&[
        "XXXX.",
        ".....",
        ".....",
        ".....",
        ".....",
    
    ]);
    assert_eq!(board.score(), 2);
}