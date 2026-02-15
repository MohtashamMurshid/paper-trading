use std::convert::Infallible;

use axum::{
    Json, Router,
    extract::State,
    response::{
        Html,
        sse::{Event, KeepAlive, Sse},
    },
    routing::get,
};
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use crate::web::WebState;

pub fn router(state: WebState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/state", get(get_state))
        .route("/api/stream", get(stream_state))
        .with_state(state)
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../../web/index.html"))
}

async fn get_state(State(state): State<WebState>) -> Json<crate::types::DashboardState> {
    Json(state.current().await)
}

async fn stream_state(
    State(state): State<WebState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let initial = state.current().await;
    let initial_event = tokio_stream::once(Ok::<Event, Infallible>(
        Event::default()
            .event("update")
            .data(serde_json::to_string(&initial).unwrap_or_default()),
    ));

    let updates = BroadcastStream::new(state.subscribe()).filter_map(|message| {
        let state = message.ok()?;
        let payload = serde_json::to_string(&state).ok()?;
        Some(Ok(Event::default().event("update").data(payload)))
    });

    Sse::new(initial_event.chain(updates)).keep_alive(
        KeepAlive::new()
            .interval(std::time::Duration::from_secs(10))
            .text("keepalive"),
    )
}
