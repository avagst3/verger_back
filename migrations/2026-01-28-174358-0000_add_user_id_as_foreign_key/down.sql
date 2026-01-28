-- This file should undo anything in `up.sql`
ALTER TABLE comments DROP COLUMN user_id;
ALTER TABLE trees DROP COLUMN user_id;
ALTER TABLE fruits DROP COLUMN user_id;