use crate::db;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::types::Uuid;

#[derive(Serialize , Deserialize)]
pub struct  User{
   pub  id: Uuid
}

pub struct GetUserResponse{
    pub username:String,
    pub password:String,
    pub id:Uuid
}
impl  db{
    pub async  fn create_user( &self , username:&String ,password: &String )-> Result<User>{
       let u =  sqlx::query_as!(User ,"INSERT INTO users(username , password) VALUES($1 , $2) RETURNING id", username , password )
            .fetch_one(&self.pool).await?;

        Ok(User {
            id: u.id
         })

    }

    pub async  fn get_user_details(&self , username:&String) -> Result<GetUserResponse>{
        let res = sqlx::query_as!(GetUserResponse , "SELECT id , username , password  FROM users WHERE username = $1" , username).fetch_one(&self.pool).await?;

        Ok(GetUserResponse { username: res.username, password: res.password, id: res.id })
    }


    pub async  fn get_user_by_id(&self , user_id:& String)-> Result<GetUserResponse>{
        let user_uuid = Uuid::parse_str(&user_id)?;
        let res = sqlx::query_as!(GetUserResponse , "SELECT id , username , password  FROM users WHERE id = $1" , user_uuid).fetch_one(&self.pool).await?;

        Ok(GetUserResponse { username: res.username, password: res.password, id: res.id })
    }
   
} 
