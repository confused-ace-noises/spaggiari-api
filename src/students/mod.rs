use std::{fmt::Debug, marker::PhantomData};

use bees::{Record, handler, handlers::BaseHandler, handlers::Handler};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{SpgError, headers_token};

pub mod grades;
pub mod misc;
pub mod calendar;
pub mod absences;
pub mod agenda;
pub mod homeworks;
pub mod lessons;

#[derive(Debug, Record)]
#[record(
    path = "https://web.spaggiari.eu/rest/v1/students/",
    capabilities = [ headers_token() ]
)]
pub struct StudentsRecord;

#[handler]
pub async fn IntoSelectJson<T: Debug + Send + DeserializeOwned + Sync>(#[input] resp: <BaseHandler as Handler>::Output, _phantom: PhantomData<T>) -> Result<T, SpgError> {
    let text = resp?.text().await.expect("couldn't get response text"); 

    let x: Value = serde_json::from_str(&text)?; 

    Ok(serde_json::from_value::<T>(x)?)

}

impl<T> Default for IntoSelectJson<T> {
    fn default() -> Self {
        Self { _phantom: Default::default() }
    }
}