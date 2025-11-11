use crate::types::{Price, Quantity, Quote, RfqRequest, RfqStatus, Side, Trade};
use anyhow::{anyhow, bail, Result};
use parking_lot::RwLock;
use std::{collections::HashMap, sync::Arc};
use uuid::Uuid;

/// RFQ engine
#[derive(Debug, Clone, Default)]
pub struct RfqEngine {
    rfqs: Arc<RwLock<HashMap<Uuid, Arc<RfqRequest>>>>,
    quotes: Arc<RwLock<HashMap<Uuid, Vec<Arc<Quote>>>>>,
    trades: Arc<RwLock<Vec<Arc<Trade>>>>,
}


impl RfqEngine {
    pub fn new() -> Self {
        RfqEngine::default()
    }

    pub fn create_rfq(
        &self,
        instrument: String,
        side: Side,
        quantity: Quantity,
    ) -> Result<RfqRequest> {
        let rfq = RfqRequest::new(instrument, side, quantity);
        let rfq_arc = Arc::new(rfq.clone());
        let mut rfqs = self.rfqs.write();
        rfqs.insert(rfq.id, rfq_arc);

        Ok(rfq)
    }

    pub fn get_rfq(&self, rfq_id: Uuid) -> Result<RfqRequest> {
        let rfqs = self.rfqs.read();
        let rfq = rfqs.get(&rfq_id).map(|arc| (**arc).clone());

        rfq.ok_or_else(|| anyhow!("RFQ not found"))
    }

    pub fn get_open_rfqs(&self) -> Result<Vec<RfqRequest>> {
        let rfqs = self.rfqs.read();
        let open_rfqs = rfqs
            .values()
            .filter(|rfq| rfq.status == RfqStatus::Open)
            .map(|arc| (**arc).clone())
            .collect();

        Ok(open_rfqs)
    }

    pub fn add_quote(
        &self,
        rfq_id: Uuid,
        market_maker_id: String,
        price: Price,
        quantity: Quantity,
    ) -> Result<Quote> {
        let rfq_status = {
            let rfqs = self.rfqs.read();
            rfqs.get(&rfq_id)
                .map(|arc| arc.status)
                .ok_or_else(|| anyhow!("RFQ not found"))?
        };

        if rfq_status != RfqStatus::Open {
            bail!("RFQ already closed");
        }

        let quote = Quote::new(rfq_id, market_maker_id, price, quantity);
        let quote_arc = Arc::new(quote.clone());
        let mut quotes = self.quotes.write();
        quotes.entry(rfq_id).or_default().push(quote_arc);

        Ok(quote)
    }

    pub fn get_quotes(&self, rfq_id: Uuid) -> Result<Vec<Quote>> {
        let quotes = self.quotes.read();
        let rfq_quotes = quotes
            .get(&rfq_id)
            .map(|vec| vec.iter().map(|arc| (**arc).clone()).collect())
            .unwrap_or_default();

        Ok(rfq_quotes)
    }

    pub fn get_best_quote(&self, rfq_id: Uuid) -> Result<Option<Quote>> {
        let quotes = self.get_quotes(rfq_id)?;
        let rfq = self.get_rfq(rfq_id)?;
        let best = match rfq.side {
            Side::Buy => quotes.into_iter().min_by_key(|q| q.price),
            Side::Sell => quotes.into_iter().max_by_key(|q| q.price),
        };

        Ok(best)
    }

    pub fn execute_rfq(&self, rfq_id: Uuid, quote_id: Uuid) -> Result<Trade> {
        let (rfq_side, rfq_quantity, (market_maker_id, price, quantity)) = {
            let rfqs = self.rfqs.read();
            let rfq = rfqs.get(&rfq_id).ok_or_else(|| anyhow!("RFQ not found"))?;

            if rfq.status != RfqStatus::Open {
                bail!("RFQ already closed");
            }

            let quotes = self.quotes.read();
            let rfq_quotes = quotes.get(&rfq_id).ok_or_else(|| anyhow!("Quote not found"))?;
            let quote = rfq_quotes
                .iter()
                .find(|q| q.id == quote_id)
                .ok_or_else(|| anyhow!("Quote not found"))?;

            if quote.rfq_id != rfq_id {
                bail!("Quote does not match RFQ");
            }

            (rfq.side, rfq.quantity, (quote.market_maker_id.clone(), quote.price, quote.quantity))
        };

        let trade_quantity = Quantity((*quantity).min(*rfq_quantity));
        let trade = Trade::new(
            rfq_id,
            quote_id,
            market_maker_id,
            price,
            trade_quantity,
            rfq_side,
        );

        {
            let mut rfqs = self.rfqs.write();
            if let Some(rfq) = rfqs.get_mut(&rfq_id) {
                Arc::make_mut(rfq).status = RfqStatus::Executed;
            }
        }

        let trade_arc = Arc::new(trade.clone());
        let mut trades = self.trades.write();
        trades.push(trade_arc);

        Ok(trade)
    }

