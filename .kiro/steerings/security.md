# Steering: Security Practices

## Secrets management
- All secrets via environment variables, never hardcoded
- Use `std::env::var("KEY").expect("KEY must be set")` pattern
- Never log private keys, seeds, or full Stellar addresses
- Log only hashed identifiers: `sha256(producer_address)[..8]`

## Smart contracts
- `require_auth()` on every function that modifies state
- Validate all inputs before processing
- No reentrancy risk (Soroban prevents by design, but avoid cross-contract calls in loops)
- Emit events for every state transition (audit trail)

## ZK circuits
- Minimize constraint count (reduces proving time + attack surface)
- No under-constrained variables (all inputs must be constrained)
- Sanity checks on inputs (`avg >= 2` prevents trivially-passing proofs)
- Formal verification before mainnet

## Agents
- No private keys in logs, traces, or error messages
- All external HTTP calls over TLS
- Rate limiting on all exposed endpoints
- Validate all data received from edge devices before processing
- Use `reqwest` with timeout set (default: 10s)

## Frontend
- No sensitive data in `localStorage` (use session memory)
- CSP headers: `content-security-policy: default-src 'self'`
- CORS: restrict to known origins in production
- XSS: React prevents by default, never use `dangerouslySetInnerHTML`
- Wallet keys never leave the wallet extension (Freighter handles signing)

## Git hygiene
- `.env.local`, `config/secrets/` always in `.gitignore`
- Pre-commit hook blocks: hardcoded keys, AI traces, debug println
- Review `git diff --cached` before every push
- Commit messages: descriptive, present tense, no "fix", "update", "AI"
