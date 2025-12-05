use sqlx::types::{chrono::{DateTime, Utc}, time::OffsetDateTime};
use uuid::Uuid;

pub struct  CreateRoomResponse{
   pub  id :String,
}
pub struct RoomData {
    pub player1_id: Uuid,
}

pub struct  GameStartResponse{
    pub room_id: Uuid,
    pub player1_id:Uuid,
    pub player2_id:Uuid

}


pub struct  GameHistoryResponse{
    pub games : Vec<GameResponse>
}

pub struct GameResponse{
    pub room_id: Uuid,
    pub winner : Uuid,
    pub player1 : Player,
    pub player2 : Player,
    pub result : String,
    pub moves : i32,
    pub duration : i64,
}

pub struct Player{
    pub user_id: Uuid,
    pub user_name: String
}

pub struct GameIdResponse{
    pub room_id: Uuid,
    pub winner : Uuid,
    pub player1 : Player,
    pub player2 : Player,
    pub moves : Vec<Moves>,
    pub completedat : OffsetDateTime,

}

#[derive(PartialEq , Clone )]
pub struct Moves{
   pub  row:i32,
   pub col:i32,
   pub player_id:Uuid,
   pub  created_at : Option<OffsetDateTime>,
   pub symbol: String,
   pub move_number:i32
}


pub struct AddMoves{
    pub col : i32,
    pub row : i32,
    pub player_id:Uuid,
    pub symbol : String,
    pub status: String, // progress or completd or // initialized;
    pub result : String ,// win // lose / draw // null; 
    pub game_id:String
}




#[derive(PartialEq , Clone, Copy)]
#[derive(sqlx::Type)]
#[sqlx(type_name = "status" , rename_all = "lowercase")]
pub enum GameStatus{
    Completed,
    Inprogress,
    Draw,
    Uninitialized
}

