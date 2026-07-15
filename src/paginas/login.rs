use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};

use serde::Deserialize;
use sqlx::{Row, SqlitePool};
use tower_sessions::Session;

/// Representa os dados enviados pelo formulário de login.
///
/// Os nomes precisam ser iguais aos atributos `name`
/// dos campos no arquivo login.html.
#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub senha: String,
}

/// Exibe a página HTML de login.
///
/// Esta função é usada na rota GET /login.
pub async fn login() -> Html<&'static str> {
    Html(include_str!("../../templates/login.html"))
}

/// Processa o formulário de login.
///
/// Esta função é usada na rota POST /login.
pub async fn fazer_login(
    // Sessão do usuário atual.
    session: Session,

    // Pool de conexão com o banco.
    State(pool): State<SqlitePool>,

    // Dados enviados pelo formulário HTML.
    Form(dados): Form<LoginForm>,
) -> Result<Response, StatusCode> {
    // Busca o ID e a senha associada ao e-mail informado.
    let usuario = sqlx::query(
        "SELECT id, senha
         FROM users
         WHERE email = ?",
    )
    .bind(&dados.email)
    .fetch_optional(&pool)
    .await
    .map_err(|erro| {
        // Mostra o erro no terminal para facilitar a depuração.
        println!("Erro ao consultar usuário: {}", erro);

        // Retorna HTTP 500 para o navegador.
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Verifica se o e-mail foi encontrado.
    match usuario {
        Some(usuario) => {
            // Obtém o ID armazenado no banco.
            let id: i64 = usuario.get("id");

            // Obtém a senha armazenada no banco.
            let senha_banco: String = usuario.get("senha");

            // Compara a senha recebida com a senha salva.
            if senha_banco == dados.senha {
                // Guarda o ID do usuário na sessão.
                //
                // O perfil usará esse ID para buscar os dados
                // do usuário que fez login.
                session
                    .insert("user_id", id)
                    .await
                    .map_err(|erro| {
                        println!("Erro ao salvar sessão: {}", erro);
                        StatusCode::INTERNAL_SERVER_ERROR
                    })?;

                // Redireciona para a rota do perfil.
                //
                // Não usamos /templates/perfil.html,
                // pois templates são arquivos internos do Rust.
                Ok(Redirect::to("/perfil").into_response())
            } else {
                // Login incorreto: mostra uma mensagem para o usuário.
                Ok((
                    StatusCode::UNAUTHORIZED,
                    Html(
                        r#"
                        <h1>Senha incorreta</h1>
                        <p>Verifique sua senha e tente novamente.</p>
                        <a href="/login">Voltar para o login</a>
                        "#,
                    ),
                )
                    .into_response())
            }
        }

        None => {
            // E-mail não encontrado: mostra uma mensagem para o usuário.
            Ok((
                StatusCode::UNAUTHORIZED,
                Html(
                    r#"
                    <h1>Usuário não encontrado</h1>
                    <p>Verifique seu e-mail e tente novamente.</p>
                    <a href="/login">Voltar para o login</a>
                    "#,
                ),
            )
                .into_response())
        }
    }
}

pub async fn sair(session: Session) -> Result<Redirect, StatusCode> {
    // Remove o user_id e os demais dados da sessão.
    session.flush().await.map_err(|erro| {
        println!("Erro ao encerrar sessão: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Sua página inicial está na rota "/", não "/index".
    Ok(Redirect::to("/"))
}