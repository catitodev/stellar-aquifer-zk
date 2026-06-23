# Skill: Noir ZK Circuits

## When to use
Implementing or modifying ZK circuits in `crates/aquifer-zk/circuits/`

## Key patterns
- `assert` for hard constraints (proof fails if violated)
- `Field` type for arithmetic over BN254 scalar field
- `std::hash::poseidon2` for commitments
- Private inputs: no `pub` keyword; Public inputs: `pub` keyword
- Array folding with `fold` for aggregation

## Circuit structure
```noir
fn main(
    readings: [Field; 30],      // private: sensor data
    threshold: pub Field,        // public: compliance threshold
    expected_hash: pub Field,    // public: expected output
) -> pub bool {
    let avg = compute_average(readings);
    assert(avg >= 2);
    assert(avg <= threshold);
    let hash = std::hash::poseidon2([avg, threshold]);
    hash == expected_hash
}

fn compute_average(values: [Field; 30]) -> Field {
    let sum = values.fold(0, |acc, v| acc + v);
    sum / 30
}
```

## Build commands
```bash
cd crates/aquifer-zk/circuits/aquifer_compliance
nargo compile          # compila o circuito
nargo test             # roda testes Noir
nargo prove            # gera prova (requer Prover.toml)
nargo verify           # verifica prova gerada
```

## WASM proving (browser/edge)
```typescript
import { Noir } from '@noir-lang/noir_js';
import { BarretenbergBackend } from '@noir-lang/backend_barretenberg';
import circuit from './aquifer_compliance.json';

const backend = new BarretenbergBackend(circuit);
const noir = new Noir(circuit, backend);
const { proof, publicInputs } = await noir.generateProof(inputs);
```

## References
- Noir docs: https://noir-lang.org/docs/
- Barretenberg: https://github.com/AztecProtocol/barretenberg
- Ref: docs/REFERENCES.md#noir-zk
