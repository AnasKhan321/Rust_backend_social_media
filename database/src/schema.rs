// @generated automatically by Diesel CLI.

diesel::table! {
    bookmark (id) {
        id -> Int4,
        userid -> Int4,
        postid -> Int4,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::table! {
    likes (id) {
        id -> Int4,
        userid -> Int4,
        postid -> Int4,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::table! {
    post (id) {
        id -> Int4,
        post_text -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
        userid -> Int4,
    }
}

diesel::table! {
    users (id) {
        id -> Int4,
        name -> Varchar,
        username -> Varchar,
        passworddata -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::joinable!(bookmark -> post (postid));
diesel::joinable!(bookmark -> users (userid));
diesel::joinable!(likes -> post (postid));
diesel::joinable!(likes -> users (userid));
diesel::joinable!(post -> users (userid));

diesel::allow_tables_to_appear_in_same_query!(bookmark, likes, post, users,);
