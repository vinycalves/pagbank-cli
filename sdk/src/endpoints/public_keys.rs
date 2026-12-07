use crate::client::{PagBankClient, RequestOptions};
use crate::config::Service;
use crate::error::PagBankError;
use crate::models::{CreatePublicKeyRequest, PublicKey};

pub async fn create(client: &PagBankClient, key_type: &str) -> Result<PublicKey, PagBankError> {
    let body = serde_json::to_value(CreatePublicKeyRequest {
        key_type: key_type.to_lowercase(),
    })?;
    let resp = client
        .post(
            Service::Main,
            "/public-keys",
            &body,
            &RequestOptions::default(),
        )
        .await?;
    crate::models::parse_response(resp).await
}

pub async fn get(client: &PagBankClient, key_type: &str) -> Result<PublicKey, PagBankError> {
    let key_type = key_type.to_lowercase();
    let resp = client
        .get(Service::Main, &format!("/public-keys/{key_type}"))
        .await;
    match resp {
        Ok(resp) => crate::models::parse_response(resp).await,
        // Algumas versões da documentação usam `?type=`, outras usam o tipo no path.
        Err(PagBankError::Api { status, .. }) if status == 400 || status == 404 => {
            let resp = client
                .get(Service::Main, &format!("/public-keys?type={key_type}"))
                .await?;
            crate::models::parse_response(resp).await
        }
        Err(err) => Err(err),
    }
}

pub async fn update(client: &PagBankClient, key_type: &str) -> Result<PublicKey, PagBankError> {
    let key_type = key_type.to_lowercase();
    let body = serde_json::json!({});
    let resp = client
        .put(
            Service::Main,
            &format!("/public-keys/{key_type}"),
            &body,
            &RequestOptions::default(),
        )
        .await;
    match resp {
        Ok(resp) => crate::models::parse_response(resp).await,
        Err(PagBankError::Api { status, .. }) if status == 400 || status == 404 => {
            let body = serde_json::json!({ "type": key_type });
            let resp = client
                .put(
                    Service::Main,
                    "/public-keys",
                    &body,
                    &RequestOptions::default(),
                )
                .await?;
            crate::models::parse_response(resp).await
        }
        Err(err) => Err(err),
    }
}
