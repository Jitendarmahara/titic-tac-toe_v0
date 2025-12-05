// this functions 

use actix_web::{HttpRequest, HttpResponse, cookie::time::OffsetDateTime, rt, web::{self, Payload}};
use actix_ws::{Message, handle};
use ::db::modles::{games::{check_game_status, get_next_turn, winner_id}, types::GameStatus};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::ws::{ messages::{ClientMessage, ServerMessage}, roommanager::Roommanager};
use crate:: db;

pub async  fn ws_handler(request:HttpRequest , body: Payload , room_manager:web::Data<Roommanager> , db : web::Data<db>)->Result<HttpResponse , actix_web::error::Error>{
    // we have to also do the extraction of the user_token ;
    let(response , mut  session , mut  stream) = handle(&request , body)?;
    let (tx , mut  rx) = mpsc::channel::<String>(32); // we can also change the return type of the message that we want;
    let room_manager_clone  = room_manager.clone();
    let db_clone  = db.clone();

    // first thread lissten for the messages 
    rt::spawn(async move{
        while let Some(message) = stream.recv().await{
            match  message {

                Ok(Message::Text(msg))=>{
                    // try to convert this message to struct hat we have;
                    if let Ok(client_msg) = serde_json::from_slice::<ClientMessage>(msg.as_bytes()){
                        match  client_msg {

                            ClientMessage::JoinGame { user_id, game_id }=>{
                                // we cant direclty add both the players to the room we need to check is this valid user or not;
                                match  db_clone.get_game_info(&game_id).await {
                                    Ok((player1_id ,player2_id))=>{
                                        if player1_id.to_string() == user_id || player2_id.to_string() == user_id{
                                            room_manager_clone.addplayer(game_id.clone(), user_id.clone(), tx.clone()).await
                                        }else{
                                            let err_msg = ServerMessage::Error { message: "u are not authorized to play".to_string()};
                                            let _ = tx.send(serde_json::to_string(&err_msg).unwrap()).await;
                                            break ;
                                        }
                                         // we also send the user there symbol what they will get as a move to play;
                                         // the symbol is decied how so ever is set to be the player1 get's x and other player get y
                             
                                          match  db_clone.get_user_symbol(&user_id, &game_id).await {
                                                Ok(symbol)=>{
                                                    let server_messg = ServerMessage::GameJoined { game_id:game_id.clone(), your_symbol: symbol };
                                                    let _ = tx.send(serde_json::to_string(&server_messg).unwrap()).await;
                                                }
                                                Err(e)=>{
                                                    println!("error while getting the symbol {}" , e)
                                                }
                                            }

                                            // check if both player are connected or not ;
                                        if room_manager_clone.both_are_in(game_id.clone()).await{
                                            let opt_msg = ServerMessage::OpponentConnected { message: "opponent connected successfully".to_string() };

                                            room_manager_clone.brodacast(game_id.clone(), serde_json::to_string(&opt_msg).unwrap()).await
                                        }
                                        


                                    }
                                    Err(e)=>{
                                        println!("error while joining the room may be wrong id {}" ,e);
                                        let err_msg = ServerMessage::Error { message: "Error in the game_id".to_string() };
                                        let _ = tx.send(serde_json::to_string(&err_msg).unwrap()).await;
                                    }
                                }
                            }

                            ClientMessage::MakeMove { game_id, user_id, row, col }=>{
                                // here i update the db for the tabel move and then i will be transfering the moves through the websoket;
                                // first fetch the user symbol and get all the move to get the current count ;

                                match db_clone.check_place_exits(col, row, &game_id).await  {
                                    Ok(is_taken) if is_taken=>{
                                        let err_msg = ServerMessage::Error {
                                            message: "Position already taken".to_string(),
                                        };
                                        let _ = tx.send(serde_json::to_string(&err_msg).unwrap()).await;
                                        continue;
                                    }
                                    Err(e)=>{
                                        let err_msg = ServerMessage::Error {
                                            message: "Database error".to_string(),
                                        };
                                        let _ = tx.send(serde_json::to_string(&err_msg).unwrap()).await;
                                        continue;
                                        
                                    }
                                    _=>{}
                                }
                               if let Ok(symbol) =   db_clone.get_user_symbol(&user_id, &game_id).await{
                                if let Ok(moves) = db_clone.get_all_moves(&game_id).await{
                                    let move_num = moves.len() +1; // this means the will be the new move len();

                                   if  let Ok(val) = db_clone.insert_move(row, col, &user_id ,  move_num as i32, symbol, &game_id).await{
                                    println!("updated mvoes Successfully" );
                                    // now get all the updates moves check if some have won or not ;
                                    if let Ok(updated_move) = db_clone.get_all_moves(&game_id).await{
                                        let game_status = check_game_status(&updated_move);

                                       if  let Ok((player1_id , player2_id))  = db_clone.get_game_info(&game_id).await{
                                        // this next_turn will return the uuid of that user who has to play the nexturn;
                                        let next_turn = get_next_turn(&updated_move, &player1_id.to_string(), &player2_id.to_string());

                                        let move_msg = ServerMessage::MoveMade { row, col, symbol, next_turn : next_turn.clone(), player_id:user_id};

                                        // move broadecasted here ;
                                        room_manager_clone.brodacast(game_id.clone(), serde_json::to_string(&move_msg).unwrap()).await;

                                        // now we can check if this game is completed or not;

                                        if game_status == GameStatus::Completed{
                                            let winner_id = winner_id(&updated_move, symbol, game_status).unwrap();

                                           let _ = db_clone.update_game_after_move(&game_id, &winner_id.to_string(), game_status, &next_turn, Some(OffsetDateTime::now_utc())).await;
                                           // notify both the player about the game end logic;
                                           let msg = ServerMessage::GameStatus { game_id:game_id.clone(), status: "Completed".to_string(), winner_id:winner_id.to_string(), message: "the game has finished".to_string() };
                                           room_manager_clone.brodacast(game_id.clone(), serde_json::to_string(&msg).unwrap()).await;
                                        }
                                        else if game_status == GameStatus::Draw{
                                           let _ =  db_clone.update_game_after_move(&game_id,   &Uuid::nil().to_string()   ,  game_status, &next_turn, Some(OffsetDateTime::now_utc())).await;

                                           let msg = ServerMessage::GameStatus { game_id:game_id.clone(), status: "Draw".to_string(), winner_id: Uuid::nil().to_string(), message: "The game ended in a draw".to_string()};

                                           room_manager_clone.brodacast(game_id.clone(), serde_json::to_string(&msg).unwrap()).await;
                                        }else{
                                            // just updat the db a let the game continues ;
                                            let _ = db_clone.update_game_after_move(&game_id, &Uuid::nil().to_string(), GameStatus::Inprogress, &next_turn, None).await;
                                        }
                                       }
                                    }
                                   }
                                }
                               }
                            }


                            ClientMessage::LeaveRoom { game_id, user_id }=>{
                                room_manager_clone.removeplayer(game_id, user_id).await;
                                break;
                            }
                        }
                    }
                }
                _=>{

                }

                Err(e)=>{

                }
            }
        }
    });
    // second thread the reciver thread that wait for the data and send to the user;

    rt::spawn(async move{
        while let Some(message) = rx.recv().await{
          let _ =   session.text(message).await;
        }
    });

    Ok(response)
}