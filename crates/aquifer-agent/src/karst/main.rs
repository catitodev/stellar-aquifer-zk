#[path = "../shared/mod.rs"]
mod shared;

use std::collections::HashMap;

use shared::config::KarstConfig;
use shared::types::{AnomalyAlert, AnomalyType, WaterReading};

use chrono::{DateTime, Utc};
use tokio::sync::mpsc;
use tracing::{error, info, warn};

/// Histórico de leituras por produtor
struct ReadingHistory {
    readings: Vec<(f64, DateTime<Utc>)>,
    max_window: usize,
}

impl ReadingHistory {
    fn new(max_window: usize) -> Self {
        Self {
            readings: Vec::new(),
            max_window,
        }
    }

    fn push(&mut self, value: f64, timestamp: DateTime<Utc>) {
        self.readings.push((value, timestamp));
        if self.readings.len() > self.max_window {
            self.readings.remove(0);
        }
    }

    fn mean(&self) -> f64 {
        if self.readings.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.readings.iter().map(|(v, _)| v).sum();
        sum / self.readings.len() as f64
    }

    fn std_dev(&self) -> f64 {
        if self.readings.len() < 2 {
            return 0.0;
        }
        let mean = self.mean();
        let variance: f64 = self
            .readings
            .iter()
            .map(|(v, _)| (v - mean).powi(2))
            .sum::<f64>()
            / (self.readings.len() - 1) as f64;
        variance.sqrt()
    }

    fn zscore(&self, value: f64) -> f64 {
        let std = self.std_dev();
        if std == 0.0 {
            return 0.0;
        }
        (value - self.mean()) / std
    }

    /// Verifica sensor travado: N leituras idênticas consecutivas
    fn is_tampered(&self, repeat_count: usize) -> bool {
        if self.readings.len() < repeat_count {
            return false;
        }
        let tail = &self.readings[self.readings.len() - repeat_count..];
        let first = tail[0].0;
        tail.iter().all(|(v, _)| (*v - first).abs() < f64::EPSILON)
    }

    /// Verifica salto impossível: delta > 5 desvios padrão entre últimas 2 leituras
    fn has_impossible_jump(&self) -> bool {
        if self.readings.len() < 2 {
            return false;
        }
        let std = self.std_dev();
        if std == 0.0 {
            return false;
        }
        let last = self.readings[self.readings.len() - 1].0;
        let prev = self.readings[self.readings.len() - 2].0;
        (last - prev).abs() > 5.0 * std
    }

    /// Verifica flatline: sem variação por mais de N horas
    fn is_flatline(&self, hours: u64) -> bool {
        if self.readings.len() < 2 {
            return false;
        }
        let last_time = self.readings.last().unwrap().1;
        let first_val = self.readings[0].0;

        // Verifica se todas as leituras dentro do período são iguais
        let cutoff = last_time - chrono::Duration::hours(hours as i64);
        let recent: Vec<_> = self
            .readings
            .iter()
            .filter(|(_, t)| *t >= cutoff)
            .collect();

        if recent.len() < 2 {
            return false;
        }

        recent
            .iter()
            .all(|(v, _)| (*v - first_val).abs() < f64::EPSILON)
    }
}

/// Analisa uma leitura e detecta anomalias
fn analyze_reading(
    reading: &WaterReading,
    history: &mut ReadingHistory,
    config: &KarstConfig,
) -> Vec<AnomalyAlert> {
    let value = reading.primary_value();

    let mut alerts = Vec::new();

    // Calcula z-score e jump ANTES de inserir (para usar histórico limpo)
    let zscore = if history.readings.len() >= 10 {
        history.zscore(value)
    } else {
        0.0
    };

    let prev_std = history.std_dev();
    let has_jump = if history.readings.len() >= 2 && prev_std > 0.0 {
        let prev_val = history.readings.last().unwrap().0;
        (value - prev_val).abs() > 5.0 * prev_std
    } else {
        false
    };

    // Agora insere no histórico
    history.push(value, reading.timestamp);

    // Z-score outlier
    if zscore.abs() > config.zscore_threshold {
        alerts.push(AnomalyAlert {
            producer: reading.producer.clone(),
            anomaly_type: AnomalyType::Outlier,
            zscore,
            detected_at: Utc::now(),
            reading: reading.clone(),
        });
    }

    // Sensor travado
    if history.is_tampered(config.tamper_repeat_count) {
        alerts.push(AnomalyAlert {
            producer: reading.producer.clone(),
            anomaly_type: AnomalyType::SensorTamper,
            zscore: 0.0,
            detected_at: Utc::now(),
            reading: reading.clone(),
        });
    }

    // Salto impossível
    if has_jump {
        alerts.push(AnomalyAlert {
            producer: reading.producer.clone(),
            anomaly_type: AnomalyType::ImpossibleJump,
            zscore,
            detected_at: Utc::now(),
            reading: reading.clone(),
        });
    }

    // Flatline
    if history.is_flatline(config.flatline_hours) {
        alerts.push(AnomalyAlert {
            producer: reading.producer.clone(),
            anomaly_type: AnomalyType::Flatline,
            zscore: 0.0,
            detected_at: Utc::now(),
            reading: reading.clone(),
        });
    }

    alerts
}

