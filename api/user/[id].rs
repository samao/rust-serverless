use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use url::Url;
use vercel_runtime::{Body, Error, Request, Response, StatusCode, http::bad_request, run};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(hander).await
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ApiError {
    pub message: &'static str,
    pub code: i32,
}

pub async fn hander(req: Request) -> Result<Response<Body>, Error> {
    let parsed_url = Url::parse(&req.uri().to_string()).unwrap();
    let params: HashMap<String, String> = parsed_url.query_pairs().into_owned().collect();
    let id = params.get("id");

    match id {
        None => bad_request(ApiError {
            message: "Query string is invalid",
            code: 503,
        }),
        Some(id) => Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "application/json")
            .body(
                json!({
                    "id": id,
                    "message": "hello rust serverless"
                })
                .to_string()
                .into(),
            )?),
    }
}
