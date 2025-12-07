use crate::models::user::{CreateUser, CreateUserResponse, LoginResponse, LoginUser, TokenData};
use crate::utils::main::{encode_jwt_info, hash_password, verify_password};
use actix_web::{ get, post , HttpMessage};
use database::get_user;
use diesel::PgConnection;
use diesel::r2d2::{ConnectionManager, Pool};
use actix_web::{HttpRequest, Responder, web};
pub type Dbpool = Pool<ConnectionManager<PgConnection>>;

#[post("/create_user")]
pub async fn create_user(
    info: web::Json<CreateUser>,
    connection_data: web::Data<Dbpool>,
) -> impl Responder {
    let mut con = connection_data.get().expect("DB connection error");

    let hashed_passwrd = hash_password(&info.password);

    let userdata = database::create_user(&mut con, &info.name, &info.username, &hashed_passwrd);

    let data = CreateUserResponse {
        id: userdata.id,
        name: userdata.name,
        username: userdata.username,
    };

    web::Json(data)
}

#[post("/login")]
pub async fn login_user(info: web::Json<LoginUser>, conn: web::Data<Dbpool>) -> impl Responder {
    let mut con = conn.get().expect("DB connection error");

    let currentuser = get_user(&mut con, &info.username);

    let verify_password = verify_password(&info.password, &currentuser.passworddata);

    if verify_password {
        let jwt_token = encode_jwt_info(&currentuser.id, &currentuser.username);

        let logindata: LoginResponse = LoginResponse {
            jwt: jwt_token,
            success: true,
        };
        web::Json(logindata)
    } else {
        let logindata = LoginResponse {
            jwt: String::from("Wrong Credentials"),
            success: false,
        };
        web::Json(logindata)
    }
}

#[get("/me")]
pub async fn get_me(req: HttpRequest, conn: web::Data<Dbpool>) -> impl Responder {

    let extenstion = req.extensions() ; 
    let claims = extenstion.get::<TokenData>().unwrap();
    let mut connection = conn.get().unwrap() ; 

    let data = get_user(&mut connection, &claims.username) ;
   
    web::Json(data)
}
