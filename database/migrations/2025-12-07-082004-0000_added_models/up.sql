
CREATE TABLE likes(
    id  SERIAL PRIMARY KEY , 
    userid INT ,
    postid INT ,
    created_at TIMESTAMP NOT NULL DEFAULT NOW() ,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
); 

CREATE TABLE bookmark(
    id  SERIAL PRIMARY KEY , 
    userid INT ,
    postid INT ,
    created_at TIMESTAMP NOT NULL DEFAULT NOW() ,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
); 

ALTER TABLE likes 
    ADD CONSTRAINT like_userid_fkey FOREIGN KEY(userid) REFERENCES users(id) ON DELETE CASCADE ON UPDATE CASCADE; 
ALTER TABLE likes 
    ADD CONSTRAINT like_postid_fkey FOREIGN KEY(postid) REFERENCES post(id) ON DELETE CASCADE ON UPDATE CASCADE; 

ALTER TABLE bookmark 
    ADD CONSTRAINT bookmark_userid_fkey  FOREIGN KEY(userid) REFERENCES users(id) ON DELETE CASCADE ON UPDATE CASCADE; 

ALTER TABLE bookmark 
    ADD CONSTRAINT bookmark_postid_fkey  FOREIGN KEY(postid) REFERENCES post(id)  ON DELETE CASCADE ON UPDATE CASCADE; 