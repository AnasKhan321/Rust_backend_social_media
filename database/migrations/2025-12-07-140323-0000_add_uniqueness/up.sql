-- Your SQL goes here
ALTER TABLE bookmark 
    ADD CONSTRAINT bookmark_userid_postid_unique UNIQUE (userid , postid); 
ALTER TABLE likes
    ADD CONSTRAINT likes_userid_postid_unique UNIQUE (userid , postid) ;