import httpx

data = {"message": "Bonjour microservices"}

response = httpx.post("http://127.0.0.1:8000/api/chain", json=data)
print(response.json())
