mod app;
mod jw;
mod model;
mod report;
mod source;
mod web;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    app::run().await
}