    pub fn cancel_rfq(&self, rfq_id: Uuid) -> Result<()> {
        let mut rfqs = self.rfqs.write();
        let rfq = rfqs.get_mut(&rfq_id).ok_or_else(|| anyhow!("RFQ not found"))?;

        if rfq.status != RfqStatus::Open {
            bail!("RFQ already closed");
        }

        Arc::make_mut(rfq).status = RfqStatus::Cancelled;

        Ok(())
    }

    pub fn get_trades(&self) -> Result<Vec<Trade>> {
        let trades = self.trades.read();
        let all_trades = trades.iter().map(|arc| (**arc).clone()).collect();

        Ok(all_trades)
    }

    pub fn get_trades_for_rfq(&self, rfq_id: Uuid) -> Result<Vec<Trade>> {
        let trades = self.trades.read();
        let rfq_trades = trades
            .iter()
            .filter(|t| t.rfq_id == rfq_id)
            .map(|arc| (**arc).clone())
            .collect();

        Ok(rfq_trades)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_get_rfq() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("BTC/USDC".to_string(), Side::Buy, Quantity(1))
            .unwrap();

        assert_eq!(rfq.instrument, "BTC/USDC");
        assert_eq!(rfq.side, Side::Buy);
        assert_eq!(*rfq.quantity, 1);
        assert_eq!(rfq.status, RfqStatus::Open);

        let retrieved = engine.get_rfq(rfq.id).unwrap();
        assert_eq!(retrieved, rfq);
    }

    #[test]
    fn test_add_quote() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("ETH/USDT".to_string(), Side::Buy, Quantity(50))
            .unwrap();

        let quote = engine
            .add_quote(rfq.id, "MM1".to_string(), Price(3500), Quantity(50))
            .unwrap();

        assert_eq!(quote.rfq_id, rfq.id);
        assert_eq!(quote.market_maker_id, "MM1");
        assert_eq!(*quote.price, 3500);
    }

    #[test]
    fn test_best_quote_for_buy() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("BTC/USDC".to_string(), Side::Buy, Quantity(1))
            .unwrap();

        engine
            .add_quote(rfq.id, "MM1".to_string(), Price(105200), Quantity(1))
            .unwrap();
        engine
            .add_quote(rfq.id, "MM2".to_string(), Price(105150), Quantity(1))
            .unwrap();
        engine
            .add_quote(rfq.id, "MM3".to_string(), Price(105300), Quantity(1))
            .unwrap();

        let best = engine.get_best_quote(rfq.id).unwrap().unwrap();
        assert_eq!(*best.price, 105150);
        assert_eq!(best.market_maker_id, "MM2");
    }

    #[test]
    fn test_best_quote_for_sell() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("ETH/USDT".to_string(), Side::Sell, Quantity(100))
            .unwrap();

        engine
            .add_quote(rfq.id, "MM1".to_string(), Price(3500), Quantity(100))
            .unwrap();
        engine
            .add_quote(rfq.id, "MM2".to_string(), Price(3520), Quantity(100))
            .unwrap();
        engine
            .add_quote(rfq.id, "MM3".to_string(), Price(3490), Quantity(100))
            .unwrap();

        let best = engine.get_best_quote(rfq.id).unwrap().unwrap();
        assert_eq!(*best.price, 3520);
        assert_eq!(best.market_maker_id, "MM2");
    }

    #[test]
    fn test_execute_rfq() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("BTC/USDC".to_string(), Side::Buy, Quantity(1))
            .unwrap();

        let quote = engine
            .add_quote(rfq.id, "MM1".to_string(), Price(105200), Quantity(1))
            .unwrap();

        let trade = engine.execute_rfq(rfq.id, quote.id).unwrap();

        assert_eq!(trade.rfq_id, rfq.id);
        assert_eq!(trade.quote_id, quote.id);
        assert_eq!(*trade.price, 105200);
        assert_eq!(*trade.quantity, 1);

        let updated_rfq = engine.get_rfq(rfq.id).unwrap();
        assert_eq!(updated_rfq.status, RfqStatus::Executed);
    }

    #[test]
    fn test_cannot_add_quote_to_closed_rfq() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("SOL/USDC".to_string(), Side::Buy, Quantity(200))
            .unwrap();

        let quote = engine
            .add_quote(rfq.id, "MM1".to_string(), Price(180), Quantity(200))
            .unwrap();

        engine.execute_rfq(rfq.id, quote.id).unwrap();

        let result = engine.add_quote(rfq.id, "MM2".to_string(), Price(175), Quantity(200));
        assert!(result.is_err());
    }

    #[test]
    fn test_cancel_rfq() {
        let engine = RfqEngine::new();
        let rfq = engine
            .create_rfq("SOL/USDT".to_string(), Side::Sell, Quantity(500))
            .unwrap();

        engine.cancel_rfq(rfq.id).unwrap();

        let updated_rfq = engine.get_rfq(rfq.id).unwrap();
        assert_eq!(updated_rfq.status, RfqStatus::Cancelled);

        let result = engine.add_quote(rfq.id, "MM1".to_string(), Price(40), Quantity(500));
        assert!(result.is_err());
    }
}
