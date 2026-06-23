---
inclusion: always
name: product
description: AQUIFER product definition and purpose
---

# AQUIFER Product Definition

## What
AQUIFER is a privacy-preserving, agentic infrastructure for water quality-based Payment for Ecosystem Services (PES) on Stellar.

## Who
- Primary: Small rural producers in Brazil's Southeast (~200,000 addressable)
- Secondary: Watershed managers, environmental agencies, impact investors

## Why
Producers protect water sources but cannot access PES payments because:
- Data exposure risk (location, income, water quality)
- Complex onboarding (KYC, bank accounts, blockchain literacy)
- Intermediary costs (30-50% of PES value)
- Payment delays (quarterly, not real-time)

## How
1. IoT sensors generate ZK proofs locally (water quality without exposing data)
2. Three autonomous agents validate, pay, and monitor 24/7:
   - VADO: compliance validation
   - RIVUS: payment routing via x402
   - KARST: anomaly detection
3. Producers receive USDC via x402, cash out to PIX in <2 minutes
4. Zero friction: no KYC, no wallet setup, WhatsApp notifications only

## Business Model
- Web2 (Months 1-6): SaaS for watershed managers
- Web2.5 (Months 6-12): Hybrid payments (PIX frontend, Stellar backend)
- Web3 (Months 12-24): Tokenized water credits, marketplace, DAO

## Expansion
- Phase 1: Water (Stellar) - NOW
- Phase 2: Soil (composting, regeneration)
- Phase 3: Air (quality, emissions)
- Phase 4: Satellite (orbital data integration)

## Key Constraints
- Stellar ONLY for hackathon MVP
- Zero AI traces in code
- No hardcoded secrets
- CC BY-NC-SA 4.0 license
