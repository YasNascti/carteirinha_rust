use askama::Template;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};

use sqlx::{Row, SqlitePool};
use tower_sessions::Session;

/// Dados do usuário exibidos no perfil.
pub struct PerfilView {
    pub nome: String,
    pub email: String,
    pub saldo_disponivel: f64,
    pub patrimonio_total: f64,
}

/// Dados de cada investimento do usuário.
pub struct InvestimentoView {
    pub ticker: String,
    pub empresa: String,
    pub tipo: String,
    pub valor_investido: f64,
}

/// Contexto enviado para o template perfil.html.
#[derive(Template)]
#[template(path = "perfil.html")]
struct PerfilTemplate {
    cliente: PerfilView,
    investimentos: Vec<InvestimentoView>,
}

/// Exibe o perfil do usuário autenticado.
pub async fn perfil(
    session: Session,
    State(pool): State<SqlitePool>,
) -> Result<Response, StatusCode> {
    // Recupera o ID do usuário salvo na sessão.
    let user_id: Option<i64> = session
        .get("user_id")
        .await
        .map_err(|erro| {
            println!("Erro ao ler sessão: {}", erro);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Se não houver usuário logado, volta para o login.
    let Some(user_id) = user_id else {
        return Ok(Redirect::to("/login").into_response());
    };

    // Busca nome, e-mail e saldo disponível.
    let usuario = sqlx::query(
        "SELECT users.nome,
                users.email,
                COALESCE(carteiras.saldo_disponivel, 0.0)
                    AS saldo_disponivel
         FROM users
         LEFT JOIN carteiras
            ON carteiras.user_id = users.id
         WHERE users.id = ?",
    )
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar perfil: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Se o usuário não existir, volta para o login.
    let Some(usuario) = usuario else {
        return Ok(Redirect::to("/login").into_response());
    };

    // Recupera o saldo disponível.
    let saldo_disponivel: f64 = usuario.get("saldo_disponivel");

    // Busca o total já investido pelo usuário.
    let total_investido: f64 = sqlx::query(
        "SELECT COALESCE(SUM(valor_investido), 0.0)
         FROM investimentos
         WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar total investido: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .get(0);

    // Busca os investimentos e os dados dos ativos.
    let registros = sqlx::query(
        "SELECT ativos.ticker,
                ativos.empresa,
                ativos.tipo,
                investimentos.valor_investido
         FROM investimentos
         INNER JOIN ativos
            ON ativos.id = investimentos.ativo_id
         WHERE investimentos.user_id = ?
         ORDER BY investimentos.criado_em DESC",
    )
    .bind(user_id)
    .fetch_all(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar investimentos: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Converte os registros para InvestimentoView.
    let investimentos: Vec<InvestimentoView> = registros
        .into_iter()
        .map(|registro| InvestimentoView {
            ticker: registro.get("ticker"),
            empresa: registro.get("empresa"),
            tipo: registro.get("tipo"),
            valor_investido: registro.get("valor_investido"),
        })
        .collect();

    // Cria os dados exibidos no perfil.
    let cliente = PerfilView {
        nome: usuario.get("nome"),
        email: usuario.get("email"),
        saldo_disponivel,
        patrimonio_total: saldo_disponivel + total_investido,
    };

    // Cria o contexto completo do template.
    let template = PerfilTemplate {
        cliente,
        investimentos,
    };

    // Renderiza o HTML com Askama.
    let pagina = template.render().map_err(|erro| {
        println!("Erro ao renderizar perfil: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Envia o HTML renderizado para o navegador.
    Ok(Html(pagina).into_response())
}