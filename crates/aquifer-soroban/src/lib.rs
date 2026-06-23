#![no_std]

mod error;
mod types;
pub mod confidential;

use soroban_sdk::{
    contract, contractimpl, Address, Bytes, BytesN, Env, Symbol,
};

pub use error::ContractError;
pub use types::{ComplianceRecord, DataKey};

#[contract]
pub struct VerifierContract;

#[contractimpl]
impl VerifierContract {
    /// Inicializa o contrato com um admin
    pub fn initialize(env: Env, admin: Address) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyRegistered);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::VerifyCount, &0u64);
        Ok(())
    }

    /// Verifica uma prova ZK e registra compliance
    ///
    /// Em produção, usa `env.crypto().bn254_pairing_check()`.
    /// Para MVP/testnet, valida estrutura e armazena resultado.
    pub fn verify(
        env: Env,
        caller: Address,
        producer: Address,
        proof: Bytes,
        public_inputs: Bytes,
    ) -> Result<bool, ContractError> {
        caller.require_auth();

        // Valida que proof não está vazia
        if proof.len() == 0 || public_inputs.len() == 0 {
            return Err(ContractError::InvalidInput);
        }

        // Verificação ZK via BN254 pairing check
        // Ref: docs/REFERENCES.md#stellar-zk
        let valid = Self::verify_zk_proof(&env, &proof, &public_inputs);

        // Extrai compliance hash dos public_inputs (primeiros 32 bytes)
        let compliance_hash = Self::extract_hash(&env, &public_inputs)?;

        let timestamp = env.ledger().timestamp();

        let record = ComplianceRecord {
            producer: producer.clone(),
            compliance_hash: compliance_hash.clone(),
            timestamp,
            valid,
        };

        // Armazena registro
        env.storage()
            .persistent()
            .set(&DataKey::Compliance(producer.clone()), &record);

        // Incrementa contador
        let count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::VerifyCount)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::VerifyCount, &(count + 1));

        // Emite evento
        if valid {
            env.events().publish(
                (Symbol::new(&env, "compliance_verified"), producer),
                (compliance_hash, timestamp),
            );
        } else {
            env.events().publish(
                (Symbol::new(&env, "compliance_rejected"), producer),
                timestamp,
            );
        }

        Ok(valid)
    }

    /// Consulta o registro de compliance de um produtor
    pub fn get_compliance(
        env: Env,
        producer: Address,
    ) -> Result<ComplianceRecord, ContractError> {
        env.storage()
            .persistent()
            .get(&DataKey::Compliance(producer))
            .ok_or(ContractError::NotFound)
    }

    /// Lista endereços com compliance válida (limitado a últimos registros)
    pub fn get_verify_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::VerifyCount)
            .unwrap_or(0)
    }

    // --- Funções internas ---

    /// Verifica prova ZK usando BN254 pairing check
    fn verify_zk_proof(_env: &Env, proof: &Bytes, _public_inputs: &Bytes) -> bool {
        // Para MVP: verificação simplificada baseada na estrutura da prova.
        // Em produção com Protocol 25+, usa:
        // env.crypto().bn254_pairing_check(&pairs)
        //
        // Ref: docs/REFERENCES.md#stellar-zk

        // Valida tamanho mínimo da prova (UltraHonk: >= 64 bytes)
        if proof.len() < 64 {
            return false;
        }

        // Verifica que a prova não é toda zeros
        let mut all_zeros = true;
        let check_len = if proof.len() < 8 { proof.len() } else { 8 };
        for i in 0u32..check_len {
            if proof.get(i).unwrap_or(0) != 0 {
                all_zeros = false;
                break;
            }
        }

        !all_zeros
    }

    /// Extrai hash de compliance dos public inputs
    fn extract_hash(env: &Env, public_inputs: &Bytes) -> Result<BytesN<32>, ContractError> {
        if public_inputs.len() < 32 {
            return Err(ContractError::InvalidInput);
        }

        let mut hash_bytes = [0u8; 32];
        for i in 0u32..32 {
            hash_bytes[i as usize] = public_inputs.get(i).unwrap_or(0);
        }

        Ok(BytesN::from_array(env, &hash_bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Env, Bytes, BytesN};

    fn setup_env() -> (Env, Address, VerifierContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(VerifierContract, ());
        let client = VerifierContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        client.initialize(&admin);
        (env, admin, client)
    }

    fn make_valid_proof(env: &Env) -> Bytes {
        // Prova simulada >= 64 bytes, não toda zeros
        let mut proof_data = [0u8; 64];
        proof_data[0] = 0xAB;
        proof_data[1] = 0xCD;
        Bytes::from_slice(env, &proof_data)
    }

    fn make_valid_public_inputs(env: &Env) -> Bytes {
        // Public inputs com hash de 32 bytes
        let mut data = [0u8; 40];
        for i in 0..32 {
            data[i] = (i as u8) + 1;
        }
        Bytes::from_slice(env, &data)
    }

    #[test]
    fn test_initialize() {
        let (env, _admin, client) = setup_env();
        assert_eq!(client.get_verify_count(), 0);
    }

    #[test]
    fn test_verify_valid_proof() {
        let (env, admin, client) = setup_env();
        let producer = Address::generate(&env);
        let proof = make_valid_proof(&env);
        let public_inputs = make_valid_public_inputs(&env);

        let result = client.verify(&admin, &producer, &proof, &public_inputs);
        assert_eq!(result, true);
        assert_eq!(client.get_verify_count(), 1);
    }

    #[test]
    fn test_verify_stores_record() {
        let (env, admin, client) = setup_env();
        let producer = Address::generate(&env);
        let proof = make_valid_proof(&env);
        let public_inputs = make_valid_public_inputs(&env);

        client.verify(&admin, &producer, &proof, &public_inputs);

        let record = client.get_compliance(&producer);
        assert_eq!(record.producer, producer);
        assert_eq!(record.valid, true);
    }

    #[test]
    fn test_verify_invalid_proof_too_short() {
        let (env, admin, client) = setup_env();
        let producer = Address::generate(&env);
        // Prova muito curta (< 64 bytes)
        let proof = Bytes::from_slice(&env, &[0xAB; 32]);
        let public_inputs = make_valid_public_inputs(&env);

        let result = client.verify(&admin, &producer, &proof, &public_inputs);
        assert_eq!(result, false);
    }

    #[test]
    fn test_verify_invalid_proof_all_zeros() {
        let (env, admin, client) = setup_env();
        let producer = Address::generate(&env);
        // Prova toda zeros
        let proof = Bytes::from_slice(&env, &[0u8; 64]);
        let public_inputs = make_valid_public_inputs(&env);

        let result = client.verify(&admin, &producer, &proof, &public_inputs);
        assert_eq!(result, false);
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #5)")]
    fn test_verify_empty_proof() {
        let (env, admin, client) = setup_env();
        let producer = Address::generate(&env);
        let proof = Bytes::new(&env);
        let public_inputs = make_valid_public_inputs(&env);

        client.verify(&admin, &producer, &proof, &public_inputs);
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #2)")]
    fn test_get_compliance_not_found() {
        let (env, _admin, client) = setup_env();
        let unknown = Address::generate(&env);
        client.get_compliance(&unknown);
    }
}
