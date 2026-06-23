#![no_std]

pub mod privacy_pool;

use soroban_sdk::{
    contract, contractimpl, contracterror, contracttype, Address, BytesN, Env, Symbol,
};

#[contracterror]
#[derive(Clone, Debug, PartialEq)]
pub enum ZapError {
    NullifierAlreadyUsed = 1,
    AgreementNotFound = 2,
    Unauthorized = 3,
    InvalidMerkleProof = 4,
    ProducerNotMember = 5,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct PesAgreement {
    pub producer: Address,
    pub watershed_id: BytesN<32>,
    pub registered_at: u64,
    pub active: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum ZapKey {
    Agreement(Address),
    Nullifier(BytesN<32>),
    Admin,
    MerkleRoot,
    MemberCount,
}

#[contract]
pub struct PesRegistryContract;

#[contractimpl]
impl PesRegistryContract {
    /// Inicializa o registro com admin e merkle root vazio
    pub fn initialize(env: Env, admin: Address) -> Result<(), ZapError> {
        if env.storage().instance().has(&ZapKey::Admin) {
            return Err(ZapError::Unauthorized);
        }
        env.storage().instance().set(&ZapKey::Admin, &admin);
        env.storage().instance().set(&ZapKey::MemberCount, &0u64);

        // Merkle root inicial = hash de zero (árvore vazia)
        let empty_root = BytesN::from_array(&env, &[0u8; 32]);
        env.storage().instance().set(&ZapKey::MerkleRoot, &empty_root);
        Ok(())
    }

    /// Registra acordo PES com nullifier para evitar double-spend
    pub fn register_agreement(
        env: Env,
        admin: Address,
        producer: Address,
        watershed_id: BytesN<32>,
        nullifier: BytesN<32>,
    ) -> Result<(), ZapError> {
        admin.require_auth();

        // Verifica nullifier não utilizado
        if env.storage().persistent().has(&ZapKey::Nullifier(nullifier.clone())) {
            return Err(ZapError::NullifierAlreadyUsed);
        }

        let agreement = PesAgreement {
            producer: producer.clone(),
            watershed_id,
            registered_at: env.ledger().timestamp(),
            active: true,
        };

        // Armazena acordo e marca nullifier
        env.storage()
            .persistent()
            .set(&ZapKey::Agreement(producer.clone()), &agreement);
        env.storage()
            .persistent()
            .set(&ZapKey::Nullifier(nullifier), &true);

        // Incrementa membros
        let count: u64 = env
            .storage()
            .instance()
            .get(&ZapKey::MemberCount)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&ZapKey::MemberCount, &(count + 1));

        env.events().publish(
            (Symbol::new(&env, "agreement_registered"), producer),
            agreement.registered_at,
        );

        Ok(())
    }

    /// Consulta acordo PES de um produtor
    pub fn get_agreement(env: Env, producer: Address) -> Result<PesAgreement, ZapError> {
        env.storage()
            .persistent()
            .get(&ZapKey::Agreement(producer))
            .ok_or(ZapError::AgreementNotFound)
    }

    /// Verifica se um produtor é membro ativo
    pub fn is_member(env: Env, producer: Address) -> bool {
        env.storage()
            .persistent()
            .get::<_, PesAgreement>(&ZapKey::Agreement(producer))
            .map(|a| a.active)
            .unwrap_or(false)
    }

    /// Retorna o merkle root atual (para verificação de membership)
    pub fn get_merkle_root(env: Env) -> BytesN<32> {
        env.storage()
            .instance()
            .get(&ZapKey::MerkleRoot)
            .unwrap_or(BytesN::from_array(&env, &[0u8; 32]))
    }

    /// Atualiza merkle root (admin only, após nova inserção)
    pub fn update_merkle_root(
        env: Env,
        admin: Address,
        new_root: BytesN<32>,
    ) -> Result<(), ZapError> {
        admin.require_auth();
        env.storage().instance().set(&ZapKey::MerkleRoot, &new_root);

        env.events().publish(
            (Symbol::new(&env, "merkle_root_updated"),),
            new_root,
        );

        Ok(())
    }

    /// Retorna contagem de membros registrados
    pub fn member_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&ZapKey::MemberCount)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    fn setup() -> (Env, Address, PesRegistryContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(PesRegistryContract, ());
        let client = PesRegistryContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        client.initialize(&admin);
        (env, admin, client)
    }

    fn make_nullifier(env: &Env, seed: u8) -> BytesN<32> {
        let mut data = [0u8; 32];
        data[0] = seed;
        BytesN::from_array(env, &data)
    }

    fn make_watershed(env: &Env) -> BytesN<32> {
        let data = [0x42u8; 32];
        BytesN::from_array(env, &data)
    }

    #[test]
    fn test_register_agreement() {
        let (env, admin, client) = setup();
        let producer = Address::generate(&env);
        let watershed = make_watershed(&env);
        let nullifier = make_nullifier(&env, 1);

        client.register_agreement(&admin, &producer, &watershed, &nullifier);

        let agreement = client.get_agreement(&producer);
        assert_eq!(agreement.producer, producer);
        assert_eq!(agreement.active, true);
        assert_eq!(client.member_count(), 1);
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #1)")]
    fn test_double_nullifier_rejected() {
        let (env, admin, client) = setup();
        let producer1 = Address::generate(&env);
        let producer2 = Address::generate(&env);
        let watershed = make_watershed(&env);
        let nullifier = make_nullifier(&env, 1);

        client.register_agreement(&admin, &producer1, &watershed, &nullifier);
        // Mesmo nullifier → rejeita
        client.register_agreement(&admin, &producer2, &watershed, &nullifier);
    }

    #[test]
    fn test_is_member() {
        let (env, admin, client) = setup();
        let producer = Address::generate(&env);
        let watershed = make_watershed(&env);
        let nullifier = make_nullifier(&env, 2);

        assert_eq!(client.is_member(&producer), false);
        client.register_agreement(&admin, &producer, &watershed, &nullifier);
        assert_eq!(client.is_member(&producer), true);
    }

    #[test]
    fn test_update_merkle_root() {
        let (env, admin, client) = setup();
        let new_root = BytesN::from_array(&env, &[0xFFu8; 32]);

        client.update_merkle_root(&admin, &new_root);
        assert_eq!(client.get_merkle_root(), new_root);
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #2)")]
    fn test_get_nonexistent_agreement() {
        let (env, _admin, client) = setup();
        let unknown = Address::generate(&env);
        client.get_agreement(&unknown);
    }
}
