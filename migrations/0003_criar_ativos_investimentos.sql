-- Ativos disponíveis para compra
CREATE TABLE IF NOT EXISTS ativos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ticker TEXT NOT NULL UNIQUE,
    empresa TEXT NOT NULL,
    tipo TEXT NOT NULL,
    preco_atual REAL NOT NULL,
    variacao REAL NOT NULL DEFAULT 0
);

-- Investimentos realizados pelos usuários
CREATE TABLE IF NOT EXISTS investimentos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    ativo_id INTEGER NOT NULL,
    valor_investido REAL NOT NULL,
    quantidade REAL NOT NULL,
    preco_compra REAL NOT NULL,
    criado_em TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (ativo_id) REFERENCES ativos(id)
);

-- Ativos iniciais para teste
INSERT OR IGNORE INTO ativos
    (ticker, empresa, tipo, preco_atual, variacao)
VALUES
    ('PETR4', 'Petrobras', 'Ação', 38.50, 1.25),
    ('VALE3', 'Vale', 'Ação', 62.30, -0.80),
    ('ITUB4', 'Itaú Unibanco', 'Ação', 31.20, 0.45),
    ('BBAS3', 'Banco do Brasil', 'Ação', 27.90, 0.92);