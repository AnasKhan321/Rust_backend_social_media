use crate::models::user::TokenData;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::Salt};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use actix_web::{body::MessageBody, dev::{ServiceRequest, ServiceResponse}, middleware::Next , Error , error , HttpMessage}; 
pub const SALT_STR: &str = "YmFkIHNhbHQh";

pub fn hash_password(password: &str) -> String {
    let salt: Salt = SALT_STR.try_into().unwrap();
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), salt).unwrap();
    hash.serialize().to_string()
}

pub fn verify_password(password: &str, hashed: &str) -> bool {
    let parsed_hash = PasswordHash::new(hashed);

    if parsed_hash.is_err() {
        println!("Invalid stored hash format");
        return false;
    }

    let parsed_hash = parsed_hash.unwrap();
    let argon2 = Argon2::default();

    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => true,
        Err(_) => false,
    }
}

pub fn encode_jwt_info(id: &i32, username: &String) -> String {
    let exp = (Utc::now() + Duration::days(10)).timestamp() as usize;

    let tokendata = TokenData {
        id: *id,
        username: String::from(username),
        exp: exp,
    };

    let token = encode(
        &Header::default(),
        &tokendata,
        &EncodingKey::from_secret("THALA07".as_ref()),
    )
    .unwrap();
    token
}

pub fn decode_jwt_info(jwt_token: &str) -> Result<TokenData, jsonwebtoken::errors::Error> {
    let decoded = decode::<TokenData>(
        jwt_token,
        &DecodingKey::from_secret("THALA07".as_ref()),
        &Validation::default(),
    );

    match decoded {
        Ok(data) => Ok(data.claims),
        Err(e) => Err(e),
    }
}



pub async fn auth_middleware(
    mut req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok());

    let token = match header {
        Some(h) => h,
        None => return Err(error::ErrorUnauthorized("Missing Authorization header")),
    };

    let decoded = match decode_jwt_info(token.trim()) {

        Ok(c) => c,
        Err(_) => return Err(error::ErrorUnauthorized("Invalid JWT token")),
    };

    req.extensions_mut().insert(decoded);
  
    let res = next.call(req).await?;
    Ok(res)
}