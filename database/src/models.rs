use diesel::{prelude::*,};
use serde::{Deserialize, Serialize};
use chrono::*; 

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(Clone)]
#[derive(Serialize , Deserialize)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub username: String,
    pub passworddata : String  
}


#[derive(Insertable)]
#[diesel(table_name = crate::schema::users)]
pub struct NewUser<'a> {

    pub name : &'a str , 
    pub username : &'a str , 
    pub passworddata : &'a str 
}


#[derive(Queryable , Selectable)]
#[diesel(table_name = crate::schema::post)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[derive(Serialize , Deserialize)]
#[derive(Clone)]
pub struct Post {
    pub id : i32 , 
    pub post_text : String , 
    pub userid: i32, // <-- you added this column earlier
 
 
}


#[derive(Insertable)]
#[diesel(table_name = crate::schema::post)]
pub struct NewPost<'a>{
    pub post_text : &'a str  , 
    pub userid : &'a i32

}

#[derive(Serialize  , Deserialize , Clone)]
#[derive(Queryable , Selectable)]
#[diesel(table_name = crate::schema::likes)]
#[diesel(check_for_backend(diesel::pg::Pg))]

pub struct Likes {
    pub id : i32, 
    pub userid : i32 , 
    pub postid : i32
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::likes)]
pub struct NewLike {
    pub userid : i32, 
    pub postid :  i32 
}

#[derive(Serialize , Deserialize  , Clone)]
#[derive(Queryable , Selectable)]
#[diesel(table_name = crate::schema::bookmark)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct BookMark{
    pub id : i32 , 
    pub postid : i32 , 
    pub userid : i32 
}


#[derive(Insertable)]
#[diesel(table_name = crate::schema::bookmark)]
pub struct NewBookmark{
    pub postid : i32 , 
    pub userid : i32
}



#[derive(Serialize , Deserialize)]
pub struct PostWithRelations {
    pub post: Post,
    pub likes: Vec<Likes>,
    pub bookmarks: Vec<BookMark>,
}