use askama::Template;
use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use serde::Deserialize;
use sqlx::{Row, SqlitePool};

/// Representa um cliente exibido na lista ou no formulário.
pub struct ClienteView {
    pub id: i64,
    pub nome: String,
    pub email: String,
}

/// Dados enviados pelo formulário de edição.
#[derive(Debug, Deserialize)]
pub struct EditarForm {
    pub nome: String,
    pub email: String,
}

/// Template usado para listar os clientes.
#[derive(Template)]
#[template(path = "listar_clientes.html")]
struct ClientesTemplate {
    clientes: Vec<ClienteView>,
}

/// Template usado para abrir o formulário de edição.
#[derive(Template)]
#[template(path = "criar_conta.html")]
struct EditarClienteTemplate {
    cliente: ClienteView,
}

/// Lista todos os clientes cadastrados.
pub async fn listar_clientes(
    State(pool): State<SqlitePool>,
) -> Result<Html<String>, StatusCode> {
    // Busca os clientes no banco.
    let registros = sqlx::query(
        "SELECT id, nome, email
         FROM users
         ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar clientes: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Converte os registros do banco para ClienteView.
    let clientes: Vec<ClienteView> = registros
        .into_iter()
        .map(|registro| ClienteView {
            id: registro.get("id"),
            nome: registro.get("nome"),
            email: registro.get("email"),
        })
        .collect();

    // Envia os clientes para o template HTML.
    let template = ClientesTemplate { clientes };

    // Renderiza o HTML usando Askama.
    let pagina = template.render().map_err(|erro| {
        println!("Erro ao renderizar lista de clientes: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Html(pagina))
}

/// Exclui um cliente usando o ID recebido pela URL.
pub async fn excluir_cliente(
    Path(id): Path<i64>,
    State(pool): State<SqlitePool>,
) -> Result<Redirect, StatusCode> {
    // Exclui somente o cliente correspondente ao ID.
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|erro| {
            println!("Erro ao excluir cliente: {}", erro);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Volta para a lista depois da exclusão.
    Ok(Redirect::to("/clientes"))
}

/// Busca um cliente e abre o formulário preenchido.
pub async fn pagina_editar_cliente(
    Path(id): Path<i64>,
    State(pool): State<SqlitePool>,
) -> Result<Response, StatusCode> {
    // Busca os dados do cliente pelo ID.
    let registro = sqlx::query(
        "SELECT id, nome, email
         FROM users
         WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao buscar cliente para edição: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Se o cliente não existir, volta para a lista.
    let Some(registro) = registro else {
        return Ok(Redirect::to("/clientes").into_response());
    };

    // Converte os dados do banco para ClienteView.
    let cliente = ClienteView {
        id: registro.get("id"),
        nome: registro.get("nome"),
        email: registro.get("email"),
    };

    // Cria o template com os dados do cliente.
    let template = EditarClienteTemplate { cliente };

    // Renderiza a página de cadastro preenchida.
    let pagina = template.render().map_err(|erro| {
        println!("Erro ao renderizar página de edição: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Html(pagina).into_response())
}

/// Atualiza o nome e o e-mail do cliente.
pub async fn atualizar_cliente(
    Path(id): Path<i64>,
    State(pool): State<SqlitePool>,
    Form(dados): Form<EditarForm>,
) -> Result<Redirect, StatusCode> {
    // Verifica se os campos estão preenchidos.
    if dados.nome.trim().is_empty()
        || dados.email.trim().is_empty()
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Atualiza somente o cliente cujo ID foi recebido.
    sqlx::query(
        "UPDATE users
         SET nome = ?, email = ?
         WHERE id = ?",
    )
    .bind(&dados.nome)
    .bind(&dados.email)
    .bind(id)
    .execute(&pool)
    .await
    .map_err(|erro| {
        println!("Erro ao atualizar cliente: {}", erro);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Depois de atualizar, volta para a lista.
    Ok(Redirect::to("/clientes"))
}