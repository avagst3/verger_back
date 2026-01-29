use actix_web::{web,App,HttpResponse,HttpServer};
use verger_back::controllers::oauth_controller::oauth_controller_route;

#[actix_web::main]
async fn main()-> std::io::Result<()> {
    HttpServer::new(
        || App::new()
            .configure(oauth_controller_route)            
    )
    .run()
    .await
}
