# plastic_bottle_deposit

## Project Title

plastic_bottle_deposit — a Soroban smart contract for a transparent,
on-chain plastic-bottle deposit-return scheme.

## Project Description

Single-use plastic bottles are everywhere, and most of them are never
recycled. Traditional deposit-return systems work in theory, but they
rely on centralised ledgers, opaque operators and slow reconciliation,
which makes it hard for consumers, retailers, redemption centres and
regulators to trust the numbers.

`plastic_bottle_deposit` is a small Soroban smart contract that
implements the core of such a scheme entirely on-chain. A consumer
pays a refundable deposit when buying a bottle; an authorised
redemption centre confirms the physical return; the original buyer
claims the refund. Any deposit that is never claimed back remains in a
public "recycling fund" pool, where the balance can be inspected by
anyone. No real XLM transfer is performed in this educational
contract — the focus is on the lifecycle logic and on-chain
accounting, not on payment-rail integration.

## Project Vision

A world where every plastic bottle carries a transparent,
self-enforcing deposit. By moving the deposit ledger onto a public
blockchain we want to:

- give consumers indisputable proof that their deposit is held for
  them and can be redeemed at any authorised centre,
- give redemption centres an auditable, tamper-proof record of
  returns processed,
- give municipalities and NGOs a real-time view of the recycling
  fund, and
- let regulators verify the entire flow without asking for
  spreadsheets.

The long-term goal is for this contract to act as the trust anchor
that consumer-goods brands, retailers and cities can build their real
deposit-return programs on, fully on Stellar.

## Key Features

- `initialize` — registers the contract admin (one-time setup).
- `set_rate` — admin sets or updates the deposit amount per bottle
  type (`small`, `medium`, `large`, …).
- `pay_deposit` — a buyer locks a deposit for a specific bottle id
  and bottle type, creating an on-chain `BottleInfo` record.
- `return_bottle` — a registered redemption centre marks a bottle as
  physically returned and moves the deposit into the recycling fund
  pool.
- `claim_refund` — the original buyer reclaims the deposit once the
  bottle has been returned; the recycling fund balance is adjusted
  accordingly.
- `get_status` — returns the lifecycle status of a bottle:
  `0 = active`, `1 = returned`, `2 = refunded`.
- `is_returned` — a lightweight `bool` helper that says whether a
  bottle has been accepted by a centre (either returned or already
  refunded).
- `get_rate` / `get_recycling_fund` — read-only views for the current
  deposit rate per type and the live size of the recycling fund.

Every state-changing function calls `require_auth()` on the relevant
party (admin, buyer or centre), so a wallet signature is always
required to mutate state.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** environment dApp — see `contracts/plastic_bottle_deposit/src/lib.rs` for the full plastic_bottle_deposit business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CAKMI23OWZYBJJEVO4KLF5M7LCIMQB5E66UT6KRNXH2A4I2XJB4QNDHW`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/70dd2e094e94732101d841fea969ea810cd6e25aad19c7ab0cb86ca7c2bd063f`

## Future Scope

- **Real payment rail.** Replace the in-contract accounting with a
  SAC/SEP-41 token transfer so that deposits and refunds are real
  on-chain payments.
- **Multi-centre registry.** Maintain a list of authorised
  redemption centres, managed by the admin, and check membership
  inside `return_bottle`.
- **Per-bottle barcodes / QR codes.** Hash the off-chain barcode into
  the `bottle_id` symbol so that a physical scan and the on-chain
  record always match.
- **Time-locked recycling fund.** Automatically release unclaimed
  deposits from the recycling fund to a designated recycling DAO
  after a configurable deadline, with an on-chain vote.
- **Full test suite.** Unit tests for happy paths and adversarial
  cases (double-claim, wrong buyer, unknown type, …) using the
  Soroban testutils harness.
- **Frontend dApp.** A small Freighter-connected UI that walks a
  user through "pay deposit → return → claim refund" and shows live
  status.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `plastic_bottle_deposit` (environment)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
