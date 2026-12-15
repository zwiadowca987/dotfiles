use std::io;

fn print_board(board: &[&str], player: &str) {
    println!("Now playing: {player}");
    println!(" {} | {} | {}", board[0], board[1], board[2]);
    println!("---|---|---");
    println!(" {} | {} | {}", board[3], board[4], board[5]);
    println!("---|---|---");
    println!(" {} | {} | {}", board[6], board[7], board[8]);
}

fn update_status(board: &[&str], player: &str) {
    //
}

fn main() {
    let mut board = ["0", "1", "2", "3", "4", "5", "6", "7", "8"];
    let mut status = [0; 7]; // W, K, \, /
    let mut player = "X";

    loop {
        print_board(&board, player);

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let Ok(id) = input.trim().parse::<usize>() else {
            println!("Not a number");
            continue;
        };

        if id > 8 {
            println!("Choose 0-8!");
            continue;
        }

        if board[id] != "X" && board[id] != "O" {
            board[id] = player;

            update_status();

            if player == "X" {player = "O"} else {player = "X"};
        } else {
            println!("This spot is taken!");
        }

        //check win
    }
}
