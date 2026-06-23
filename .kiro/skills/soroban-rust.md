# Skill: Soroban Smart Contracts

## When to use
Implementing or modifying contracts in `crates/aquifer-soroban/` and `crates/aquifer-zap/`

## Key patterns
```rust
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Bytes, Env, Vec, Symbol};

#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    pub fn my_fn(env: Env, caller: Address) -> Result<bool, ContractError> {
        caller.require_auth();
        // logic here
        Ok(true)
    }
}
```

## Storage patterns
```rust
// Persistent (survives ledger cleanup)
env.storage().persistent().set(&key, &value);
env.storage().persistent().get::<K, V>(&key).ok_or(ContractError::NotFound)?;

// Temporary (cleaned up automatically)
env.storage().temporary().set(&key, &value);

// Instance (contract lifetime)
env.storage().instance().set(&key, &value);
```

## Events
```rust
env.events().publish(
    (Symbol::new(&env, "compliance_verified"), producer.clone()),
    (compliance_hash, timestamp),
);
```

## ZK host functions (Protocol 25/26)
```rust
// BN254 pairing check para verificação UltraHonk
let valid = env.crypto().bn254_pairing_check(&pairs);

// Poseidon2 hash
let hash = env.crypto().poseidon2(&data);
```

## Error handling
```rust
#[contracterror]
#[derive(Clone, Debug, PartialEq)]
pub enum ContractError {
    InvalidProof = 1,
    NotFound = 2,
    Unauthorized = 3,
    AlreadyRegistered = 4,
}
```

## Testing
```rust
#[cfg(test)]
mod tests {
    use soroban_sdk::testutils::{Address as _, Events};
    use super::*;

    #[test]
    fn test_verify_valid_proof() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, VerifierContract);
        let client = VerifierContractClient::new(&env, &contract_id);
        // ...
    }
}
```

## Build & deploy
```bash
cargo build --target wasm32-unknown-unknown --release
stellar contract deploy --wasm target/wasm32-unknown-unknown/release/aquifer_soroban.wasm --network testnet
```

## References
- Soroban SDK: https://docs.rs/soroban-sdk/latest/
- ZK on Stellar: https://developers.stellar.org/docs/build/apps/zk
- Ref: docs/REFERENCES.md#soroban
