---
inclusion: auto
name: security
description: Security and privacy rules for AQUIFER
---

# AQUIFER Security Rules

## Smart Contracts
- All public functions validated
- Access control via require_auth
- No reentrancy (Soroban prevents by design)
- No hardcoded secrets

## ZK Circuits
- Constraint count minimized
- No under-constrained variables
- Formal verification where possible

## Agents
- No private keys in logs
- Encrypted communication (TLS)
- Rate limiting on all endpoints
- Input validation on all data

## Frontend
- No sensitive data in localStorage
- CSP headers configured
- XSS prevention
- CSRF tokens for state-changing ops

## Environment
- STELLAR_PRIVATE_KEY from env var
- SOROBAN_SECRET_KEY from env var
- API keys from env var
- .env.local never committed
