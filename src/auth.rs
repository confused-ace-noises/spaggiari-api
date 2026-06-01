use crate::grades::ParseError;
use std::any::Any;
use std::sync::Arc;

use bees::endpoint::{EndpointInfo, HandlerStack};
use bees::handlers::{self, BaseHandler, Chain, Handler};
use bees::net::bodies::{Body, BodyAdder, JsonBody};
use bees::net::net_error::NetError;
use bees::net::{HttpMethod, HttpVerb};
use bees::provided::capabilities::add_headers::AddHeaders;
use bees::provided::handlers::IntoJson;
use bees::re_exports::url::form_urlencoded::Parse;
use bees::record::{self, Record};

use bees::utils::error::Error;
use bees::{Endpoint, HandlerStacks, Record, chain, handler, pipe};

use bees::provided::resources::updating_token::Token;
use serde_json::json;

#[derive(Debug, Record)]
#[record(
    path = "https://web.spaggiari.eu/rest/v1/auth/",
)]
pub struct AuthRecord;

#[derive(Debug, Endpoint, HandlerStacks)]
#[endpoint(
    record = AuthRecord,
    path = "/login",
    capabilities= [AddHeaders(Self::auth_headers())],
    http_method = HttpMethod::new(HttpVerb::POST, Some(Body::new(JsonBody(json!({
                "ident": null,
                "pass": "<password>",
                "uid": "<uid>",
            }))))),
)]
#[stacks(
    Result<Token, ParseError>: BaseHandler, IntoToken;
    Result<(Token, Ident), ParseError>: BaseHandler, IntoTokenAndIdent
)]
pub struct Login;

impl Login {
    pub fn auth_headers() -> Vec<(String, String)> {
        vec![
            ("User-Agent".into(), "CVVS/std/4.1.7 Android/10".into()),
            ("Content-Type".into(), "application/json".into()),
            ("ContentsDiary-Type".into(), "application/json".into()),
            ("Z-Dev-ApiKey".into(), "Tg1NWEwNGIgIC0K".into()),
        ]
    }
}

pub struct Ident(pub String);

#[handler]
pub async fn IntoTokenAndIdent(
    #[input] response: Result<reqwest::Response, NetError>,
) -> Result<(Token, Ident), ParseError> {
    let json = IntoJson::execute(&IntoJson, response?).await?;

    Ok((
        Token(Arc::new(
            json["token"]
                .as_str()
                .ok_or(ParseError::CouldNotFindRequiredField)?
                .to_string(),
        )),
        Ident(
            json["ident"]
                .as_str()
                .ok_or(ParseError::CouldNotFindRequiredField)?
                .to_string(),
        ),
    ))
}

#[handler]
pub async fn IntoToken(
    #[input] response: Result<reqwest::Response, NetError>,
) -> Result<Token, ParseError> {
    let json = IntoJson::execute(&IntoJson, response?).await?;

    Ok(Token(Arc::new(
        json["token"]
            .as_str()
            .ok_or(ParseError::CouldNotFindRequiredField)?
            .to_string(),
    )))
}
