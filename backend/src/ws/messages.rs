use serde::{Deserialize, Serialize};

#[derive(Serialize , Deserialize , Debug , )]
pub enum ClientMessage{
    #[serde(rename = "join_game")]
    JoinGame{
        user_id:String,
        game_id:String
    },
    #[serde(rename = "make_move")]
    MakeMove{
        game_id:String,
        user_id:String,
        row : i32 ,
        col : i32,
    },
    #[serde(rename = "leave_room")]
    LeaveRoom{
        game_id:String,
        user_id:String,
    }
}


#[derive(Serialize , Deserialize , Debug)]
pub enum  ServerMessage {
    #[serde(rename = "game_joined")]
    GameJoined{
        game_id:String,
        your_symbol: char
    },
    #[serde(rename = "error")]
    Error{
        message:String
    },
    #[serde(rename = "opponent_connected")]
    OpponentConnected{
        message :String
    },
    #[serde(rename = "move_made")]
    MoveMade{
        row:i32 ,
        col:i32,
        symbol:char,
        next_turn:String,
        player_id:String,
    },
    GameStatus{
        game_id:String,
        status:String,
        winner_id:String,
        message: String
    }
}