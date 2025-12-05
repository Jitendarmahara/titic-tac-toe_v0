use std::env;

use actix_web::{Error, web::{self, Json, Query , }};
use db::db;
use ::db::modles::{games::{check_game_status, get_next_turn, make_board, winner_id}, types::{GameStartResponse, GameStatus}};
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{middleware::jwtclaims, routes::types::{AddMoveRequest, AddMoveResponse, AddStatus, CreateRoomResponse, QueryInfo}};

#[derive(Serialize , Deserialize)]
pub struct  UserRequest{
   pub  username:String,
   pub password:String
}
#[derive(Serialize , Deserialize)]
pub struct  UserResponse{
   pub  id: Uuid
}

pub struct SigninResponse{
   pub  token: String
}

#[derive(Serialize , Deserialize)]
pub struct Claim{
    pub sub:String,
    pub exp : usize
}
impl Claim {
    pub fn new(sub:String)->Self{
        Claim { sub, exp: 10000000000000000 }
    }
}


pub async   fn create_user(db : web::Data<db> , body: Json<UserRequest>)->Result<Json<UserResponse> , actix_web::Error>{
    let user = db.create_user(&body.username, &body.password).await.map_err(|e| actix_web::error::ErrorConflict(e.to_string()))?;
    Ok(Json(UserResponse{
        id:user.id
    }))
}


pub async  fn sign_in(db: web::Data<db> , body: Json<UserRequest>)->Result<Json<SigninResponse> , actix_web::Error>{
    let user = db.get_user_details(&body.username ).await.map_err(|e| actix_web::error::ErrorForbidden("user not found in database {}".to_string()))?;
    if user.password != body.password{
       return   Err(actix_web::error::ErrorForbidden("somethign wrong with email or password".to_string()));
    };

    let token = encode(&Header::default(), &Claim::new(user.id.to_string()), &EncodingKey::from_secret(env::var("KEY_SECRET").unwrap().as_bytes())).map_err(|e| actix_web::error::ErrorConflict("failed to load the key".to_string()))?;
    Ok(Json(SigninResponse{
        token
    }))
}
// here i have to use the jwtclaims thing so i can claim the token here
pub async  fn make_room(db : web::Data<db> , claims:jwtclaims)->Result<Json<CreateRoomResponse> , actix_web::Error>{
    let user_id = claims.0.sub;
    
    let res = db.crate_room(&user_id).await.map_err(|e| actix_web::error::ErrorInternalServerError("failed to create the room"))?;
    Ok(Json(CreateRoomResponse{
        id : res.id
    }))
}


pub async  fn enter_room (db : web::Data<db> , claims:jwtclaims , query: Query<QueryInfo>) -> Result<Json<GameStartResponse> , actix_web::Error>{
    let user_id = claims.0.sub;
    let room_id = &query.room_id;
    let res = db.join_room(&user_id, room_id).await.map_err(|e| actix_web::error::ErrorInternalServerError("failed to create the table"))?;
    Ok(Json(res))
}



pub async  fn add_move(db:web::Data<db> , claims:jwtclaims , body: Json<AddMoveRequest>) -> Result<Json<AddMoveResponse> , actix_web::Error>{
    let id = claims.0.sub ;
    let user_uuid = Uuid::parse_str(&id).expect("error whiel parsing the uuid");
    let row = body.row;
    let col  = body.col;
    let game_id = &body.game_id;

    // check if that positon is fre to take the move

    let res = db.check_place_exits(col, row, &game_id).await.map_err(|e| actix_web::error::ErrorInternalServerError(format!("faliled to load the space {}" , e)))?;


    if res {
        let moves = db.get_all_moves(&game_id).await.map_err(|f| actix_web::error::ErrorInternalServerError("faile to get all moves"))?;

        return  Ok(Json(AddMoveResponse { status: AddStatus::Failure, winner_id: None, move_count: moves.len() as i32, current_turn: Some(user_uuid) }));
    }

    let symbol = db.get_user_symbol(&id, &game_id).await.map_err(|r| actix_web::error::ErrorInternalServerError(r))?;
    let move_number = 5; // for soem time being;
    let res  = db.insert_move(row, col, &id, move_number, symbol, &game_id).await.map_err(|f| actix_web::error::ErrorInternalServerError(f))?;

    let all_moves = db.get_all_moves(&game_id).await.map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

    let status =  check_game_status(&all_moves);
    let winner_id = winner_id(&all_moves, symbol, status);
    let board = make_board(&all_moves);

    // we need both players id to check who will play next;
    let (player1_id , player2_id) = db.get_game_info(&game_id).await.map_err(|f| actix_web::error::ErrorInternalServerError(f))?;

    let next_turn = get_next_turn(&all_moves, &player1_id.to_string(), &player2_id.to_string());

    let next_turn_uuid = Uuid::parse_str(&next_turn).expect("error whiel parsing the uuid");

    let ended_at = if status == GameStatus::Completed {
        Some(chrono::Utc::now())
    } else {
        None
    };

    // updat the game useeslfuulu assume ;
   // db.update_game_after_move(&game_id, &winner_id, status, &next_turn, ended_at).await.map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

   Ok(Json(AddMoveResponse{
    status:AddStatus::Success,
    winner_id,
    move_count:move_number,
     current_turn: Some(next_turn_uuid)
}))

    
}


pub async  fn get_history()-> Result<() , Error>{
    Ok(())

}

pub async fn get_gameid_history() -> Result<() , actix_web::Error>{
    Ok(())
    
}