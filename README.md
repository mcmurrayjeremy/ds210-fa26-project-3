# Project 3: Tic Tac Toe

**Author:** Jeremy McMurray

**GitHub username:** mcmurrayjeremy

**Agent name for the tournament:** JeremysSupercoolBot

 _letters, digits and underscores, up to 20 characters. Set `AGENT_NAME` in `src/minimax.rs` to match_ 



### Getting started

You will write a Tic Tac Toe board, an agent that plays it by searching ahead, and a tournament that plays agents against each other. Run everything from this top folder:

```bash
cargo run -- human random                   # play against a random agent, 3x3
cargo run -- human minimax                  # play against your agent, once it exists
cargo run -- minimax greedy --board walls   # your agent against Greedy, 5x5 with walls
cargo run -- tournament --board walls       # everyone against everyone
cargo run --bin arena                       # your heuristics against each other
cargo run -- --help                         # the full list of options
```

Until you write the board, every one of these stops with `not yet implemented`.

### The files

```
src/board.rs        checkpoint 1. The board: moves, apply and undo, score, game over
src/minimax.rs      checkpoint 2, then 3. Your agent
src/tournament.rs   checkpoint 3. The round robin
tests/my_tests.rs   checkpoint 1. Your tests of the board
src/bin/arena.rs    checkpoint 3. A playground for pitting heuristics against each other

src/agent.rs        the Agent trait, and FirstMove, Random, Greedy, and Human
src/game.rs         plays one game between two agents, with a clock
src/layout.rs       starting boards: bigger, with or without walls
src/player.rs       X and O
src/main.rs         the command line
tests/cp1.rs, cp2.rs, cp3.rs   the checkpoint tests
```

**Change only those five files**, plus the writeup at the bottom of this one. Your agent has to compile against our copy of everything else when it enters the tournament, so anything you change outside `minimax.rs` won't come with it. The arena is a scratch pad and isn't graded.


### Running your tests

There is one test file per checkpoint, plus your own. Run them from this top folder:

```bash
cargo test --test cp1        # the board
cargo test --test my_tests   # your tests of the board
cargo test --test cp2        # Minimax on 3x3
cargo test --test cp3        # 5x5, the heuristic, and the round robin
cargo test                   # all of them
```

Add part of a test's name to run just the matching ones: `cargo test --test cp1 undo`.

**If a test hangs**, your search is looking too far ahead. Full minimax on a 5x5 board never finishes, which is what checkpoint 3's depth limit is for. Press Ctrl-C and run the one test on its own.

## Your writeup

Answer the questions from the project handout here, under the headings below. Leave the headings where they are, and leave everything above this line alone. Answers should be about 2-3 sentences per question unless the handout says otherwise.

**Write the answers yourself.** AI can help you understand a question, but the words here have to be yours. The AI citation at the end is required: what you used, for what, and how. If you used none, say so.

### 1. Clone or undo

    In Search(), I apply the move and then undo it, instead of creating a whole new board with clones each time. This allows me to reuse the same board. Cloning before every move would cost additional memory space and execution time. 

### 2. One trait, many agents

    Using the current design, a classmate can make their own struct to implement the Agent trait without needing to change existing agents. The enum design would require modifying the existing enum, which requires adding another branch to the match statement. However, the enum design would make managing the different agent types easier because it’s centralized.

### 3. Why `Vec<Box<dyn Agent>>`

    Vec<Agent> won’t compile because Agent is a trait, not a concrete type. Vec<dyn Agent> won’t compile because different structs implementing Agent could have different memory sizes, and a vec needs that information for it to be stored. Box<dyn Agent> stores the agent on the heap with a fixed-size pointer.
### 4. How big is the tree

Board size
Depth 2
Depth 3
Depth 4
5x5
0.002s
0.022s
0.348s
7x7
0.006s
0.255s
11.43s (forfeit)

An empty n by n board has n^2 possible moves, and each move after is n^2 - 1. So number of leaves = (n^2)!/(n^2-d)!
Increasing the board size from 5x5 to 7x7 increases the amount of leaves by about 15 times. Increasing the depth by one multiplies the number of remaining cells with the number of leaves. 
Since the max amount of possibilities is n^2, the big O notation is approximately O(n^2)

### 5. Your heuristic

My heuristic evaluates potential scoring opportunities, with a point system as an incentive to make the correct move. It rewards two matching symbols with an empty third cell more than a single symbol with two empty cells.
 #  Name                 Points  Wins  Draws  Losses
  1  mine(depth 4)           127    40      7       1
  2  mine(depth 2)           111    34      9       5
  3  score only(depth 4)      53    15      8      25
  4  score only(depth 2)      42    11      9      28
  5  Greedy                    8     1      5      42
The Heuristic mattered more than depth. Improving the heuristic increased our points by almost 70, whereas increasing depth alone only increased our points by 11. Something that surprised me was that my heuristic at depth 2 outperformed the score only at depth 4, despite searching fewer moves ahead.

### 6. Process

When implementing score() in Checkpoint 1, I used col + 2 + dc to calculate the third cell. This caused errors and did not pass the tests. I corrected it to col + 2 * dc to properly locate the third cell. This can be shown in commit 0391746. If I had another week I would try to implement the Alpha-Beta pruning to reduce unnecessary searches without exceeding the time limit. 
### AI citation
I used ChatGPT throughout the project for checking and understanding bugs that I had. I also used it to answer these questions, it was particularly useful in helping me understand the mathematical equations for the leaf count. 