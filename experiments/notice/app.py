from fastapi import FastAPI
from pydantic import BaseModel
from logic import latest

web = FastAPI()
ITEMS = [{"title": "年末の休み", "day": "2026-12-28"}, {"title": "新春", "day": "2027-01-04"}]

class ListIn(BaseModel):
    limit: int = 5

@web.post("/notice.Notice/List")
def list_notice(i: ListIn):
    return {"items": latest(ITEMS, i.limit)}
