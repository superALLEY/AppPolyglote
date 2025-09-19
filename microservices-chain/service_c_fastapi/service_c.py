# service_c_fastapi/service_c.py
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from datetime import datetime

app = FastAPI()

class Payload(BaseModel):
    message: str
    trace: list = []

@app.get("/ping")
async def ping():
    return {"status": "ok", "service": "C"}

@app.post("/stepC")
async def step_c(payload: Payload):
    try:
        # Transformation C : calcule longueur et annote
        new_message = f"{payload.message} | len={len(payload.message)} | service-c"
        
        # Ajoute trace
        payload.trace.append({
            "service": "service-c",
            "language": "Python",
            "info": {"appended_len": len(payload.message)},
            "timestamp": datetime.utcnow().isoformat()
        })

        return {"message": new_message, "trace": payload.trace}
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))
