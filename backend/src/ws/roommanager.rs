// this is used to stor tx state of each user how logs in ;

use std::{collections::HashMap, sync::Arc};

use tokio::sync::{Mutex, mpsc::Sender};
pub struct  User{
   pub  user_id : String,
   pub  tx: Sender<String>
}
pub struct  GameRoom{
    pub game_id : String,
    pub player1 : Option<User>,
    pub player2 : Option<User>
}


pub struct  Roommanager{
    pub  room:  Arc<Mutex<HashMap<String , GameRoom>>> // htis store  the specific game_room id with  the users details to whome we have to share the message;
}

impl Roommanager  {
    pub fn new()-> Self{
        Self { room: Arc::new(Mutex::new(HashMap::new())) }
    }


    pub async fn brodacast(&self , game_id:String , message:String){
        let mut  room  = self.room.lock().await;

        if let Some(user) = room.get_mut(&game_id){
            if let Some(player1) = &user.player1{
               let _ =  player1.tx.send(message.clone()).await;
            }

            if let Some(user) = room.get_mut(&game_id){
                if let Some(player2)  = &user.player2{
                    let _ = player2.tx.send(message.clone()).await;
                }
            }
        }

    }


    pub  async  fn addplayer(&self , game_id:String , player_id :String , tx:Sender<String>){

        let player = User{user_id : player_id , tx};

        let mut room = self.room.lock().await;
        if let Some(room) = room.get_mut(&game_id){
            if room.player1.is_none(){
                room.player1 = Some(player);
            }else {
                room.player2 = Some(player);
            }
        }else {
            // it have been not yet initialized yet 
            let new_room = GameRoom{
                game_id:game_id.clone(),
                player1 : Some(player),
                player2:None

            };
            room.insert(game_id, new_room);
        }
      
    }

    pub async  fn removeplayer(&self , game_id:String , player_id :String){
        let mut  room = self.room.lock().await;
        if let  Some(user) =  room.get_mut(&game_id){
            if let Some(p1) = &user.player1{
                if p1.user_id == player_id{
                    user.player1 = None
                }
            }

            if let Some(user) = room.get_mut(&game_id){
                if let Some(p2) = &user.player2{
                    if p2.user_id == player_id{
                        user.player2 = None;
                    }
                }
            }
        }
    }

    pub async  fn both_are_in(&self , game_id:String)->bool{
        let mut room = self.room.lock().await;
        if let Some(user) = room.get_mut(&game_id){
            user.player1.is_some() && user.player2.is_some()
                
        }else {
            return  false;
        }
    }
}





