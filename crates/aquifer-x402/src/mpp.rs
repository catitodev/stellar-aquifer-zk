use std::collections::HashMap;
use chrono::{DateTime, Utc};
use crate::PaymentRecord;

/// Sessão MPP (Multi-Payment Protocol) para batching
#[derive(Debug, Clone)]
pub struct MppSession {
    pub producer: String,
    pub payments: Vec<PaymentRecord>,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub settled: bool,
}

impl MppSession {
    pub fn new(producer: String) -> Self {
        let now = Utc::now();
        Self {
            producer,
            payments: Vec::new(),
            created_at: now,
            last_activity: now,
            settled: false,
        }
    }

    /// Adiciona pagamento à sessão
    pub fn add_payment(&mut self, record: PaymentRecord) {
        self.payments.push(record);
        self.last_activity = Utc::now();
    }

    /// Verifica se a sessão deve ser liquidada
    pub fn should_settle(&self, batch_size: usize, timeout_secs: u64) -> bool {
        if self.settled {
            return false;
        }
        if self.payments.len() >= batch_size {
            return true;
        }
        let elapsed = Utc::now()
            .signed_duration_since(self.created_at)
            .num_seconds();
        elapsed as u64 >= timeout_secs && !self.payments.is_empty()
    }

    /// Total de stroops na sessão
    pub fn total_stroops(&self) -> i64 {
        self.payments.iter().map(|p| p.amount_stroops).sum()
    }

    /// Marca sessão como liquidada
    pub fn mark_settled(&mut self) {
        self.settled = true;
    }
}

/// Gerenciador de sessões MPP
#[derive(Debug)]
pub struct MppManager {
    sessions: HashMap<String, MppSession>,
    batch_size: usize,
    timeout_secs: u64,
}

impl MppManager {
    pub fn new(batch_size: usize, timeout_secs: u64) -> Self {
        Self {
            sessions: HashMap::new(),
            batch_size,
            timeout_secs,
        }
    }

    /// Obtém ou cria sessão para um produtor
    pub fn get_or_create_session(&mut self, producer: &str) -> &mut MppSession {
        self.sessions
            .entry(producer.to_string())
            .or_insert_with(|| MppSession::new(producer.to_string()))
    }

    /// Adiciona pagamento e retorna se deve liquidar
    pub fn add_payment(&mut self, producer: &str, record: PaymentRecord) -> bool {
        let batch_size = self.batch_size;
        let timeout_secs = self.timeout_secs;
        let session = self.sessions
            .entry(producer.to_string())
            .or_insert_with(|| MppSession::new(producer.to_string()));
        session.add_payment(record);
        session.should_settle(batch_size, timeout_secs)
    }

    /// Retorna sessões prontas para liquidação
    pub fn sessions_to_settle(&self) -> Vec<&MppSession> {
        self.sessions
            .values()
            .filter(|s| s.should_settle(self.batch_size, self.timeout_secs))
            .collect()
    }

    /// Marca sessão como liquidada e remove
    pub fn settle_session(&mut self, producer: &str) -> Option<MppSession> {
        if let Some(session) = self.sessions.get_mut(producer) {
            session.mark_settled();
            self.sessions.remove(producer)
        } else {
            None
        }
    }

    /// Quantidade de sessões ativas
    pub fn active_session_count(&self) -> usize {
        self.sessions.values().filter(|s| !s.settled).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_record(amount: i64) -> PaymentRecord {
        PaymentRecord {
            payer: "GTEST".to_string(),
            amount_stroops: amount,
            tx_hash: format!("tx_{}", amount),
            verified_at: Utc::now(),
        }
    }

    #[test]
    fn test_session_batch_settlement() {
        let mut manager = MppManager::new(3, 60);

        let should_settle = manager.add_payment("producer1", make_record(100));
        assert!(!should_settle);

        let should_settle = manager.add_payment("producer1", make_record(200));
        assert!(!should_settle);

        // Terceiro pagamento atinge batch_size=3
        let should_settle = manager.add_payment("producer1", make_record(300));
        assert!(should_settle);
    }

    #[test]
    fn test_session_total_stroops() {
        let mut session = MppSession::new("producer1".to_string());
        session.add_payment(make_record(100));
        session.add_payment(make_record(200));
        session.add_payment(make_record(300));
        assert_eq!(session.total_stroops(), 600);
    }

    #[test]
    fn test_separate_sessions_per_producer() {
        let mut manager = MppManager::new(5, 60);
        manager.add_payment("producer1", make_record(100));
        manager.add_payment("producer2", make_record(200));

        assert_eq!(manager.active_session_count(), 2);
    }

    #[test]
    fn test_settle_session() {
        let mut manager = MppManager::new(2, 60);
        manager.add_payment("producer1", make_record(100));
        manager.add_payment("producer1", make_record(200));

        let settled = manager.settle_session("producer1");
        assert!(settled.is_some());
        assert_eq!(settled.unwrap().total_stroops(), 300);
        assert_eq!(manager.active_session_count(), 0);
    }
}
