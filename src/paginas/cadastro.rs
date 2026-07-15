use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, Redirect},
};
use sqlx::SqlitePool;
use serde::Deserialize;

pub async fn pagina_criar_conta() -> Html<&'static str> {
    Html(include_str!("../../templates/criar_conta.html"))
}

#[derive(Debug, Deserialize)]
pub struct CadastroForm {
    nome: String,
    email: String,
    senha: String,
}

pub async fn salvar_conta(State(pool): State<SqlitePool>,Form(cliente): Form<CadastroForm>,) -> Result<Redirect, StatusCode> {
    if cliente.nome.trim().is_empty()
    || cliente.email.trim().is_empty()
    || cliente.senha.trim().is_empty()
{
    return Err(StatusCode::BAD_REQUEST);
}

sqlx::query(
    "INSERT INTO users (nome, email, senha)
     VALUES (?, ?, ?)",
)
.bind(&cliente.nome)
.bind(&cliente.email)
.bind(&cliente.senha)
.execute(&pool)
.await
.map_err(|erro| {
    println!("Erro ao salvar usuário: {}", erro);
    StatusCode::INTERNAL_SERVER_ERROR
})?;

// O redirecionamento deve ser a última instrução.
Ok(Redirect::to("/login"))
}
