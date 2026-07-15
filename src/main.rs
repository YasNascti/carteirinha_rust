// Importa os módulos que contêm as páginas e handlers da aplicação.
mod paginas;

// Router organiza as rotas.
// get e post registram os métodos HTTP utilizados.
use axum::{
    Router,
    routing::{get, post},
};

// Ferramentas usadas para conectar ao banco SQLite.
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

// Ferramentas usadas para criar sessões de usuários.
use tower_sessions::{MemoryStore, SessionManagerLayer};

#[tokio::main]
async fn main() {
    // Configura o arquivo do banco de dados.
    // Se carteira.db não existir, ele será criado.
    let opcoes = SqliteConnectOptions::new()
        .filename("carteira.db")
        .create_if_missing(true);

    // Cria o pool de conexões com o SQLite.
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opcoes)
        .await
        .expect("Não foi possível conectar ao banco");

    // Executa as migrations da pasta migrations.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Não foi possível executar as migrations");

    // Cria o armazenamento das sessões em memória.
    let session_store = MemoryStore::default();

    // Cria a camada responsável pelas sessões.
    let session_layer = SessionManagerLayer::new(session_store).with_secure(false);

    // Cria o Router principal da aplicação.
    let app = Router::new()
        // Página inicial.
        .route("/", get(paginas::index::pagina_inicial))
        // Página e processamento do cadastro.
        .route(
            "/criar-conta",
            get(paginas::cadastro::pagina_criar_conta).post(paginas::cadastro::salvar_conta),
        )
        // Página e processamento do login.
        .route(
            "/login",
            get(paginas::login::login).post(paginas::login::fazer_login),
        )
        // Perfil do usuário autenticado.
        .route("/perfil", get(paginas::perfil::perfil))
        // Lista de clientes.
        .route("/clientes", get(paginas::cliente::listar_clientes))
        // Exclui um cliente pelo ID.
        .route(
            "/clientes/{id}/excluir",
            post(paginas::cliente::excluir_cliente),
        )
        // Abre e salva a edição de um cliente.
        .route(
            "/clientes/{id}/editar",
            get(paginas::cliente::pagina_editar_cliente).post(paginas::cliente::atualizar_cliente),
        )
        // Salva o saldo disponível para investir.
        .route("/carteira/saldo", post(paginas::carteira::salvar_saldo))
        .route(
            "/adicionar_dinheiro",
            get(paginas::investimentos::pagina_investir)
                .post(paginas::investimentos::comprar_ativo),
        )
        .route(
            "/investir",
            get(paginas::investimentos::pagina_investir)
                .post(paginas::investimentos::comprar_ativo),
        )
        .route("/sair", get(paginas::login::sair))
        .layer(session_layer)
        // Disponibiliza o pool do banco para os handlers.
        .with_state(pool);

    // Cria o servidor TCP na porta 3000.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Erro ao iniciar o servidor");

    println!("Servidor rodando em http://127.0.0.1:3000");

    // Inicia o servidor Axum.
    axum::serve(listener, app).await.expect("Erro no servidor");
}
