mod api;
mod relay;
mod video;

use axum::Router;
use tower_http::trace::TraceLayer;

use crate::middleware::cors_layer;
use crate::model::SharedState;

pub fn build_router(state: SharedState) -> Router {
    Router::new()
        .merge(relay::routes(state.clone()))
        .merge(video::routes(state.clone()))
        .nest("/api", api::routes(state.clone()))
        .merge(crate::controller::health::health_route())
        .layer(cors_layer())
        .layer(TraceLayer::new_for_http())
}
