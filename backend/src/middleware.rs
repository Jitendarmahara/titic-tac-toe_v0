use std::{env, future::{Ready, ready}};

use actix_web::{FromRequest, HttpRequest, dev::Payload, error::ErrorUnauthorized};
use jsonwebtoken::{DecodingKey, Validation, decode};

use crate::routes::urers::Claim;

pub struct  jwtclaims(pub Claim);

impl FromRequest for jwtclaims{
    type Error = actix_web::Error;
    type Future =  Ready<Result<Self , Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let auth_headers = req.headers().get("Authorization");
        if let Some(header_value) = auth_headers{
            if let Ok(token) = header_value.to_str(){
                let secret = env::var("KEY_SECRET").expect("secret_key required to be set");
                let decoding_key = DecodingKey::from_secret(secret.as_bytes());
                let validation = Validation::default();
                
                match  decode::<Claim>(token, &decoding_key, &validation) {
                    Ok(tokne_data)=>{
                        return   ready(Ok(jwtclaims(tokne_data.claims)));
                    }
                    Err(e)=>{
                        eprintln!("JWT decoding error: {:?}", e);
                        return ready(Err(ErrorUnauthorized("Invalid JWT token")));
                    }
                }

            }

        }
        ready(Err(ErrorUnauthorized("u are not authorized to enter".to_string())))
    }
} 