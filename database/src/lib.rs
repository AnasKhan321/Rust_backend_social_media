use diesel::prelude::*;
use dotenvy::dotenv;
use std::{collections::HashMap, env};

use crate::models::{BookMark, Likes, NewBookmark, NewLike, NewPost, NewUser, Post, PostWithRelations, User};

pub mod models;
pub mod  schema; 

pub fn establish_connection() -> PgConnection {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}



pub fn create_user(con  : &mut PgConnection  , name : &str , username : &str , password : &str) -> User{

    use crate::schema::users ; 

    let new_user = NewUser{
        name : name , 
        username : username , 
        passworddata : password 
    }; 

    diesel::insert_into(users::table).values(new_user)
    .returning(User::as_returning()).get_result(con).expect("Error saving new post")

}


pub fn create_post( con : &mut PgConnection , post_text : &str , user_id : &i32) -> Post{
    use crate::schema::post ; 

    let newpost = NewPost{
        post_text : post_text  , 
        userid : user_id
    } ; 

    diesel::insert_into(post::table).values(newpost)
    .returning(Post::as_returning()).get_result(con).expect("Error saving new post")

}


pub fn update_user(conn : &mut PgConnection ,  id : &i32 ,  password : &str , forward_name : &str) -> User{

    use self::schema::users::dsl::{users  , name ,passworddata} ; 

    diesel::update(users.find(id)).set((name.eq(forward_name) , passworddata.eq(password))).
    returning(User::as_returning())
    .get_result(conn).unwrap() 
}


pub fn get_user(con  : &mut PgConnection , usernameinput : &str) -> User {
    use self::schema::users::dsl::{users  , username} ; 
    let results = users
        .filter(username.eq(usernameinput))
        .limit(5)
        .select(User::as_select())
        .load(con)
        .expect("Error loading posts");

    return  results[0].clone();

}




pub fn get_all_posts(conn: &mut PgConnection) -> Vec<PostWithRelations> {
    use crate::schema::post::dsl::*;
    use crate::schema::likes::dsl as likes_dsl;
    use crate::schema::bookmark::dsl as bookmark_dsl;

    let all_posts: Vec<Post> = post
        .order(created_at.desc())
        .select(Post::as_select())
        .load::<Post>(conn)
        .expect("Failed to load posts");

    if all_posts.is_empty() {
        return Vec::new();
    }

    let post_ids: Vec<i32> = all_posts.iter().map(|p| p.id).collect();

    let all_likes: Vec<Likes> = likes_dsl::likes
        .filter(likes_dsl::postid.eq_any(&post_ids))
        .select(Likes::as_select())
        .load::<Likes>(conn)
        .expect("Failed to load likes");

    let all_bookmarks: Vec<BookMark> = bookmark_dsl::bookmark
        .filter(bookmark_dsl::postid.eq_any(&post_ids))
        .select(BookMark::as_select())
        .load::<BookMark>(conn)
        .expect("Failed to load bookmarks");

    let mut likes_map: HashMap<i32, Vec<Likes>> = HashMap::new();
    for like in all_likes {
        likes_map.entry(like.postid).or_default().push(like);
    }

    let mut bookmarks_map: HashMap<i32, Vec<BookMark>> = HashMap::new();
    for bm in all_bookmarks {
        bookmarks_map.entry(bm.postid).or_default().push(bm);
    }
    all_posts
        .into_iter()
        .map(|p| PostWithRelations {
            post: p.clone(),
            likes: likes_map.get(&p.id).cloned().unwrap_or_default(),
            bookmarks: bookmarks_map.get(&p.id).cloned().unwrap_or_default(),
        })
        .collect()
}

pub fn create_like(conn : &mut PgConnection , postid : i32 , userid : i32) -> Likes {

    let new_like = NewLike{
        userid : userid , 
        postid : postid
    }; 

    let data = diesel::insert_into(crate::schema::likes::table)
    .values(new_like).returning(Likes::as_returning()).get_result(conn).unwrap() ; 
    data 


}


pub fn create_bookmark(conn : &mut PgConnection , postid : i32 , userid : i32)  -> BookMark{

    let new_bookmark = NewBookmark{
        userid : userid , 
        postid : postid
    }; 
    let data = diesel::insert_into(crate::schema::bookmark::table).values(new_bookmark)
    .returning(BookMark::as_returning()).get_result(conn).unwrap() ; 
    data 
}



pub fn get_all_posts2(conn: &mut PgConnection) -> Vec<Post> { 
    use crate::schema::post::dsl::*; 
    post .order(created_at.desc())
     .select(Post::as_select()) .load::<Post>(conn) .expect("Failed to load posts")
    
 }