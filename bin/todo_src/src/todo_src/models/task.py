from dataclasses import dataclass
from datetime import datetime

@dataclass
class Task:
    id: int | None
    title: str
    details: str | None
    due_date: str | None
    location: str | None
    status: str
    tags: list[str]
    created_at: str
    completed_at: str | None

    def complete(self):
        self.status = "ukończone"
        self.completed_at = str(datetime.now())
