use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, Redirect},
};
use serde::Deserialize;
use sqlx::SqlitePool;
use tower_sessions::Session;

/// Dados enviados pelo formulário de saldo.
#[derive(Debug, Deserialize)]
pub struct SaldoForm {
    pub saldo: f64,
}

/// Abre a página para adicionar dinheiro.

/// Salva o saldo disponível do usuário.
pub async fn salvar_saldo(
    session: Session,
    State(pool): State<SqlitePool>,
    Form(dados): Form<SaldoForm>,
) -> Result<Redirect, StatusCode> {
    // Impede valores negativos.
    if dados.saldo < 0.0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Recupera o ID do usuário salvo na sessão.
    let user_id: Option<i64> = session.get("user_id").await.map_err(|erro| {
        println!("Erro ao ler sessão: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Impede o acesso de usuários não autenticados.
    let Some(user_id) = user_id else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    // Cria a carteira ou atualiza o saldo existente.
    sqlx::query(
        "INSERT INTO carteiras (user_id, saldo_disponivel)
     VALUES (?, ?)
     ON CONFLICT(user_id)
     DO UPDATE SET saldo_disponivel =
         carteiras.saldo_disponivel + excluded.saldo_disponivel",
    )
    .bind(user_id)
    .bind(dados.saldo)
    .execute(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao salvar saldo: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Volta para o perfil após salvar.
    Ok(Redirect::to("/perfil"))
}
