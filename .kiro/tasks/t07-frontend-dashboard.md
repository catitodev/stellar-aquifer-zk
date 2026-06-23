# Task: Frontend Dashboard

## Objective
Implement React dashboard for watershed managers and compliance monitoring.

## Files
- `crates/aquifer-app/src/` (full structure)
- `crates/aquifer-app/tsconfig.json`
- `crates/aquifer-app/vite.config.ts`
- `crates/aquifer-app/tailwind.config.js`

## Requirements
- Freighter wallet connection via @stellar/freighter-api
- Real-time water quality charts (turbidez, pH, temperatura, OD)
- Compliance status per producer (no raw data exposed)
- Payment history with x402 transaction details
- Agent health panel (VADO, RIVUS, KARST status + metrics)
- Mobile responsive (Tailwind sm/md/lg breakpoints)
- Dark/light mode toggle
- Offline cache with sync-on-reconnect

## Acceptance Criteria
- [ ] Freighter connect/disconnect works
- [ ] Charts render real-time data
- [ ] Responsive on mobile (320px+)
- [ ] Dark/light mode persists in localStorage
- [ ] TypeScript compiles without errors (`tsc --noEmit`)
- [ ] `vite build` succeeds

## Stack
- React 18 + Vite 5 + TypeScript 5.5
- Tailwind CSS 3.4
- @stellar/freighter-api 3.0
- recharts (charts)
- react-router-dom (routing)
