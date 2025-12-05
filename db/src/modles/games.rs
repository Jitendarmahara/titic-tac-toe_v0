use uuid::Uuid;
use crate::modles::types::{GameStatus, Moves,};
    // first we will build the board interally form db and then we check if someone have won or not
    pub fn make_board(moves : &[Moves])->[[Option<char> ; 3] ; 3]{
        let mut board:[[Option<char>;3];3]   = [[None ; 3] ; 3];

        for m in moves{
            board[m.row as usize][m.col as usize] = Some(m.symbol.chars().next().unwrap());
        }
        board
    }


   pub   fn if_won(symbol:char , moves : &[Moves])->bool{
        let board = make_board(moves);

        for row in board {
            if row.iter().all(|&f| f == Some(symbol)){  // here the &f is defrefrenig the &option<char> to comapre the actual value;
                return  true;
            }
        }


        for col in 0..3{
            if board.iter().all(|&f| f[col] == Some(symbol)){
                return  true;
            }
        }

        // checkig the diagonals if some_one has won or not;

        if board[0][0] == Some(symbol) && board[1][1] == Some(symbol) && board[2][2] == Some(symbol){
            return  true;
        }

        if board[0][3] == Some(symbol) && board[1][1] == Some(symbol) && board[2][0]==Some(symbol){
            return  true;
        }
        return  false;
    }

    pub fn  check_game_status( moves : &[Moves])->GameStatus{
        if  if_won('x', moves){
            return  GameStatus::Completed;
        }

        if  if_won('o', moves){
           return  GameStatus::Completed;
        }

        if moves.len() == 9 {
            return GameStatus::Draw;
        }

        GameStatus::Inprogress
    }


    pub fn winner_id(moves : &[Moves] , symbol:char , status:GameStatus)->Option<Uuid>{
        if status == GameStatus::Completed{
            if if_won('x', moves){
               return  moves.iter().find(|f|f.symbol.chars().next().unwrap() == symbol).map(|m| m.player_id);
            }

            if if_won('o', moves){
                return  moves.iter().find(| f| f.symbol.chars().next().unwrap() == symbol).map(|f| f.player_id);
            }

        }
        None
    }
    pub fn get_next_turn(moves: &[Moves] , player1_id: &String , player2_id : &String)->String{

        if moves.is_empty(){
            return player1_id.clone() ;
        }

        let last_move  = &moves[moves.len() -1];
        if last_move.player_id.to_string() == player1_id.clone(){
            return player2_id.clone();
        }

        player1_id.clone()
    }





