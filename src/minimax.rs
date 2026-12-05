//! Your agent. Checkpoint 2 is the search; checkpoint 3 is the heuristic.

use std::time::Duration;

use crate::agent::Agent;
use crate::board::{Board, Cell, Position};
use crate::player::Player;

/// The type of a heuristic: any function that looks at a board and returns a score from
/// X's point of view. `score_only` and `my_heuristic` below both have this type.
pub type Heuristic = fn(&Board) -> i32;

/// What your agent is called in standings. Change this when you enter the tournament:
/// letters, digits and underscores only, up to 20 characters.
pub const AGENT_NAME: &str = "JeremysSupercoolBot";

pub struct Minimax {
    /// How many moves ahead to look. `usize::MAX` means all the way to the end.
    max_depth: usize,
    /// What this agent calls itself in standings.
    label: String,
    /// How to guess at a position it didn't finish searching.
    heuristic: Heuristic,
}

impl Minimax {
    /// Searches every line of play to the end of the game. Fine on 3x3, hopeless on 5x5.
    pub fn new() -> Minimax {
        Minimax { max_depth: usize::MAX, label: String::from(AGENT_NAME), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with `my_heuristic`. Depth 1 looks at each
    /// legal move and nothing further, which with `score_only` is exactly what `Greedy` does.
    pub fn with_depth(depth: usize) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{AGENT_NAME}(depth {depth})"), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with the function you pass. Give it a
    /// name, so you can tell two versions apart in the standings.
    ///
    /// ```ignore
    /// let agent = Minimax::with_heuristic(4, "score only", score_only);
    /// ```
    pub fn with_heuristic(depth: usize, label: &str, heuristic: Heuristic) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{label}(depth {depth})"), heuristic }
    }

    /// The best score the player to move can force from `board`, looking `depth` moves
    /// ahead. Scores are from X's point of view: X picks the biggest, O the smallest.
    fn search(&self, board: &mut Board, depth: usize) -> i32 {
        // Checkpoint 2. The recursive part.
        //   1. If the game is over, the score is `board.score()`. Nothing to search.
        //   2. If `depth` is 0, you have looked as far as you're allowed. Return the
        //      agent's guess: `(self.heuristic)(board)`. The parentheses around
        //      `self.heuristic` say "the function stored in this field", and the second
        //      pair calls it.
        //   3. Otherwise, for every legal move: apply it, call `search` on the result with
        //      one less depth, and undo it. X keeps the biggest score it sees, O the
        //      smallest. That is the whole algorithm.
        // `board.to_move()` tells you whose turn it is at this point in the search.
        if board.is_over() {
            return board.score();
        }

        if depth == 0 {
            return (self.heuristic)(board);
        }

        let maximizing = board.to_move() == Player::X;

        let mut best_score = if maximizing {
            i32::MIN
        } else {
            i32::MAX
        };

        for position in board.moves() {
            board.apply_move(position);

            let score = self.search(board, depth - 1);

            board.undo();

            if maximizing {
                best_score = best_score.max(score);
            } else {
              best_score = best_score.min(score);
            }
        }

        best_score
    }
}



impl Agent for Minimax {
    fn name(&self) -> String {
        self.label.clone()
    }


    fn choose_move(&self, board: &Board, _time_limit: Duration) -> Position {
    // Checkpoint 2. Same loop as `search`, except you keep the move, not just the score.
        // `board` is borrowed, so clone it first to have one you can apply moves to.
        // Applying a move here is the first level of the search, so call `search` with
        // `self.max_depth - 1`. The constructors make sure `max_depth` is at least 1.
    let mut board = board.clone();

    // Determine whose turn it is
    let maximizing = board.to_move() == Player::X;

    // Initialize the best score
    let mut best_score = if maximizing {
        i32::MIN
    } else {
        i32::MAX
    };

    // Start with the first legal move
    let mut best_move = board.moves()[0];

    // Explore every possible move
    for position in board.moves() {
        board.apply_move(position);

        // Recursively evaluate the move
        let score = self.search(&mut board, self.max_depth - 1);

        // Undo the move to restore the board
        board.undo();

        // Update the best move if we found a better score
        if (maximizing && score > best_score)
            || (!maximizing && score < best_score)
        {
            best_score = score;
            best_move = position;
        }
    }

    // Return the best move
    best_move
    }

}

/// The simplest heuristic: who is ahead right now. Ours, kept so you have something to
/// measure yours against.
pub fn score_only(board: &Board) -> i32 {
    board.score()
}

/// Your heuristic: a guess at how the game will end from a position that isn't finished.
/// Positive favors X, negative favors O, and the units are runs of three, like `score()`.
pub fn my_heuristic(board: &Board) -> i32 {
    // Checkpoint 3. `board.score()` is a reasonable first guess: it says who is ahead.
    // It's also blind to everything that hasn't finished yet. Make it see more.

    //Get's the size of the board
    let size = board.size();
    
    //4 possible directions of a run
    let directions: [(isize, isize); 4] = [
        (0,1),
        (1,0),
        (1,1),
        (1,-1),
    ];

    //storing the value of potential scoring opportunities
    let mut potential: i32 = 0;
    
    for row in 0..size{
        for col in 0..size{
            for(dr,dc) in directions{
                let end_row = row as isize + 2 * dr; //row of last cell in the run
                let end_col = col as isize + 2 * dc; //col of the last cell in the run
                
                //Checking whether the last cell is outside of the board, and skipping if it is
                if end_row < 0 
                || end_col < 0 
                || end_row >= size as isize
                || end_col >= size as isize 
                {
                    continue;
                }
                //getting the first cell of the run 
                let first = board.cell(row,col);

                //getting the second cell of the run
                let second = board.cell(
                    (row as isize + dr) as usize,
                    (col as isize + dc) as usize
                );

                //getting the third cll of the run 
                let third = board.cell(
                    end_row as usize,
                    end_col as usize,
                );

                let mut x_count = 0;
                let mut o_count = 0;
                let mut wall_count = 0;
                let mut empty_count = 0;

                for cell in [first, second, third]{
                    match cell{
                        Cell::X => x_count +=1,
                        Cell::O => o_count +=1,
                        Cell::Empty => empty_count +=1,
                        Cell::Wall => wall_count +=1,
                    }
                    
                    //Skip the run if there is a wall in the way
                    if wall_count > 0{
                        continue;
                    }

                    //Skip the run if both players have placed a mark.
                    if x_count >0 && o_count > 0{
                        continue;
                    }
                    //Rewarding X for being one move away from 3 in a row
                    if x_count == 2 && empty_count == 1{
                        potential += 3;
                    }
                    //Rewarding X for being two moves away from 3 in a tow
                    if x_count == 1 && empty_count == 2{
                        potential +=1;
                    }
                    //Reward O for being one move away 
                    if o_count == 2 && empty_count == 1{
                        potential += -3;
                    }
                    //Reward O for being 2 moves away
                    if o_count == 1 && empty_count == 2{
                        potential += -1;
                    }

                }
            }
        }

    }

    board.score() + potential

}

