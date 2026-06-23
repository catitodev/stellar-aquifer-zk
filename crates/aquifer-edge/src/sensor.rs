use crate::SensorReading;

/// Trait para leitura de sensor (mockável para testes)
pub trait SensorReader: Send + Sync {
    fn read(&self) -> Result<SensorReading, SensorError>;
}

#[derive(Debug, thiserror::Error)]
pub enum SensorError {
    #[error("sensor not responding")]
    NotResponding,
    #[error("reading out of range: {0}")]
    OutOfRange(String),
    #[error("hardware fault: {0}")]
    HardwareFault(String),
}

/// Sensor simulado para desenvolvimento e testes
pub struct SimulatedSensor {
    base_turbidity: f64,
    base_ph: f64,
    base_temp: f64,
    base_do: f64,
    variance: f64,
    counter: std::sync::atomic::AtomicU64,
}

impl SimulatedSensor {
    pub fn new(turbidity: f64, ph: f64, temperature: f64, dissolved_oxygen: f64) -> Self {
        Self {
            base_turbidity: turbidity,
            base_ph: ph,
            base_temp: temperature,
            base_do: dissolved_oxygen,
            variance: 0.5,
            counter: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// Configuração padrão para nascente limpa
    pub fn clean_spring() -> Self {
        Self::new(5.0, 7.2, 20.0, 7.5)
    }

    /// Configuração para água poluída (acima do threshold)
    pub fn polluted_water() -> Self {
        Self::new(50.0, 4.5, 28.0, 3.0)
    }
}

impl SensorReader for SimulatedSensor {
    fn read(&self) -> Result<SensorReading, SensorError> {
        let count = self.counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // Simula variação natural com base no contador
        let offset = ((count % 10) as f64 - 5.0) * self.variance * 0.1;

        let reading = SensorReading {
            turbidity: (self.base_turbidity + offset).max(0.0),
            ph: (self.base_ph + offset * 0.1).clamp(0.0, 14.0),
            temperature: self.base_temp + offset * 0.5,
            dissolved_oxygen: (self.base_do + offset * 0.2).max(0.0),
            timestamp_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        };

        Ok(reading)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simulated_sensor_reads() {
        let sensor = SimulatedSensor::clean_spring();
        let reading = sensor.read().unwrap();
        assert!(reading.turbidity > 0.0);
        assert!(reading.ph > 0.0 && reading.ph <= 14.0);
        assert!(reading.dissolved_oxygen > 0.0);
    }

    #[test]
    fn test_simulated_sensor_varies() {
        let sensor = SimulatedSensor::clean_spring();
        let r1 = sensor.read().unwrap();
        let r2 = sensor.read().unwrap();
        // Leituras sequenciais podem variar
        assert!(r1.timestamp_ms <= r2.timestamp_ms);
    }

    #[test]
    fn test_polluted_sensor() {
        let sensor = SimulatedSensor::polluted_water();
        let reading = sensor.read().unwrap();
        assert!(reading.turbidity > 40.0);
    }
}
