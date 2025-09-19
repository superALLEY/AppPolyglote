from fastapi import FastAPI
from pydantic import BaseModel
import httpx
from datetime import datetime

app = FastAPI()

class MessagePayload(BaseModel):
    message: str

@app.get("/ping")
def ping():
    return {"status": "ok"}

@app.post("/api/chain")
async def chain(payload: MessagePayload):
    data = {"message": payload.message, "trace": []}
    try:
        async with httpx.AsyncClient(timeout=10) as client:
            resp = await client.post("http://127.0.0.1:9001/stepA", json=data)
        data = resp.json()
    except Exception as e:
        return {"error": "Service A unavailable", "detail": str(e)}
    # Ajoute trace gateway
    data["trace"].append({
        "service": "gateway",
        "language": "Python (FastAPI)",
        "info": {"final": True},
        "timestamp": datetime.utcnow().isoformat()
    })
    return data
