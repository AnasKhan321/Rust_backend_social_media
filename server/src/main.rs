use actix_web::{App, HttpServer, web };
use actix_web::middleware::from_fn ; 
use diesel::r2d2::{ConnectionManager , Pool}; 
use  diesel::{PgConnection};
use dotenvy::{dotenv} ; 

use crate::routes::posts::{add_bookmark, add_like, create_post_route, get_post_route};
use crate::routes::userroute::{create_user, get_me, login_user};
use crate::utils::main::{auth_middleware}; 

pub mod routes; 
pub mod models; 
pub mod utils; 

pub type Dbpool = Pool<ConnectionManager<PgConnection>>; 





#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok() ; 

  let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = Pool::builder().build(manager).expect("Failed to create pool.");



   HttpServer::new(move || {
    App::new()
        .app_data(web::Data::new(pool.clone()))
        .service(create_user)
        .service(login_user)
        .service(get_post_route)
        .service(
            web::scope("")
                .wrap(from_fn(auth_middleware))
                .service(get_me)
                .service(create_post_route)
                .service(add_like)
                .service(add_bookmark) 
        )

})
.bind(("127.0.0.1", 8080))?
.run()
.await
    
}