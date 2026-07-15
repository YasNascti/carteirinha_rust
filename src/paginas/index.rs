use axum::response::Html;
pub async fn pagina_inicial()-> Html<&'static str>{
    Html(include_str!("../../templates/index.html"))
}