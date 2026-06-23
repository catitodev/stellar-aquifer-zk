use soroban_sdk::{contracttype, Address, BytesN};

/// Registro de compliance armazenado no contrato
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct ComplianceRecord {
    pub producer: Address,
    pub compliance_hash: BytesN<32>,
    pub timestamp: u64,
    pub valid: bool,
}

/// Chave de storage para registros de compliance
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Registro de compliance por produtor
    Compliance(Address),
    /// Admin do contrato
    Admin,
    /// Contador de verificações
    VerifyCount,
}
