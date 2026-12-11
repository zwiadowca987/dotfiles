import sqlite3

def initialize_database():
    with sqlite3.connect("~/todo_database.db") as conn:
        conn.execute("""
            CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                details TEXT,
                due_date TEXT,
                location TEXT,
                status TEXT NOT NULL,
                tags TEXT,
                created_at TEXT NOT NULL,
                completed_at TEXT
            )
        """)

        conn.execute("""
            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                details TEXT,
                url TEXT,
                tags TEXT,
                created_at TEXT NOT NULL,
            )
        """)
