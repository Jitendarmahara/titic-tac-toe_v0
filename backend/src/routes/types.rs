use uuid::Uuid;

pub struct  CreateRoomResponse{
   pub id :String,
}

pub struct QueryInfo{
    pub room_id : String
}


pub struct AddMoveResponse{
    pub status:AddStatus,
    pub winner_id : Option<Uuid>,
    pub move_count : i32,
    pub current_turn: Option<Uuid>

}

pub struct AddMoveRequest {
    pub game_id: String,
    pub row: i32,
    pub col: i32,
}

pub enum  AddStatus{
    Success,
    Failure
}