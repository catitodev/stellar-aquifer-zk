# Task: x402 Facilitator Server

## Objective
Implement per-request micropayment server for water quality readings.

## Files
- `crates/aquifer-x402/src/lib.rs`
- `crates/aquifer-x402/src/error.rs`
- `crates/aquifer-x402/src/facilitator.rs`
- `crates/aquifer-x402/src/mpp.rs`
- `crates/aquifer-x402/src/server.rs`

## Requirements
- Accept x402 payment headers (X-Payment)
- Verify USDC payment on Stellar testnet
- Return HTTP 402 with payment details if missing/invalid
- MPP session batching (configurable batch size + timeout)
- Rate limiting: 100 req/min per IP
- CORS: configurable origin whitelist

## Acceptance Criteria
- [ ] Server starts and responds on configured port
- [ ] Returns 402 with correct payload for unauthenticated requests
- [ ] Returns 200 for valid payment headers
- [ ] MPP sessions batch correctly
- [ ] Integration tests cover both 402 and 200 flows

## Skills
- `/skill x402-payments`
