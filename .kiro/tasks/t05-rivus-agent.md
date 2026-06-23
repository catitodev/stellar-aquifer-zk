# Task: RIVUS — Payment Router Agent

## Objective
Implement agent that routes USDC micropayments via x402 to producers.

## Files
- `crates/aquifer-agent/src/rivus/main.rs`

## Requirements
- Receive PaymentTrigger from VADO via tokio channel
- Manage MPP sessions per producer
- Build and submit x402 payment transactions to Stellar
- Send webhook notification on payment confirmed
- Persist payment queue across restarts
- Processing latency < 2s per payment

## Acceptance Criteria
- [ ] Payments processed within 2s of trigger
- [ ] MPP batching reduces on-chain transactions
- [ ] Webhook notifications sent with correct payload
- [ ] Payment records persisted
- [ ] Unit tests with mock Stellar and mock webhook

## Dependencies
- Task t03 (x402 facilitator)
- Shared module
