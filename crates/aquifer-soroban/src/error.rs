use soroban_sdk::contracterror;

#[contracterror]
#[derive(Clone, Debug, PartialEq)]
pub enum ContractError {
    /// Prova ZK inválida (pairing check falhou)
    InvalidProof = 1,
    /// Produtor não encontrado no registro
    NotFound = 2,
    /// Chamador não autorizado
    Unauthorized = 3,
    /// Compliance já registrada para este ciclo
    AlreadyRegistered = 4,
    /// Dados de entrada malformados
    InvalidInput = 5,
}
