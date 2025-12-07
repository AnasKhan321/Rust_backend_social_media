use serde::{Serialize , Deserialize}  ; 

#[derive(Deserialize)]
pub struct  CreateUser{
    pub username : String , 
    pub name : String , 
    pub password : String 
} 


#[derive(Serialize)]
pub struct CreateUserResponse{
    pub id : i32 , 
    pub username : String , 
    pub name : String , 
}



#[derive(Deserialize)]
pub struct LoginUser{
    pub username : String , 
    pub password : String
}


#[derive(Serialize)]
pub struct LoginResponse{
    pub jwt : String , 
    pub success : bool 
}

#[derive(Serialize , Deserialize , Debug)]
pub struct TokenData{
    pub username : String , 
    pub id : i32 , 
    pub exp : usize
}
