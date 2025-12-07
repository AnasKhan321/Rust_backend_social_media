use serde::*; 

#[derive(Deserialize)]
pub struct CreatePostRequest{
    pub text : String
}


#[derive(Serialize  , Deserialize)]
pub struct CreatePostResponse{
    pub id : i32 , 
    pub text : String
}



#[derive(Deserialize)]
pub struct AddLikeRequest {
    pub postid : i32 
}


#[derive(Serialize , Deserialize)]
pub struct AddLikeResponse {
    pub postid : i32, 
    pub userid : i32
}




#[derive(Deserialize)]
pub struct AddBookmarkRequest {
    pub postid : i32 
}


#[derive(Serialize , Deserialize)]
pub struct AddBookmarkResposnse{
    pub postid : i32 , 
    pub userid : i32
}