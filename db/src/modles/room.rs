use crate::{db, modles::types::{ AddMoves, CreateRoomResponse, GameIdResponse, GameResponse, GameStartResponse, GameStatus, Moves, Player, RoomData}};
use anyhow::{Ok, Result};
use sqlx::types::time::OffsetDateTime;
use uuid::Uuid;
impl  db {

    // her the room is created only;
    pub async  fn crate_room( &self , player1_id: &String )->Result<CreateRoomResponse>{

        let player1_uuid = Uuid::parse_str(&player1_id).expect("error in parsing the uuid");
        let res = sqlx::query_as!(
            CreateRoomResponse,
            "INSERT INTO room (player1_id, status, created_at, updated_at)
            VALUES ($1, 'wating', NOW(), NOW())
            RETURNING id",
            player1_uuid
        ).fetch_one(&self.pool).await?;   

        Ok(CreateRoomResponse { id: res.id })

    }

    // as some one joins the room we need to also start the haem 
    pub async  fn join_room(&self , player2_id : &String , room_id: &String)-> Result<GameStartResponse>{
        let room_uuid = Uuid::parse_str(&room_id).expect("error in parsing the uuid");
        let player2_uuid = Uuid::parse_str(&player2_id).expect("error in paerisn the uuid");
        let res = sqlx::query_as!( CreateRoomResponse , "UPDATE room SET player2_id = $1 , status = 'stated' , updated_at = NOW() WHERE id = $2 RETURNING id", player2_uuid , room_uuid).fetch_one(&self.pool).await?;
        let room_data = sqlx::query_as!( RoomData , "SELECT player1_id FROM room WHERE id = $1" , room_uuid).fetch_one(&self.pool).await?;
        let player1_id = room_data.player1_id;
        // her initialize the game;
        let game_res = sqlx::query_as!(GameStartResponse , "INSERT INTO game(room_id , player1_id , player2_id , status , created_at , updated_at , current_turn) VALUES( $1 , $2 , $3 , 'progres' , NOW() , NOW() , $4) RETURNING room_id , player1_id , player2_id" , room_uuid , player1_id , player2_uuid , player1_id).fetch_one(&self.pool).await?;
        Ok(game_res)
    }



