use std::sync::Mutex;

use actix_web::{App, HttpServer, web};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use verger_back::{
    app_data::AppData, controllers::oauth_controller::oauth_controller_route, doc::ApiDoc,
    services::jwt_service::JwtService,
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let openapi = ApiDoc::openapi();
    let app_data = web::Data::new(AppData {
        jwt_service: JwtService::new(),
    });
    HttpServer::new(move || {
        App::new()
            .app_data(app_data.clone())
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
            )
            .configure(oauth_controller_route)
    })
    .bind(("0.0.0.0", 8000))?
    .run()
    .await
}
