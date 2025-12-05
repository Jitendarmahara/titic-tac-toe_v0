# Tic-Tac-Toe WebSocket Game 🎮

A real-time multiplayer Tic-Tac-Toe game built with Rust and WebSocket.

## Features

- Real-time multiplayer gameplay via WebSocket
- User authentication (signup/signin)
- Game history tracking
- Move validation and turn management
- Winner/draw detection

## Tech Stack

- **Backend:** Rust (Actix-web)
- **Database:** PostgreSQL
- **Real-time:** WebSocket
- **Game Logic:** Rust

## Project Structure

```
tick_toe/
├── backend/          # Actix-web server
│   └── src/
│       ├── ws/       # WebSocket handler
│       └── routes/   # REST API
└── db/               # Database library
    └── src/
```

## Setup

### Prerequisites
- Rust 1.70+
- PostgreSQL 12+

### Installation

```bash
# Clone repository
git clone <repo-url>
cd tick_toe

# Setup environment
cp .env.example .env

# Run migrations
sqlx migrate run

# Start server
cd backend
cargo run

# Server runs on http://localhost:8080
```

## How to Play

1. **Player 1:** Create a room
2. **Player 2:** Join the room with room code
3. **Both:** Connect via WebSocket
4. **Play:** Take turns placing X and O
5. **Win:** Get 3 in a row (horizontal, vertical, or diagonal)


## WebSocket Messages

**Join Game:**
```json
{ "type": "join_game", "game_id": "...", "user_id": "..." }
```

**Make Move:**
```json
{ "type": "make_move", "game_id": "...", "user_id": "...", "row": 0, "col": 0 }
```

**Server Responses:**
- `game_joined` - Game started, received your symbol (X or O)
- `opponent_connected` - Both players ready, game starting
- `move_made` - Move received and broadcasted
- `game_status` - Game completed with winner
- `error` - Error message

## Database Schema

- **users** - User accounts
- **room** - Game rooms
- **game** - Game instances
- **move** - Player moves
- **spectators** - Game spectators

## License

MIT
