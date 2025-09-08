-- Add up migration script here
CREATE TABLE IF NOT EXISTS questions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title VARCHAR (255) NOT NULL,
    content TEXT NOT NULL,
    tags TEXT,
    created_on DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);