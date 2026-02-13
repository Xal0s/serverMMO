-- ------------------------------
-- Table des comptes
-- ------------------------------
CREATE TABLE accounts (
    id SERIAL PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    email TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);

-- ------------------------------
-- Table des personnages
-- ------------------------------
CREATE TABLE characters (
    id SERIAL PRIMARY KEY,
    account_id INT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    x REAL DEFAULT 0,
    y REAL DEFAULT 0,
    z REAL DEFAULT 0,
    type TEXT,
    level INT DEFAULT 1,
    exp INT DEFAULT 0
);

-- ------------------------------
-- Inventaire des personnages
-- ------------------------------
CREATE TABLE inventories (
     id SERIAL PRIMARY KEY,
     character_id INT NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
     item_id INT NOT NULL,
     item_type TEXT NOT NULL, -- 'consumable', 'equipment', 'material'
     quantity INT DEFAULT 1
);

-- ------------------------------
-- Objets consommables
-- ------------------------------
CREATE TABLE consumables (
     id SERIAL PRIMARY KEY,
     name TEXT NOT NULL,
     effect_type TEXT,      -- 'heal', 'mana', etc.
     effect_value INT,
     duration INT,          -- en secondes
     rarity TEXT DEFAULT 'common'
);

-- ------------------------------
-- Équipements
-- ------------------------------
CREATE TABLE equipments (
    id SERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    slot TEXT NOT NULL,    -- 'head', 'chest', 'weapon', 'ring', etc.
    damage INT DEFAULT 0,
    defense INT DEFAULT 0,
    magic_bonus INT DEFAULT 0,
    rarity TEXT DEFAULT 'common'
);

-- ------------------------------
-- Matériaux
-- ------------------------------
CREATE TABLE materials (
   id SERIAL PRIMARY KEY,
   name TEXT NOT NULL,
   rarity TEXT DEFAULT 'common',
   craftable BOOLEAN DEFAULT TRUE
);
