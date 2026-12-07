# Stub

Tickets that can't be scalped. Stub turns event tickets into Stellar assets with the resale rules written into the ticket itself — capped at face value, checkable at the door in seconds, and revocable by the organiser if something goes wrong.

## About

Stub is an anti-scalping ticketing site for live events. The page does two things: a ticket verifier that takes a ticket ID or a Stellar address and tells door staff, in plain language, whether the ticket is valid — checking the holder, the resale price against the face-value cap, and whether it was revoked — and a live-events board with three events, their tiers, and the cap printed on every price. The rules behind the page live in a real Soroban contract, `stub-ticket-registry`: the organiser issues tickets, transfers are capped at face value, the issuer can revoke a ticket, and `verify` reports valid, above-cap, revoked, or not found. The contract is in this repo as source code; it has not been deployed, so there is no contract address yet.

<img src="frontend/assets/logo.svg" alt="Stub logo" width="200">

Built by Stub.

## What it does

- Ticket verifier: paste a ticket ID or a Stellar address and get a clear VERIFIED / NOT VERIFIED result with the ticket details, the on-chain checks that passed or failed (holder match, resale price vs face-value cap, revocation), and instructions for door staff
- Demo registry of five illustrative tickets in `frontend/js/main.js` — valid, resold-above-cap, and revoked cases — with sample IDs on the page to try, clearly labelled as a demo (real verification reads the Stellar ledger)
- Live-events board: three events (Neon Static, Harbour Lights Festival, City Derby) with General / VIP / Early Bird tiers priced in XLM/USDC and the anti-scalping cap shown per tier
- Four-step how-it-works walkthrough (issue, buy, verify at the door, resale rules), with inline SVG icons
- Real XLM and USDC Stellar Asset Contract addresses (testnet and mainnet), each linked to Stellar Expert for verification — the ticketing contract itself has no address yet because it is not deployed
- FAQ covering scalpers, lost tickets, giving a ticket to a friend, fake tickets, reselling, and what the door checks

The verifier is a demonstration: the registry is held on this page and no real transaction takes place. Event names, dates, prices and caps are illustrative.

## Layout

- `frontend/` — the website: `index.html`, `css/style.css`, `js/main.js`, `assets/logo.svg`
- `contracts/` — the Soroban TicketRegistry contract (`stub-ticket-registry`, soroban-sdk 30.0.0)
- `.env.example` — public config template; copy it to `.env` and never commit the real one
- `README.md` — this file

## Deploy

No build step, no server — the site is static, and everything a host needs is in `frontend/`:

- **GitHub Pages:** the branch picker only offers the repo root or `/docs`, so publish with the Static HTML workflow instead — Pages → Build and deployment → GitHub Actions → Static HTML — and set the workflow's upload path to `frontend/`. The site then lives at `https://silver257-web.github.io/stub/`.
- **Vercel:** import the repo at [vercel.com/new](https://vercel.com/new) and set the Root Directory to `frontend/`. No framework preset or build command needed.
- **Netlify:** set the Publish directory to `frontend/`, or drag the `frontend/` folder onto [app.netlify.com/drop](https://app.netlify.com/drop).

## Run it locally

```bash
git clone https://github.com/silver257-web/stub.git
cd stub/frontend
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

`contracts/` holds the Stub TicketRegistry contract (`stub-ticket-registry`, soroban-sdk 30.0.0): the organiser issues tickets, resale is capped at face value, only the current holder can transfer, the issuer can revoke, and `verify` reports a ticket as valid, above-cap, revoked, or not found, with the holder, face value, and last sale price — the same checks the site's verifier demonstrates.

Run the tests:

```bash
cd contracts
cargo test
stellar contract build    # WASM build (wasm32v1-none)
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
