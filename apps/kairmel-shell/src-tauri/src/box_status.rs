use std::time::Duration;

use reqwest::{redirect::Policy, Client};
use serde_json::{json, Value};
use url::Url;

const MAX_RESPONSE: usize = 128 * 1024;

pub async fn read(base: &Url) -> Result<Value, &'static str> {
    let client = Client::builder()
        .redirect(Policy::none())
        .no_proxy()
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|_| "Box client unavailable")?;
    let key = std::env::var("BOX_API_KEY").ok().filter(|key| !key.is_empty());
    let box_info = get(&client, base, "/v1/box", key.as_deref()).await;
    let models = get(&client, base, "/v1/models", key.as_deref()).await;

    let routes = ["yaatal-brain", "mimo-9b", "ears", "mouth"].map(|id| {
        let listed = models.as_ref().and_then(|body| body["data"].as_array()).map(|items| {
            items.iter().any(|item| item["id"].as_str() == Some(id))
        });
        let reported = box_info.as_ref().and_then(|body| {
            let routes = &body["routes"];
            let route = routes.as_array()
                .and_then(|items| items.iter().find(|item| item["id"].as_str() == Some(id)))
                .or_else(|| routes.get(id))?;
            route.as_bool().or_else(|| route["up"].as_bool()).or_else(|| {
                match route["status"].as_str().or_else(|| route.as_str())? {
                    "up" | "ready" | "healthy" => Some(true),
                    "down" | "offline" | "unhealthy" => Some(false),
                    _ => None,
                }
            })
        });
        json!({ "id": id, "listed": listed, "up": reported })
    });

    Ok(json!({
        "boxResponded": box_info.is_some(),
        "modelsResponded": models.is_some(),
        "routes": routes,
    }))
}

async fn get(client: &Client, base: &Url, path: &str, key: Option<&str>) -> Option<Value> {
    let mut request = client.get(base.join(path).ok()?);
    if let Some(key) = key {
        request = request.bearer_auth(key);
    }
    let mut response = request.send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if chunk.len() > MAX_RESPONSE - body.len() {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).ok()
}
