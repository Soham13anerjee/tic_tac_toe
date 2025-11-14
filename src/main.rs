use std::io::*;

const PLAYER_X: char = 'X';
const PLAYER_O: char = 'O';

const BOARD_SIZE: usize = 3;
type Board = [[char; BOARD_SIZE]; BOARD_SIZE];

fn initialize_board() -> Board {
    return [[' '; BOARD_SIZE]; BOARD_SIZE];
}

fn print_board(board: &Board) {
    for row in board.iter() {
        for cell in row.iter() {
            print!("|{}", cell);
        }
        println!("|");
    }
}

fn get_player_input(player: char, board: &Board) -> (usize, usize) {
    loop {
        let mut input = String::new();
        input.clear();
        println!("Player {}, enter your move (row and column): ", player);
        stdin().read_line(&mut input).expect("Failed to read line");
        let inputs: Vec<usize> = input
            .trim()
            .split_whitespace()
            .flat_map(str::parse::<usize>)
            .collect();
        let (row, col) = (inputs[0], inputs[1]);
        if inputs.len() != 2 {
            println!("Invalid input! Please enter two numbers.");
            continue;
        }
        if row >= BOARD_SIZE as usize || col >= BOARD_SIZE as usize {
            continue;
        }
        if board[row as usize][col as usize] != ' ' {
            println!("Cell already occupied! Try again.");
            continue;
        }
        return (row, col);
    }
}

fn check_winner(board: &Board, player: char) -> bool {
    for row in 0..BOARD_SIZE {
        if board[row][0] == player && board[row][1] == player && board[row][2] == player {
            return true;
        }
    }
    for col in 0..BOARD_SIZE {
        if board[0][col] == player && board[1][col] == player && board[2][col] == player {
            return true;
        }
    }
    if board[0][0] == player && board[1][1] == player && board[2][2] == player {
        return true;
    }
    if board[0][2] == player && board[1][1] == player && board[2][0] == player {
        return true;
    }
    return false;
}

fn check_draw(board: &Board) -> bool {
    for row in board {
        for cell in row {
            if *cell == ' ' {
                return false;
            }
        }
    }
    return true;
}

fn play_game(board: &mut Board) {
    let mut current_player = PLAYER_X;
    loop {
        print_board(&board);
        let (row, col) = get_player_input(current_player, board);
        board[row][col] = current_player;

        let winner: bool = check_winner(board, current_player);
        if winner {
            print_board(&board);
            println!("Player {} wins!", current_player);
            break;
        }

        if check_draw(board) {
            print_board(&board);
            println!("It's a draw!");
            break;
        }

        current_player = if current_player == PLAYER_X {
            PLAYER_O
        } else {
            PLAYER_X
        };
    }
}

fn main() {
    println!("Welcome to Tic Tac Toe Game");
    let mut board: Board = initialize_board();
    play_game(&mut board);
}
