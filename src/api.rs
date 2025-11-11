use crate::{
    engine::RfqEngine,
    types::{Price, Quantity, Quote, RfqRequest, Side, Trade},
};
use anyhow::Result;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tracing::error;
use uuid::Uuid;

/// Application state
#[derive(Clone)]
pub struct AppState {
    pub engine: RfqEngine,
}

/// Error wrapper for API responses
pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let error_msg = self.0.to_string();
        error!("Request failed: {}", error_msg);

        let status = if error_msg.contains("not found") {
            StatusCode::NOT_FOUND
        } else if error_msg.contains("already closed") {
            StatusCode::BAD_REQUEST
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        };

        (status, Json(serde_json::json!({ "error": error_msg }))).into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateRfqRequest {
    pub instrument: String,
    pub side: Side,
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct CreateRfqResponse {
    pub rfq: RfqRequest,
}

#[derive(Debug, Deserialize)]
pub struct AddQuoteRequest {
    pub market_maker_id: String,
    pub price: i32,
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct AddQuoteResponse {
    pub quote: Quote,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteRfqRequest {
    pub quote_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct ExecuteRfqResponse {
    pub trade: Trade,
}

#[derive(Debug, Serialize)]
pub struct QuotesResponse {
    pub quotes: Vec<Quote>,
    pub best_quote: Option<Quote>,
}

#[derive(Debug, Serialize)]
pub struct TradesResponse {
    pub trades: Vec<Trade>,
}

async fn create_rfq(
    State(state): State<AppState>,
    Json(req): Json<CreateRfqRequest>,
) -> Result<Json<CreateRfqResponse>, AppError> {
    let rfq = state
        .engine
        .create_rfq(req.instrument, req.side, Quantity(req.quantity))?;

    Ok(Json(CreateRfqResponse { rfq }))
}

async fn get_rfq(
    State(state): State<AppState>,
    Path(rfq_id): Path<Uuid>,
) -> Result<Json<RfqRequest>, AppError> {
    let rfq = state.engine.get_rfq(rfq_id)?;

    Ok(Json(rfq))
}

async fn get_open_rfqs(State(state): State<AppState>) -> Result<Json<Vec<RfqRequest>>, AppError> {
    let rfqs = state.engine.get_open_rfqs()?;

    Ok(Json(rfqs))
}

async fn add_quote(
    State(state): State<AppState>,
    Path(rfq_id): Path<Uuid>,
    Json(req): Json<AddQuoteRequest>,
) -> Result<Json<AddQuoteResponse>, AppError> {
    let quote = state.engine.add_quote(
        rfq_id,
        req.market_maker_id,
        Price(req.price),
        Quantity(req.quantity),
    )?;

    Ok(Json(AddQuoteResponse { quote }))
}

async fn get_quotes(
    State(state): State<AppState>,
    Path(rfq_id): Path<Uuid>,
) -> Result<Json<QuotesResponse>, AppError> {
    state.engine.get_rfq(rfq_id)?;

    let quotes = state.engine.get_quotes(rfq_id)?;
    let best_quote = state.engine.get_best_quote(rfq_id)?;

    Ok(Json(QuotesResponse { quotes, best_quote }))
}

async fn execute_rfq(
    State(state): State<AppState>,
    Path(rfq_id): Path<Uuid>,
    Json(req): Json<ExecuteRfqRequest>,
) -> Result<Json<ExecuteRfqResponse>, AppError> {
    let trade = state.engine.execute_rfq(rfq_id, req.quote_id)?;

    Ok(Json(ExecuteRfqResponse { trade }))
}

async fn cancel_rfq(
    State(state): State<AppState>,
    Path(rfq_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state.engine.cancel_rfq(rfq_id)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn get_trades(State(state): State<AppState>) -> Result<Json<TradesResponse>, AppError> {
    let trades = state.engine.get_trades()?;

    Ok(Json(TradesResponse { trades }))
}

async fn get_trades_for_rfq(
    State(state): State<AppState>,
    Path(rfq_id): Path<Uuid>,
) -> Result<Json<TradesResponse>, AppError> {
    state.engine.get_rfq(rfq_id)?;

    let trades = state.engine.get_trades_for_rfq(rfq_id)?;

    Ok(Json(TradesResponse { trades }))
}

pub fn create_router(engine: RfqEngine) -> Router {
    let state = AppState { engine };

    Router::new()
        .route("/rfq", post(create_rfq))
        .route("/rfq/open", get(get_open_rfqs))
        .route("/rfq/:id", get(get_rfq))
        .route("/rfq/:id/cancel", post(cancel_rfq))
        .route("/rfq/:id/quote", post(add_quote))
        .route("/rfq/:id/quotes", get(get_quotes))
        .route("/rfq/:id/execute", post(execute_rfq))
        .route("/trades", get(get_trades))
        .route("/rfq/:id/trades", get(get_trades_for_rfq))
        .with_state(state)
}
