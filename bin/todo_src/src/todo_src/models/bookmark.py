from dataclasses import dataclass

@dataclass
class Bookmark:
    id: int | None
    title: str
    details: str | None
    url: str | None
    tags: list[str]
    created_at: str
