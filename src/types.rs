use serde::{Deserialize, Serialize};
use std::ops::Deref;
use uuid::Uuid;

/// Price of an instrument
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Price(pub i32);

impl Deref for Price {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<i32> for Price {
    fn from(value: i32) -> Self {
        Price(value)
    }
}

/// Quantity of an instrument
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity(pub i32);

impl Deref for Quantity {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<i32> for Quantity {
    fn from(value: i32) -> Self {
        Quantity(value)
    }
}

/// Trade side
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Buy,
    Sell,
}

/// RFQ request status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RfqStatus {
    Open,
    Executed,
    Cancelled,
    Expired,
}

/// Request for quote
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RfqRequest {
    pub id: Uuid,
    pub instrument: String,
    pub side: Side,
    pub quantity: Quantity,
    pub status: RfqStatus,
}

impl RfqRequest {
    pub fn new(instrument: String, side: Side, quantity: Quantity) -> Self {
        RfqRequest {
            id: Uuid::new_v4(),
            instrument,
            side,
            quantity,
            status: RfqStatus::Open,
        }
    }
}

/// Market maker quote
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    pub id: Uuid,
    pub rfq_id: Uuid,
    pub market_maker_id: String,
    pub price: Price,
    pub quantity: Quantity,
}

impl Quote {
    pub fn new(rfq_id: Uuid, market_maker_id: String, price: Price, quantity: Quantity) -> Self {
        Quote {
            id: Uuid::new_v4(),
            rfq_id,
            market_maker_id,
            price,
            quantity,
        }
    }
}

/// Executed trade
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    pub id: Uuid,
    pub rfq_id: Uuid,
    pub quote_id: Uuid,
    pub market_maker_id: String,
    pub price: Price,
    pub quantity: Quantity,
    pub side: Side,
}

impl Trade {
    pub fn new(
        rfq_id: Uuid,
        quote_id: Uuid,
        market_maker_id: String,
        price: Price,
        quantity: Quantity,
        side: Side,
    ) -> Self {
        Trade {
            id: Uuid::new_v4(),
            rfq_id,
            quote_id,
            market_maker_id,
            price,
            quantity,
            side,
        }
    }
}
