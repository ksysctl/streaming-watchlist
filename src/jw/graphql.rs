//! Sending GraphQL requests to JustWatch and following pages of results.

use anyhow::{Context, Result, anyhow, bail};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::{
    Client, ENDPOINT, MAX_PAGES, PAGE_SIZE,
    titles::{Connection, PageInfo, RawTitle},
};

impl Client {
    pub(super) async fn paginate<D: DeserializeOwned>(
        &self,
        operation: &str,
        query: &str,
        variables: Value,
        connection: impl Fn(D) -> Connection,
    ) -> Result<Vec<RawTitle>> {
        let mut nodes = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut vars = variables.clone();
            vars["first"] = json!(PAGE_SIZE);
            vars["after"] = json!(after);
            let page = connection(self.graphql(operation, query, vars).await?);
            nodes.extend(page.edges.into_iter().filter_map(|e| e.node));
            match page.page_info {
                Some(PageInfo {
                    has_next_page: true,
                    end_cursor: Some(cursor),
                }) => after = Some(cursor),
                _ => return Ok(nodes),
            }
        }
        tracing::warn!("{operation}: stopped after {MAX_PAGES} pages");
        Ok(nodes)
    }

    /// One GraphQL call; returns `data` deserialized, or the server's errors.
    pub(super) async fn graphql<T: DeserializeOwned>(
        &self,
        operation: &str,
        query: &str,
        mut variables: Value,
    ) -> Result<T> {
        variables["country"] = json!(self.country);
        variables["language"] = json!(self.language);
        let mut req = self
            .http
            .post(ENDPOINT)
            .header("app-version", &self.app_version);
        if !self.token.is_empty() {
            req = req.bearer_auth(&self.token);
        }
        let resp = req
            .json(&json!({
                "operationName": operation,
                "query": query,
                "variables": variables,
            }))
            .send()
            .await
            .with_context(|| format!("{operation}: request failed"))?;

        let status = resp.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            bail!("{operation}: {}", expired_message());
        }
        let body: Value = resp
            .json()
            .await
            .with_context(|| format!("{operation}: HTTP {status}, response was not JSON"))?;
        if let Some(errors) = body
            .get("errors")
            .and_then(Value::as_array)
            .filter(|e| !e.is_empty())
        {
            let auth = errors.iter().any(|e| {
                e.pointer("/extensions/code")
                    .and_then(Value::as_str)
                    .is_some_and(|c| c.contains("AUTH") || c.contains("UNAUTHENTICATED"))
            });
            if auth {
                bail!("{operation}: {}", expired_message());
            }
            let messages: Vec<&str> = errors
                .iter()
                .filter_map(|e| e.get("message")?.as_str())
                .collect();
            bail!(
                "{operation}: JustWatch returned errors: {}",
                messages.join("; ")
            );
        }
        let data = body
            .get("data")
            .cloned()
            .filter(|d| !d.is_null())
            .ok_or_else(|| anyhow!("{operation}: HTTP {status}, no data in response"))?;
        serde_json::from_value(data).with_context(|| format!("{operation}: unexpected data shape"))
    }
}

pub(super) fn expired_message() -> &'static str {
    "JustWatch rejected the token (missing or expired). Copy a fresh one into JW_TOKEN \
     (see README → Getting the token), then press Refresh."
}
