#![no_std]

//! # cold_chain_monitor
//!
//! A Soroban smart contract for monitoring IoT / oracle-fed temperature
//! readings on cold-chain shipments (vaccines, food, biologics, etc.).
//!
//! Each shipment is registered with a permitted temperature envelope
//! `[min_temp_c, max_temp_c]`. Authorised inspectors (typically IoT
//! gateways or trusted oracles) push temperature readings on-chain.
//! If a reading falls outside the envelope the shipment is automatically
//! flagged and its breach counter is incremented. The originating shipper
//! can later close the shipment to freeze its audit trail.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

/// Status of a shipment.
pub const STATUS_OK: u32 = 0;
/// Status of a shipment that has had at least one out-of-envelope reading.
pub const STATUS_BREACH: u32 = 1;
/// Status of a shipment that has been finalised by its shipper.
pub const STATUS_CLOSED: u32 = 2;

/// On-chain record describing a single registered shipment.
#[contracttype]
#[derive(Clone, Debug)]
pub struct Shipment {
    /// Address that registered the shipment; only this address may close it.
    pub shipper: Address,
    /// Upper bound of the permitted temperature envelope (inclusive, deg C).
    pub max_temp_c: i32,
    /// Lower bound of the permitted temperature envelope (inclusive, deg C).
    pub min_temp_c: i32,
    /// Current status: `STATUS_OK`, `STATUS_BREACH` or `STATUS_CLOSED`.
    pub status: u32,
    /// Number of out-of-envelope readings observed so far.
    pub breach_count: u32,
    /// Total number of readings (in-envelope + out-of-envelope) recorded.
    pub reading_count: u32,
}

/// A single temperature reading attached to a shipment.
#[contracttype]
#[derive(Clone, Debug)]
pub struct Reading {
    /// Address of the inspector / oracle that submitted the reading.
    pub inspector: Address,
    /// Observed temperature in degrees Celsius.
    pub temp_c: i32,
    /// Wall-clock time the reading was produced (unix seconds, off-chain).
    pub timestamp: u64,
}

/// Composite storage keys used by the contract.
///
/// Soroban's contract storage requires that the key type be a single
/// `contracttype` value, so we wrap the (shipment_id, ...) tuple here.
#[contracttype]
pub enum DataKey {
    /// Full shipment record for a given shipment id.
    Shipment(Symbol),
    /// Individual reading at a given index for a given shipment id.
    Reading(Symbol, u32),
}

#[contract]
pub struct ColdChainMonitor;

#[contractimpl]
impl ColdChainMonitor {
    /// Register a new cold-chain shipment under the management of `shipper`.
    ///
    /// `shipment_id` is a short symbolic identifier (e.g. `"SHIP-2026-0001"`).
    /// `max_temp_c` and `min_temp_c` define the permitted temperature
    /// envelope in degrees Celsius. The shipment starts in `STATUS_OK`
    /// with zero readings and zero breaches.
    pub fn register_shipment(
        env: Env,
        shipper: Address,
        shipment_id: Symbol,
        max_temp_c: i32,
        min_temp_c: i32,
    ) {
        shipper.require_auth();

        if max_temp_c < min_temp_c {
            panic!("max_temp_c must be >= min_temp_c");
        }

        let key = DataKey::Shipment(shipment_id.clone());
        if env.storage().instance().get::<_, Shipment>(&key).is_some() {
            panic!("shipment already registered");
        }

        let shipment = Shipment {
            shipper,
            max_temp_c,
            min_temp_c,
            status: STATUS_OK,
            breach_count: 0,
            reading_count: 0,
        };
        env.storage().instance().set(&key, &shipment);
    }

    /// Record a temperature reading for `shipment_id` from `inspector`.
    ///
    /// `inspector` is typically an authorised IoT gateway or trusted oracle
    /// address. The reading is appended to the shipment's audit log; if
    /// `temp_c` is outside `[min_temp_c, max_temp_c]` the shipment is
    /// transitioned to `STATUS_BREACH` and its breach counter is bumped.
    /// Once a shipment is closed (`STATUS_CLOSED`) no further readings
    /// may be recorded.
    pub fn record_reading(
        env: Env,
        inspector: Address,
        shipment_id: Symbol,
        temp_c: i32,
        timestamp: u64,
    ) {
        inspector.require_auth();

        let key = DataKey::Shipment(shipment_id.clone());
        let mut shipment: Shipment = env
            .storage()
            .instance()
            .get(&key)
            .expect("shipment not found");

        if shipment.status == STATUS_CLOSED {
            panic!("shipment is closed");
        }

        let reading = Reading {
            inspector: inspector.clone(),
            temp_c,
            timestamp,
        };
        let reading_key = DataKey::Reading(shipment_id, shipment.reading_count);
        env.storage().instance().set(&reading_key, &reading);
        shipment.reading_count += 1;

        if temp_c > shipment.max_temp_c || temp_c < shipment.min_temp_c {
            shipment.status = STATUS_BREACH;
            shipment.breach_count += 1;
        }

        env.storage().instance().set(&key, &shipment);
    }

    /// Return the current status of `shipment_id`.
    ///
    /// `0` = within envelope (`STATUS_OK`),
    /// `1` = breach detected (`STATUS_BREACH`),
    /// `2` = closed by shipper (`STATUS_CLOSED`).
    pub fn check_status(env: Env, shipment_id: Symbol) -> u32 {
        let key = DataKey::Shipment(shipment_id);
        let shipment: Shipment = env
            .storage()
            .instance()
            .get(&key)
            .expect("shipment not found");
        shipment.status
    }

    /// Return the number of out-of-envelope readings recorded for `shipment_id`.
    pub fn breach_count(env: Env, shipment_id: Symbol) -> u32 {
        let key = DataKey::Shipment(shipment_id);
        let shipment: Shipment = env
            .storage()
            .instance()
            .get(&key)
            .expect("shipment not found");
        shipment.breach_count
    }

    /// Close `shipment_id`. Only the original `shipper` may close a shipment.
    /// After closing, the status becomes `STATUS_CLOSED` and no further
    /// readings can be appended, freezing the audit trail.
    pub fn close_shipment(env: Env, shipper: Address, shipment_id: Symbol) {
        shipper.require_auth();

        let key = DataKey::Shipment(shipment_id);
        let mut shipment: Shipment = env
            .storage()
            .instance()
            .get(&key)
            .expect("shipment not found");

        if shipment.shipper != shipper {
            panic!("only shipper can close this shipment");
        }
        if shipment.status == STATUS_CLOSED {
            panic!("shipment already closed");
        }

        shipment.status = STATUS_CLOSED;
        env.storage().instance().set(&key, &shipment);
    }

    /// Return the total number of temperature readings recorded for `shipment_id`.
    pub fn list_readings(env: Env, shipment_id: Symbol) -> u32 {
        let key = DataKey::Shipment(shipment_id);
        let shipment: Shipment = env
            .storage()
            .instance()
            .get(&key)
            .expect("shipment not found");
        shipment.reading_count
    }

    /// Return a single reading identified by `(shipment_id, index)`.
    ///
    /// Useful for off-chain auditors and block explorers that want to
    /// pull a verifiable, ordered temperature log straight from
    /// contract storage.
    pub fn get_reading(env: Env, shipment_id: Symbol, index: u32) -> Reading {
        let key = DataKey::Reading(shipment_id, index);
        env.storage()
            .instance()
            .get(&key)
            .expect("reading not found")
    }
}
