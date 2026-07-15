use askama::Template;

use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};

use serde::Deserialize;
use sqlx::{Row, SqlitePool};
use tower_sessions::Session;

/// Representa um ativo disponível para compra.
pub struct AtivoView {
    pub ticker: String,
    pub empresa: String,
    pub tipo: String,
    pub preco_atual: f64,
    pub variacao: f64,
}

/// Dados enviados para o template.
#[derive(Template)]
#[template(path = "adicionar_dinheiro.html")]
struct InvestirTemplate {
    ativos: Vec<AtivoView>,
    saldo_disponivel: f64,
}

/// Dados enviados pelo formulário de compra.
#[derive(Debug, Deserialize)]
pub struct CompraForm {
    pub ticker: String,
    pub valor_investir: f64,
}

/// Abre a página de compra.
pub async fn pagina_investir(
    session: Session,
    State(pool): State<SqlitePool>,
) -> Result<Response, StatusCode> {
    // Recupera o usuário logado.
    let user_id: Option<i64> = session
        .get("user_id")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some(user_id) = user_id else {
        return Ok(Redirect::to("/login").into_response());
    };

    // Busca os ativos disponíveis.
    let registros = sqlx::query(
        "SELECT ticker, empresa, tipo, preco_atual, variacao
         FROM ativos
         ORDER BY ticker",
    )
    .fetch_all(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar ativos: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Converte os registros para AtivoView.
    let ativos: Vec<AtivoView> = registros
        .into_iter()
        .map(|registro| AtivoView {
            ticker: registro.get("ticker"),
            empresa: registro.get("empresa"),
            tipo: registro.get("tipo"),
            preco_atual: registro.get("preco_atual"),
            variacao: registro.get("variacao"),
        })
        .collect();

    // Busca o saldo disponível do usuário.
    let saldo_disponivel: f64 = sqlx::query_scalar(
        "SELECT COALESCE(
            (
                SELECT saldo_disponivel
                FROM carteiras
                WHERE user_id = ?
            ),
            0.0
        )",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar saldo: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Envia ativos e saldo para o HTML.
    let template = InvestirTemplate {
        ativos,
        saldo_disponivel,
    };

    let pagina = template.render().map_err(|erro| {
        println!("Erro ao renderizar página de compra: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Html(pagina).into_response())
}

/// Executa a compra de um ativo.
pub async fn comprar_ativo(
    session: Session,
    State(pool): State<SqlitePool>,
    Form(dados): Form<CompraForm>,
) -> Result<Redirect, StatusCode> {
    // Valida o valor informado.
    if !dados.valor_investir.is_finite()
        || dados.valor_investir <= 0.0
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Recupera o usuário logado.
    let user_id: Option<i64> = session
        .get("user_id")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some(user_id) = user_id else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    // Busca o ativo pelo ticker.
    let ativo = sqlx::query(
        "SELECT id, preco_atual
         FROM ativos
         WHERE ticker = ?",
    )
    .bind(&dados.ticker)
    .fetch_optional(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar ativo: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let Some(ativo) = ativo else {
        return Err(StatusCode::NOT_FOUND);
    };

    let ativo_id: i64 = ativo.get("id");
    let preco_atual: f64 = ativo.get("preco_atual");

    if preco_atual <= 0.0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Calcula a quantidade comprada.
    let quantidade = dados.valor_investir / preco_atual;

    // Diminui o saldo somente se houver dinheiro suficiente.
    let resultado = sqlx::query(
        "UPDATE carteiras
         SET saldo_disponivel = saldo_disponivel - ?
         WHERE user_id = ?
           AND saldo_disponivel >= ?",
    )
    .bind(dados.valor_investir)
    .bind(user_id)
    .bind(dados.valor_investir)
    .execute(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao atualizar saldo: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Nenhuma linha alterada significa saldo insuficiente.
    if resultado.rows_affected() == 0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Registra a compra.
    sqlx::query(
        "INSERT INTO investimentos
            (user_id, ativo_id, valor_investido, quantidade, preco_compra)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(ativo_id)
    .bind(dados.valor_investir)
    .bind(quantidade)
    .bind(preco_atual)
    .execute(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao registrar investimento: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Volta para o perfil.
    Ok(Redirect::to("/perfil"))
}