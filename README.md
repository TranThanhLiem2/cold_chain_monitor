# cold_chain_monitor

## Project Title
cold_chain_monitor

## Project Description
`cold_chain_monitor` is a Soroban smart contract that records and audits IoT / oracle-fed
temperature readings for cold-chain shipments such as vaccines, biologics and perishable food.
Each shipment is registered with a permitted temperature envelope. Authorised inspectors push
temperature readings on-chain; if a reading falls outside the envelope the shipment is
automatically flagged and its breach counter is incremented, giving regulators, shippers and
end consumers a tamper-evident audit trail of cold-chain integrity.

## Project Vision
To become a trust-minimised, shared ledger of cold-chain integrity that any logistics partner,
pharmaceutical distributor or food retailer can plug into. By anchoring temperature evidence
on Stellar, the contract aims to make silent cold-chain failures detectable and accountable
across organisational boundaries, ultimately reducing vaccine spoilage and food waste
caused by undetected excursions.

## Key Features
- **Shipment registration** with a per-shipment temperature envelope
  (`register_shipment` with `min_temp_c` / `max_temp_c`).
- **Oracle-driven reading ingestion** from authorised inspectors / IoT gateways
  (`record_reading` requires `inspector.require_auth()`).
- **Automatic breach detection**: any reading outside the envelope flips the
  shipment to `STATUS_BREACH` and increments `breach_count`.
- **On-chain audit log**: every reading is stored individually and can be
  retrieved in order with `get_reading` for off-chain auditing.
- **Shipper-controlled closure**: only the original shipper can finalise a
  shipment via `close_shipment`, freezing the audit trail.
- **Lightweight view functions** for status checks and counts
  (`check_status`, `breach_count`, `list_readings`).

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** supply_chain dApp — see `contracts/cold_chain_monitor/src/lib.rs` for the full cold_chain_monitor business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** CDBCRNXU4TN3N5ADSTV6KDT2737XBGMZFUBP4X5CNAXW2CM2WKL2PV42
- **Explorer template:** https://stellar.expert/explorer/testnet/tx/0c420d3b4ff1c3ded9c5b0cafaeb1066ac9e557b0085b3ed7191cd3255396c93
- **Screenshot of deployed contract on Stellar Expert:**
![screenshot](https://ibb.co/JRPbD8Vf)


## Future Scope
- **Multi-sensor aggregation**: accept a batch of readings per call and store
  min / max / mean per window to reduce oracle gas costs.
- **Role-based access control** for inspectors, replacing the single-address
  `require_auth` with a registry of authorised oracle accounts.
- **NFT / receipt issuance** on successful (no-breach) closure, so a
  proof-of-integrity token can be attached to the delivered goods.
- **Off-chain indexer + dashboard** for real-time breach alerts to
  shippers and regulators.
- **Integration with Stellar Assets** to optionally escrow a refundable
  quality bond that is slashed on breach, creating an economic incentive
  for honest cold-chain handling.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `cold_chain_monitor` (supply_chain)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
