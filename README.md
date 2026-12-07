# Stub

Event tickets as Stellar assets, with anti-scalping rules baked in: resale capped at face value, transfers only to verified buyers, and every ticket verifiable at the door against the chain.

## About

This repo is the Stub website — a bold, live-event home for ticketing on Stellar. It explains how tickets are issued as Stellar assets with transfer rules enforced on-chain, and includes an interactive ticket verifier that checks a ticket ID or Stellar address against a demo registry and tells door staff exactly what to do. A live-events section shows three events with per-tier prices in XLM/USDC and the resale cap printed on every tier.

<img src="assets/logo.svg" alt="Stub logo" width="200">

Built by Stub.

## What it does

- Interactive ticket verifier: paste a ticket ID or a Stellar address and get a clear VERIFIED / NOT VERIFIED result with the ticket details, the on-chain checks that passed or failed (holder match, resale price vs face-value cap, revocation), and instructions for door staff
- Demo registry of five illustrative tickets in `js/main.js` — valid, resold-above-cap, and revoked cases — with sample IDs on the page to try, clearly labelled as a demo (real verification reads the Stellar ledger)
- Live-events section: three events (Neon Static, Harbour Lights Festival, City Derby) with General / VIP / Early Bird tiers priced in XLM/USDC and the anti-scalping cap shown per tier
- How-it-works walkthrough in four steps (issue, buy, verify at the door, resale rules), with inline SVG icons
- Real Stellar Asset Contract addresses for XLM and USDC (testnet and mainnet), each linked to Stellar Expert for verification — the ticketing contract itself is presented as the mechanism/pattern only, with no invented address
- FAQ covering scalpers, lost tickets, giving a ticket to a friend, fake tickets, reselling, and what the door checks

The verifier is a demonstration: the registry is held on this page and no real transaction takes place. Event names, dates, prices and caps are illustrative.

## Deploy

This site is a multi-file static site — no build step, no server.

### GitHub Pages (free)

1. On GitHub, open this repo → **Settings** → **Pages**.
2. Under **Build and deployment**, set **Source** to **Deploy from a branch**.
3. Choose branch **main** and folder **/ (root)**, then **Save**.
4. After a minute or two, the site is live at `https://silver257-web.github.io/stub/`.

### Vercel (free)

Import this repo at [vercel.com/new](https://vercel.com/new) — no framework preset or build command needed. Vercel gives it a live URL automatically.

### Netlify (free)

Drag the repo folder onto [app.netlify.com/drop](https://app.netlify.com/drop), or import the repo — no build command needed.

## Run it locally

```bash
git clone https://github.com/silver257-web/stub.git
cd stub
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

`contracts/` holds the Stub TicketRegistry contract (`stub-ticket-registry`, Soroban SDK 30.0.0): the organiser issues tickets, resale is capped at face value, only the current holder can transfer, the issuer can revoke, and `verify` reports a ticket as valid, above-cap, revoked, or not found, with the holder, face value, and last sale price — the same checks the site's verifier demonstrates.

Run the tests:

```bash
cd contracts
cargo test
```

The contract is included as source only and is NOT yet deployed — there is no contract address for it anywhere in this repo.

## Environment

Copy `.env.example` to `.env` and fill in the values (network, Horizon and Soroban RPC URLs, and `CONTRACT_ID` once the contract is deployed). `.env` is gitignored and must never be committed.

## Part of the Stellar Soroban set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo
- Heirloom
- Stub (this repo)
- Stronghold
- Raincover
- Encore
- Mutual
