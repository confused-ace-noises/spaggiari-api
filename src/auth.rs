use crate::SpgError;
use crate::universal_headers;
use std::sync::Arc;

use bees::handlers::BaseHandler;
use bees::net::bodies::{Body, JsonBody};
use bees::net::net_error::NetError;
use bees::net::{HttpMethod, HttpVerb};
use bees::provided::handlers::IntoJson;

use bees::{Endpoint, HandlerStacks, Record, handler};

use bees::provided::resources::updating_token::Token;
use serde_json::json;

#[derive(Debug, Record)]
#[record(
    path = "https://web.spaggiari.eu/rest/v1/auth/",
    capabilities = [ universal_headers() ],
)]
pub struct AuthRecord;

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = AuthRecord,
    path = "/login",
    http_method = HttpMethod::new(HttpVerb::POST, Some(Body::new(JsonBody(json!({
                "ident": null,
                "pass": "<password>",
                "uid": "<uid>",
            }))))),
)]
#[stacks(
    Result<Token, SpgError>: BaseHandler, IntoToken;
    Result<(Token, Ident), SpgError>: BaseHandler, IntoTokenAndIdent
)]
pub struct Login;

pub struct Ident(pub String);

#[handler]
pub async fn IntoTokenAndIdent(
    #[input] response: Result<reqwest::Response, NetError>,
) -> Result<(Token, Ident), SpgError> {
    let json = IntoJson::execute(&IntoJson, response?).await?;

    Ok((
        Token(Arc::new(
            json["token"]
                .as_str()
                .ok_or(SpgError::CouldNotFindRequiredField)?
                .to_string(),
        )),
        Ident(
            json["ident"]
                .as_str()
                .ok_or(SpgError::CouldNotFindRequiredField)?
                .to_string(),
        ),
    ))
}

#[handler]
pub async fn IntoToken(
    #[input] response: Result<reqwest::Response, NetError>,
) -> Result<Token, SpgError> {
    let json = IntoJson::execute(&IntoJson, response?).await?;

    Ok(Token(Arc::new(
        json["token"]
            .as_str()
            .ok_or(SpgError::CouldNotFindRequiredField)?
            .to_string(),
    )))
}
