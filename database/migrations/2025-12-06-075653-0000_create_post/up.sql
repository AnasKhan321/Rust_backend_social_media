-- Your SQL goes here
CREATE TABLE post(
    
    id    SERIAL PRIMARY KEY ,
    post_text  TEXT NOT NULL ,
    created_at TIMESTAMP NOT NULL DEFAULT NOW() , 
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()

); 