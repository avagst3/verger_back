use std::env;

use dotenvy::dotenv;
use google_oauth::{AsyncClient, Error, GooglePayload};

pub async fn verify_google_access_token(client_token: String) -> Result<GooglePayload, Error> {
    dotenv().ok();
    let client_id = env::var("CLIENT_ID").expect("CLIEN_ID must be set");
    let client = AsyncClient::new(client_id);
    client.validate_id_token(client_token).await
}