/// Envia alerta para webhook de escalação
async fn escalate_webhook(
    http_client: &reqwest::Client,
    url: &str,
    alert: &AnomalyAlert,
) -> Result<(), shared::error::AgentError> {
    let response = http_client
        .post(url)
        .json(alert)
        .send()
        .await
        .map_err(shared::error::AgentError::Http)?;

    if !response.status().is_success() {
        return Err(shared::error::AgentError::WebhookFailed(format!(
            "escalation webhook returned {}",
            response.status()
        )));
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("aquifer_agent=info".parse().unwrap()),
        )
        .json()
        .init();

    info!("KARST anomaly detection agent starting");

    let config = match KarstConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "failed to load configuration");
            std::process::exit(1);
        }
    };

    let http_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("failed to build HTTP client");

    let mut histories: HashMap<String, ReadingHistory> = HashMap::new();

    // Canal de leituras (em modo standalone, sem produtor)
    let (_reading_tx, mut reading_rx) = mpsc::channel::<WaterReading>(256);

    info!("waiting for water readings");

    while let Some(reading) = reading_rx.recv().await {
        let history = histories
            .entry(reading.producer.clone())
            .or_insert_with(|| ReadingHistory::new(config.history_window));

        let alerts = analyze_reading(&reading, history, &config);

        for alert in &alerts {
            warn!(
                producer_hash = %&alert.producer[..8.min(alert.producer.len())],
                anomaly_type = ?alert.anomaly_type,
                zscore = alert.zscore,
                "anomaly detected"
            );

            if let Err(e) = escalate_webhook(&http_client, &config.webhook_url, alert).await {
                error!(error = %e, "failed to escalate anomaly");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_config() -> KarstConfig {
        KarstConfig {
            webhook_url: "https://test.com/hook".to_string(),
            zscore_threshold: 3.0,
            history_window: 168,
            flatline_hours: 24,
            tamper_repeat_count: 5,
        }
    }

    fn make_reading(producer: &str, turbidity: f64) -> WaterReading {
        WaterReading {
            producer: producer.to_string(),
            turbidity,
            ph: 7.0,
            temperature: 22.0,
            dissolved_oxygen: 6.5,
            timestamp: Utc::now(),
        }
    }

    #[test]
    fn test_zscore_outlier_detection() {
        let config = default_config();
        let mut history = ReadingHistory::new(168);

        // Popula histórico com valores normais (média ~10, std ~1)
        for i in 0..30 {
            let reading = make_reading("GTEST", 10.0 + (i as f64 % 3.0) - 1.0);
            analyze_reading(&reading, &mut history, &config);
        }

        // Valor extremo (muito acima da média)
        let extreme = make_reading("GTEST", 50.0);
        let alerts = analyze_reading(&extreme, &mut history, &config);

        assert!(alerts.iter().any(|a| a.anomaly_type == AnomalyType::Outlier));
    }

    #[test]
    fn test_sensor_tamper_detection() {
        let config = default_config();
        let mut history = ReadingHistory::new(168);

        // 5 leituras idênticas (sensor travado)
        for _ in 0..5 {
            let reading = make_reading("GTEST", 10.0);
            let _ = analyze_reading(&reading, &mut history, &config);
        }

        // A 5ª leitura deve detectar tamper
        assert!(history.is_tampered(5));
    }

    #[test]
    fn test_impossible_jump_detection() {
        let config = default_config();
        let mut history = ReadingHistory::new(168);

        // Leituras normais
        for i in 0..20 {
            let reading = make_reading("GTEST", 10.0 + (i as f64 % 2.0));
            analyze_reading(&reading, &mut history, &config);
        }

        // Salto gigantesco
        let jump = make_reading("GTEST", 200.0);
        let alerts = analyze_reading(&jump, &mut history, &config);

        assert!(alerts.iter().any(|a| a.anomaly_type == AnomalyType::ImpossibleJump));
    }

    #[test]
    fn test_normal_readings_no_alert() {
        let config = default_config();
        let mut history = ReadingHistory::new(168);

        // Leituras normais com variação moderada
        for i in 0..30 {
            let reading = make_reading("GTEST", 10.0 + (i as f64 % 4.0) - 2.0);
            let alerts = analyze_reading(&reading, &mut history, &config);
            // Primeiras leituras não devem gerar alerta
            if i > 10 {
                assert!(
                    alerts.is_empty(),
                    "unexpected alert at reading {}: {:?}",
                    i,
                    alerts
                );
            }
        }
    }
}
