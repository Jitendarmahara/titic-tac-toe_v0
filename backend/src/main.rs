use actix_web::{App, HttpServer, web};
use db::db;
pub mod middleware;
use crate::routes::urers::create_user;
pub mod routes;
pub mod ws;
#[actix_web::main]
async  fn main(){
    dotenvy::dotenv().unwrap();
    let db   = db::new().await.unwrap();

   let _ =  HttpServer::new(move || {
        App::new()
            .service(web::resource("/signup").route(web::post().to(create_user)))
            .app_data(web::Data::new(db.clone()))
    })
    .bind("127.0.0.1:8080")
    .unwrap()
    .run()
    .await;
}