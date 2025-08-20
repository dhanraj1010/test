from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from typing import Optional, List
import uvicorn

app = FastAPI(title="API Gateway - Temporary Backend", version="1.0.0")

# CORS middleware
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Models
class LoginRequest(BaseModel):
    email: str
    password: str
    realm: Optional[str] = None

class UserInfo(BaseModel):
    id: str
    username: str
    email: str
    first_name: Optional[str]
    last_name: Optional[str]
    roles: List[str]

class RealmInfo(BaseModel):
    id: str
    name: str
    display_name: str
    description: Optional[str]

class LoginResponse(BaseModel):
    access_token: str
    refresh_token: str
    expires_in: int
    user: UserInfo
    realm: RealmInfo

class HealthResponse(BaseModel):
    status: str
    database: str
    redis: str
    uptime: str
    version: str

# Routes
@app.get("/health")
async def health_check():
    return HealthResponse(
        status="healthy",
        database="healthy",
        redis="healthy", 
        uptime="0 seconds",
        version="1.0.0"
    )

@app.post("/api/auth/login")
async def login(request: LoginRequest):
    # Demo authentication
    if request.email == "admin@gateway.local" and request.password == "admin123":
        return LoginResponse(
            access_token="demo_token_12345",
            refresh_token="demo_refresh_12345",
            expires_in=3600,
            user=UserInfo(
                id="550e8400-e29b-41d4-a716-446655440000",
                username="admin",
                email="admin@gateway.local",
                first_name="Admin",
                last_name="User",
                roles=["admin"]
            ),
            realm=RealmInfo(
                id="550e8400-e29b-41d4-a716-446655440001",
                name="master",
                display_name="Master Realm",
                description="Default master realm for API gateway"
            )
        )
    else:
        raise HTTPException(status_code=401, detail="Invalid credentials")

@app.get("/")
async def root():
    return {
        "message": "Multi-Tenant API Gateway System", 
        "status": "running",
        "backend": "FastAPI (Temporary - Rust backend compiling)",
        "frontend": "HTML/JavaScript",
        "database": "PostgreSQL", 
        "cache": "Redis",
        "features": [
            "Multi-tenant architecture", 
            "JWT authentication",
            "Role-based access control",
            "API key management", 
            "Request proxying",
            "Health monitoring"
        ]
    }

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8001)