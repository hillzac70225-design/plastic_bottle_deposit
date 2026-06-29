#![no_std]

//! # plastic_bottle_deposit
//!
//! A Soroban smart contract implementing a deposit-return scheme for
//! single-use plastic bottles. Consumers pay a refundable deposit at
//! the point of purchase, an authorised redemption centre processes
//! the physical return, and the original buyer can claim the refund.
//! Deposits that are never claimed back fund a public recycling pool.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol};

// --- Status codes used in `BottleInfo::status` -------------------------

/// Deposit paid; bottle is still in circulation.
pub const STATUS_ACTIVE: u32 = 0;
/// Redemption centre has accepted the bottle back.
pub const STATUS_RETURNED: u32 = 1;
/// Buyer has already claimed the refund.
pub const STATUS_REFUNDED: u32 = 2;

// --- Storage keys (kept as plain string literals) ----------------------

const KEY_ADMIN: &str = "admin";
const KEY_RATES: &str = "rates";
const KEY_FUND: &str = "recycling_fund";

// --- Types -------------------------------------------------------------

/// On-chain record for a single bottle deposit.
#[derive(Clone)]
#[contracttype]
pub struct BottleInfo {
    /// The address that paid the deposit and is eligible for a refund.
    pub buyer: Address,
    /// Symbolic bottle category such as `"small"`, `"medium"`, `"large"`.
    pub bottle_type: Symbol,
    /// Amount paid as deposit, in the smallest token unit.
    pub deposit_amount: i128,
    /// Lifecycle status: 0 active, 1 returned, 2 refunded.
    pub status: u32,
}

// --- Contract ----------------------------------------------------------

#[contract]
pub struct PlasticBottleDeposit;

#[contractimpl]
impl PlasticBottleDeposit {
    // -----------------------------------------------------------------
    // 1. Admin setup
    // -----------------------------------------------------------------

