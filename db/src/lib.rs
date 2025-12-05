use std::env;

use sqlx::{PgPool, postgres::PgPoolOptions};
use anyhow::Result;

pub mod  modles;

#[derive(Clone)]  // they can easily implement the clone trait because they have allready implement the arc<mutx> concept ;
pub struct  db{
    pool : PgPool
}
impl  db{

    pub async  fn new() -> Result<Self>{
        let db_url = env::var("DATABASE_URL")?;
        
        let pool = PgPoolOptions::new().max_connections(5).connect(&db_url).await?;

        Ok(Self { 
            pool
         })
    }

    
}
