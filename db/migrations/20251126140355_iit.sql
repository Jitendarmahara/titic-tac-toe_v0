-- Add migration script here
CREATE TYPE STATUS AS ENUM ('progres' , 'completed' , 'uninitialized' , 'draw');
CREATE TYPE ROOMSTATUS AS ENUM ('wating' , 'stated' , 'ended');

CREATE TABLE IF NOT EXISTS users(
    id UUID NOT NULL PRIMARY KEY DEFAULT  gen_random_uuid(),
    username VARCHAR(255) NOT NULL UNIQUE,
    password VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
CREATE INDEX idx_users_username ON users(username);


CREATE TABLE IF NOT EXISTS room(
    id UUID NOT NULL PRIMARY KEY DEFAULT gen_random_uuid(),
    player1_id UUID NOT NULL ,
    player2_id UUID , 
    status ROOMSTATUS DEFAULT 'wating',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    FOREIGN KEY (player1_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (player2_id) REFERENCES users(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_room_player1 ON room(player1_id);
CREATE INDEX IF NOT EXISTS idx_room_player2 ON room(player2_id);


CREATE TABLE IF NOT EXISTS game(
    id UUID NOT NULL PRIMARY KEY DEFAULT gen_random_uuid(),
    room_id UUID NOT NULL ,
    player1_id UUID NOT NULL,
    player2_id  UUID NOT NULL,
    status STATUS DEFAULT 'uninitialized',
    winner_id UUID,
    current_turn UUID,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    ended_at TIMESTAMP WITH TIME ZONE ,
    FOREIGN KEY(room_id) REFERENCES room(id) ON DELETE CASCADE,
    FOREIGN KEY(player1_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY(player2_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY(winner_id) REFERENCES users(id) ON DELETE SET NULL

);
CREATE INDEX IF NOT EXISTS idx_game_room ON game(room_id);
CREATE INDEX IF NOT EXISTS idx_game_status ON game(status);
CREATE INDEX IF NOT EXISTS idx_game_player1 ON game(player1_id);
CREATE INDEX IF NOT EXISTS idx_game_player2 ON game(player2_id);
 
CREATE TABLE IF NOT EXISTS move(
    id UUID NOT NULL PRIMARY KEY DEFAULT gen_random_uuid(),
    game_id UUID NOT NULL,
    player_id UUID  NOT NULL,
    row INT NOT NULL CHECK( row >= 0 AND row < 3),
    col INT NOT NULL CHECK( col >= 0 AND col < 3),
    move_number INT NOT NULL,
    symbol CHAR(1) NOT NULL CHECK(symbol IN ('x' , 'o')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    FOREIGN KEY(game_id) REFERENCES game(id) ON DELETE CASCADE,
    FOREIGN KEY(player_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(game_id, row, col)
);

CREATE INDEX IF NOT EXISTS idx_move_player ON move(player_id);
CREATE INDEX IF NOT EXISTS idx_move_game ON move(game_id);

CREATE TABLE IF NOT EXISTS spectators(
    id UUId NOT NULL PRIMARY KEY DEFAULT gen_random_uuid(),
    room_id UUID NOT NULL,
    user_id UUID NOT NULL,
    joined_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    FOREIGN KEY(room_id) REFERENCES room(id) ON DELETE CASCADE,
    FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_spectators_room ON spectators(room_id);
CREATE INDEX IF NOT EXISTS idx_spectators_user ON spectators(user_id);