    /// Initialise the contract by registering the admin address.
    /// Can only be called once.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&KEY_ADMIN) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&KEY_ADMIN, &admin);
        env.storage()
            .instance()
            .set(&KEY_RATES, &Map::<Symbol, i128>::new(&env));
        env.storage().instance().set(&KEY_FUND, &0_i128);
    }

    // -----------------------------------------------------------------
    // 2. set_rate
    // -----------------------------------------------------------------

    /// Admin sets (or updates) the deposit rate for a given bottle
    /// type. `bottle_type` is a short symbolic category such as
    /// `"small"`, `"medium"` or `"large"`. `deposit_amount` must be
    /// strictly positive and represents the refundable deposit in the
    /// smallest token unit.
    pub fn set_rate(
        env: Env,
        admin: Address,
        bottle_type: Symbol,
        deposit_amount: i128,
    ) {
        admin.require_auth();
        Self::assert_admin(&env, &admin);
        if deposit_amount <= 0 {
            panic!("deposit must be positive");
        }

        let mut rates: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&KEY_RATES)
            .unwrap_or_else(|| Map::new(&env));
        rates.set(bottle_type, deposit_amount);
        env.storage().instance().set(&KEY_RATES, &rates);
    }

    // -----------------------------------------------------------------
    // 3. pay_deposit
    // -----------------------------------------------------------------

    /// A buyer pays the deposit for a specific bottle, identified by
    /// the caller-supplied `bottle_id` symbol. A `BottleInfo` record
    /// is stored with status `STATUS_ACTIVE`. The amount paid is
    /// returned for the caller's convenience.
    pub fn pay_deposit(
        env: Env,
        buyer: Address,
        bottle_id: Symbol,
        bottle_type: Symbol,
    ) -> i128 {
        buyer.require_auth();

        if env.storage().instance().has(&bottle_id) {
            panic!("bottle id already in use");
        }

        let rates: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&KEY_RATES)
            .unwrap_or_else(|| Map::new(&env));
        let amount = rates
            .get(bottle_type.clone())
            .unwrap_or_else(|| panic!("unknown bottle type"));

        let info = BottleInfo {
            buyer: buyer.clone(),
            bottle_type,
            deposit_amount: amount,
            status: STATUS_ACTIVE,
        };
        env.storage().instance().set(&bottle_id, &info);
        amount
    }

    // -----------------------------------------------------------------
    // 4. return_bottle
    // -----------------------------------------------------------------

    /// A registered redemption centre (`center`) confirms that a
    /// bottle owned by `buyer` has been physically returned. Status
    /// moves from `ACTIVE` to `RETURNED` and the deposit is added to
    /// the recycling fund pool, where it remains refundable until the
    /// buyer claims.
    pub fn return_bottle(
        env: Env,
        center: Address,
        buyer: Address,
        bottle_id: Symbol,
    ) {
        center.require_auth();

        let mut info: BottleInfo = env
            .storage()
            .instance()
            .get(&bottle_id)
            .unwrap_or_else(|| panic!("unknown bottle"));
        if info.buyer != buyer {
            panic!("buyer mismatch");
        }
        if info.status != STATUS_ACTIVE {
            panic!("bottle is not active");
        }

        info.status = STATUS_RETURNED;
        env.storage().instance().set(&bottle_id, &info);

        let mut fund: i128 = env
            .storage()
            .instance()
            .get(&KEY_FUND)
            .unwrap_or(0_i128);
        fund += info.deposit_amount;
        env.storage().instance().set(&KEY_FUND, &fund);
    }

    // -----------------------------------------------------------------
    // 5. claim_refund
    // -----------------------------------------------------------------

    /// The original buyer claims back the deposit for a bottle that
    /// has already been processed by a redemption centre. Status
    /// moves from `RETURNED` to `REFUNDED` and the recycling fund is
    /// decremented. No real XLM transfer is performed in this
    /// educational contract; the function returns the amount that
    /// would be paid out.
    pub fn claim_refund(env: Env, buyer: Address, bottle_id: Symbol) -> i128 {
        buyer.require_auth();

        let mut info: BottleInfo = env
            .storage()
            .instance()
            .get(&bottle_id)
            .unwrap_or_else(|| panic!("unknown bottle"));
        if info.buyer != buyer {
            panic!("buyer mismatch");
        }
        if info.status != STATUS_RETURNED {
            panic!("bottle has not been returned");
        }

        info.status = STATUS_REFUNDED;
        env.storage().instance().set(&bottle_id, &info);

        let mut fund: i128 = env
            .storage()
            .instance()
            .get(&KEY_FUND)
            .unwrap_or(0_i128);
        fund -= info.deposit_amount;
        env.storage().instance().set(&KEY_FUND, &fund);

        info.deposit_amount
    }

    // -----------------------------------------------------------------
    // 6. get_status
    // -----------------------------------------------------------------

    /// Returns the lifecycle status of a bottle:
    /// `0 = active`, `1 = returned`, `2 = refunded`. Panics when the
    /// bottle id is unknown.
    pub fn get_status(env: Env, bottle_id: Symbol) -> u32 {
        let info: BottleInfo = env
            .storage()
            .instance()
            .get(&bottle_id)
            .unwrap_or_else(|| panic!("unknown bottle"));
        info.status
    }

    // -----------------------------------------------------------------
    // 7. is_returned (quick check)
    // -----------------------------------------------------------------

    /// Convenience helper that returns `true` as soon as the bottle
    /// has been accepted by a redemption centre (status `RETURNED` or
    /// `REFUNDED`). Unknown bottle ids return `false`.
    pub fn is_returned(env: Env, bottle_id: Symbol) -> bool {
        match env.storage().instance().get::<_, BottleInfo>(&bottle_id) {
            Some(info) => info.status >= STATUS_RETURNED,
            None => false,
        }
    }

    // -----------------------------------------------------------------
    // 8. View helpers
    // -----------------------------------------------------------------

    /// Returns the current deposit rate registered for `bottle_type`,
    /// or `0` if no rate has been set.
    pub fn get_rate(env: Env, bottle_type: Symbol) -> i128 {
        let rates: Map<Symbol, i128> = env
            .storage()
            .instance()
            .get(&KEY_RATES)
            .unwrap_or_else(|| Map::new(&env));
        rates.get(bottle_type).unwrap_or(0_i128)
    }

    /// Returns the current size of the recycling fund: the sum of
    /// deposits for bottles that have been returned by a centre but
    /// not yet claimed by the original buyer. Unclaimed balances
    /// finance public recycling initiatives.
    pub fn get_recycling_fund(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&KEY_FUND)
            .unwrap_or(0_i128)
    }

    // -----------------------------------------------------------------
    // Internal helper
    // -----------------------------------------------------------------

    fn assert_admin(env: &Env, claimed: &Address) {
        let stored: Address = env
            .storage()
            .instance()
            .get(&KEY_ADMIN)
            .unwrap_or_else(|| panic!("contract not initialized"));
        if stored != *claimed {
            panic!("caller is not the admin");
        }
    }
}
