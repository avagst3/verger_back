use actix_web::{App, HttpServer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use verger_back::{controllers::oauth_controller::oauth_controller_route, doc::ApiDoc};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let openapi = ApiDoc::openapi();
    HttpServer::new(move || {
        App::new()
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
            )
            .configure(oauth_controller_route)
    })
    .bind(("0.0.0.0", 8000))?
    .run()
    .await
}
