use lambda_runtime::{run, service_fn, Error, LambdaEvent};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Request {
    #[serde(default)]
    name: String,
}

#[derive(Serialize)]
struct Response {
    status_code: u16,
    body: String,
}

async fn handler(event: LambdaEvent<Request>) -> Result<Response, Error> {
    let name = if event.payload.name.is_empty() {
        "world".to_string()
    } else {
        event.payload.name.clone()
    };

    Ok(Response {
        status_code: 200,
        body: format!("Hello, {}!", name),
    })
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}
