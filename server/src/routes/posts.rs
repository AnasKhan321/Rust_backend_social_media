use actix_web::* ;
use database::{create_bookmark, create_like, create_post, get_all_posts};
use actix_web::{HttpMessage} ; 
use crate::{models::{posts::{AddBookmarkRequest, AddBookmarkResposnse, AddLikeRequest, AddLikeResponse, CreatePostRequest, CreatePostResponse}, user::TokenData}, routes::userroute::Dbpool}; 



#[post("/create_post")]
pub async fn create_post_route(req : HttpRequest , data : web::Json<CreatePostRequest> , connection : web::Data<Dbpool>)  -> impl Responder{

    let req_info  = req.extensions() ; 
    let user_info = req_info.get::<TokenData>().unwrap() ; 

    let mut  conn = connection.get().unwrap() ; 
    let data   = create_post(&mut conn, &data.text , &user_info.id) ; 

    web::Json(CreatePostResponse{id : data.id , text : data.post_text})


}

#[post("/add_like")]
pub async  fn add_like(req : HttpRequest , connection : web::Data<Dbpool>  , data : web::Json<AddLikeRequest>) -> impl  Responder{

    let req_info = req.extensions() ; 
    let user_data = req_info.get::<TokenData>().unwrap() ; 

    let mut conn = connection.get().unwrap() ; 
    let data = create_like(&mut conn, data.postid, user_data.id)  ; 

    let responsedata = AddLikeResponse{
        postid : data.postid , 
        userid : data.userid 
    }; 
    web::Json(responsedata)  
}

#[post("/add/bookmark")]
pub async  fn add_bookmark(req : HttpRequest , connection : web::Data<Dbpool>  , data : web::Json<AddBookmarkRequest>) -> impl Responder{

    let mut  con = connection.get().unwrap() ; 
    let req_info = req.extensions() ; 
    let user_data = req_info.get::<TokenData>().unwrap() ; 
    let add_bookmark = create_bookmark(&mut con, data.postid, user_data.id)  ; 
    let response_data = AddBookmarkResposnse{
        postid  : add_bookmark.postid , 
        userid : add_bookmark.userid
    }; 

    web::Json(response_data)

}


#[get("/get_all_post")]
pub async  fn get_post_route(connection : web::Data<Dbpool>) -> impl  Responder{


    let mut con = connection.get().unwrap() ; 
    let all_data = get_all_posts(&mut con) ; 

    web::Json(all_data)
}