    pub async  fn get_game_history(&self , user_id: &String , limit : i64) -> Result<Vec<GameResponse>>{
        let user_uuid = Uuid::parse_str(&user_id).expect("error in parsing");
         let games = sqlx::query!(
            "SELECT 
                g.id as game_id,
                g.room_id,
                g.player1_id,
                g.player2_id,
                g.winner_id,
                g.status:: text as status,
                COUNT(m.id)::int4 as move_count,
                EXTRACT(EPOCH FROM (g.ended_at - g.created_at))::int8 as duration,
                g.ended_at,
                u1.username as player1_username,
                u2.username as player2_username
             FROM game g
             LEFT JOIN \"move\" m ON g.id = m.game_id
             LEFT JOIN users u1 ON g.player1_id = u1.id
             LEFT JOIN users u2 ON g.player2_id = u2.id
             WHERE g.player1_id = $1 OR g.player2_id = $1
             GROUP BY g.id, u1.id, u2.id
             ORDER BY g.ended_at DESC 
             LIMIT $2",
            user_uuid,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

    // know map over it creat the GameResponse struct ;

    let game_history = games.into_iter().map(|row|{

        let  result = match  row.winner_id {
            Some(id) if id == user_uuid => "win".to_string(),
            Some(_) => "loose".to_string(),
            None => "draw".to_string()
        };
        GameResponse{
            room_id : row.room_id,
            winner: row.winner_id.unwrap(),
            player1: Player{
                user_id:row.player1_id,
                user_name: row.player1_username
            },
            player2: Player { user_id: row.player2_id, user_name: row.player2_username },
            result,
            moves:row.move_count.unwrap(),
            duration:row.duration.unwrap(),
        }

    }).collect();
    Ok(game_history)
    }



    pub async  fn game_id_history(&self , game_id : &String)->Result<GameIdResponse>{
        let game_id = Uuid::parse_str(&game_id).expect("error while parsig the uuid");
        let game = sqlx::query!("
        SELECT g.id AS game_id , g.room_id , g.player1_id,  g.player2_id,
        g.winner_id , g.status::text as status, g.ended_at , u1.username AS player1_username , u2.username AS player2_username
        FROM game g LEFT JOIN users u1 ON g.player1_id = u1.id LEFT JOIN users u2 ON g.player2_id = u2.id
        WHERE g.id = $1
        ", game_id).fetch_one(&self.pool).await?;


        let moves_data = sqlx::query!("
        SELECT row , col , game_id , player_id , move_number ,symbol ,  created_at FROM \"move\" WHERE  game_id = $1
        " , game_id).fetch_all(&self.pool).await?;

        let moves = moves_data.into_iter().map(|f| {
            Moves{
                row:f.row,
                col:f.col,
                created_at:f.created_at,
                player_id: f.player_id,
                symbol: f.symbol,
                move_number:f.move_number
            }

        }).collect();

       Ok(GameIdResponse{
            room_id:game.room_id,
            winner:game.winner_id.unwrap(),
            player1:Player { user_id: game.player1_id ,  user_name: game.player1_username },
            player2:Player { user_id: game.player2_id, user_name: game.player2_username },
            moves,
            completedat:game.ended_at.unwrap()
        })

        
    }


    pub async  fn  check_place_exits( &self , col : i32 , row : i32 , game_id : &String) -> Result<bool>{
        let game_uuid = Uuid::parse_str(&game_id).expect("error in parsing the uuid");

        let res = sqlx::query!("SELECT col , row FROM \"move\" WHERE game_id = $1" , game_uuid).fetch_all(&self.pool).await?;
        let exits = res.iter().any(|f| f.col == col && f.row == row);
        Ok(exits)
    }
    // player 1 will recive the x move and player two will recive the 0;
   pub  async  fn get_user_symbol(&self , user_id: &String  , game_id : &String)->Result<char>{
        let user_uuid = Uuid::parse_str(&user_id).expect("error while parsign the uuid");
        let game_uuid = Uuid::parse_str(&game_id).expect("error whiel parsing the uuid");
        let res = sqlx::query!("SELECT player1_id FROM game WHERE id = $1" , game_uuid).fetch_one(&self.pool).await?;

        let symbol = if res.player1_id == user_uuid {'x'} else {'o'};

        Ok(symbol)
    }


   pub  async  fn insert_move(&self , row:i32 , col : i32 , player_id: &String , move_num:i32 , symbol:char , game_id : &String  )->Result<Moves>{
        let game_uuid = Uuid::parse_str(&game_id).expect("expect while parsing the uuid");
        let player_uuid = Uuid::parse_str(&player_id).expect("error while parsing the uuid");
        let res = sqlx::query!("INSERT INTO \"move\"( game_id , row , col , player_id , move_number , symbol , created_at) VALUES($1 , $2 , $3 , $4 , $5 , $6 , NOW()) RETURNING id , player_id , move_number , row , col , symbol , created_at", game_uuid , row , col , player_uuid , move_num , symbol.to_string()).fetch_one(&self.pool).await?;

        Ok(Moves { row:res.row, col:res.col, player_id: res.player_id, created_at: res.created_at, symbol:res.symbol , move_number:res.move_number})
    } 

   pub  async fn get_all_moves(&self , game_id : &String) -> Result<Vec<Moves>>{
        let game_uuid = Uuid::parse_str(&game_id).expect("errroe while parssing the uuid");
        let res = sqlx::query_as!(Moves , "SELECT player_id , col , row , move_number , symbol , created_at  FROM move WHERE id = $1" , game_uuid).fetch_all(&self.pool).await?;

        Ok(res)
    }


    pub async fn update_game_after_move(&self ,game_id : &String, winner_id:&String , status: GameStatus , current_trun: &String , ended_at : Option<OffsetDateTime>)-> Result<()>{
        let game_uuid = Uuid::parse_str(&game_id).expect("error while parsing the uuid");
        let winner_uuid = Uuid::parse_str(&winner_id).expect("error while parsig tht uuid");
        let current_turn_uudi  = Uuid::parse_str(&current_trun).expect("error while parsing the uuid");
        sqlx::query!("UPDATE game SET winner_id = $1 , status = $2 , current_turn =$3 , ended_at = $4 , updated_at = NOW() WHERE id = $5" ,winner_uuid , status as GameStatus , current_turn_uudi , ended_at , game_uuid );
        Ok(())
    }


      pub async fn get_game_info(
        &self,
        game_id: &str,
    ) -> Result<(Uuid, Uuid)> {
        let game_uuid = Uuid::parse_str(game_id)?;

        let game = sqlx::query!(
            "SELECT player1_id, player2_id FROM game WHERE id = $1",
            game_uuid
        )
        .fetch_one(&self.pool)
        .await?;

        Ok((game.player1_id, game.player2_id))
    }

    pub async  fn get_gameid_by_roomid(&self , room_id:String)->Result<String>{
        let room_uuid = Uuid::parse_str(&room_id).expect("error while parsing the uuid");
        let game_id = sqlx::query!("SELECT id AS game_id FROM game WHERE room_id = $1" , room_uuid).fetch_one(&self.pool).await?;

        Ok(game_id.game_id.to_string())
    }

}