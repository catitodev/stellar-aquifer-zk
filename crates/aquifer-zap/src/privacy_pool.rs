use soroban_sdk::{contracttype, Address, BytesN, Env, Symbol};

use crate::{ZapError, ZapKey};

/// Registro de depósito no privacy pool
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct PoolDeposit {
    pub producer: Address,
    pub amount_stroops: i128,
    pub commitment: BytesN<32>,
    pub deposited_at: u64,
    pub withdrawn: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum PoolKey {
    Deposit(BytesN<32>),
    Balance(Address),
    TotalDeposits,
}

/// Deposita no privacy pool com commitment
pub fn deposit(
    env: &Env,
    producer: &Address,
    amount_stroops: i128,
    commitment: BytesN<32>,
) -> Result<(), ZapError> {
    producer.require_auth();

    // Verifica commitment não duplicado
    if env.storage().persistent().has(&PoolKey::Deposit(commitment.clone())) {
        return Err(ZapError::NullifierAlreadyUsed);
    }

    let record = PoolDeposit {
        producer: producer.clone(),
        amount_stroops,
        commitment: commitment.clone(),
        deposited_at: env.ledger().timestamp(),
        withdrawn: false,
    };

    env.storage()
        .persistent()
        .set(&PoolKey::Deposit(commitment.clone()), &record);

    // Atualiza saldo do produtor
    let balance: i128 = env
        .storage()
        .persistent()
        .get(&PoolKey::Balance(producer.clone()))
        .unwrap_or(0);
    env.storage()
        .persistent()
        .set(&PoolKey::Balance(producer.clone()), &(balance + amount_stroops));

    // Atualiza total
    let total: i128 = env
        .storage()
        .instance()
        .get(&PoolKey::TotalDeposits)
        .unwrap_or(0);
    env.storage()
        .instance()
        .set(&PoolKey::TotalDeposits, &(total + amount_stroops));

    env.events().publish(
        (Symbol::new(env, "pool_deposit"), producer.clone()),
        (amount_stroops, commitment),
    );

    Ok(())
}

/// Saca do privacy pool com nullifier (evita double-withdraw)
pub fn withdraw(
    env: &Env,
    producer: &Address,
    amount_stroops: i128,
    nullifier: BytesN<32>,
) -> Result<(), ZapError> {
    producer.require_auth();

    // Verifica nullifier não utilizado
    if env.storage().persistent().has(&ZapKey::Nullifier(nullifier.clone())) {
        return Err(ZapError::NullifierAlreadyUsed);
    }

    // Verifica saldo suficiente
    let balance: i128 = env
        .storage()
        .persistent()
        .get(&PoolKey::Balance(producer.clone()))
        .unwrap_or(0);

    if balance < amount_stroops {
        return Err(ZapError::Unauthorized);
    }

    // Deduz saldo
    env.storage()
        .persistent()
        .set(&PoolKey::Balance(producer.clone()), &(balance - amount_stroops));

    // Marca nullifier como usado
    env.storage()
        .persistent()
        .set(&ZapKey::Nullifier(nullifier.clone()), &true);

    // Atualiza total
    let total: i128 = env
        .storage()
        .instance()
        .get(&PoolKey::TotalDeposits)
        .unwrap_or(0);
    env.storage()
        .instance()
        .set(&PoolKey::TotalDeposits, &(total - amount_stroops));

    env.events().publish(
        (Symbol::new(env, "pool_withdraw"), producer.clone()),
        (amount_stroops, nullifier),
    );

    Ok(())
}

/// Consulta saldo do produtor no pool
pub fn get_balance(env: &Env, producer: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&PoolKey::Balance(producer.clone()))
        .unwrap_or(0)
}

/// Consulta total depositado no pool
pub fn get_total_deposits(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&PoolKey::TotalDeposits)
        .unwrap_or(0)
}
