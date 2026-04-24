#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, String};

#[contract]
pub struct LicenseManager;

#[contractimpl]
impl LicenseManager {
    /// Initialize the contract
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
        env.storage().instance().set(&"admin", &admin);
    }

    /// Admin creates a license type
    pub fn create_license(env: Env, admin: Address, license_id: u64, software_name: String, price: u64, duration_days: u64) {
        admin.require_auth();

        let stored_admin: Address = env.storage().instance().get(&"admin").unwrap();
        if admin != stored_admin {
            panic!("Not the admin");
        }

        let mut licenses: Map<u64, (String, u64, u64)> = env
            .storage()
            .instance()
            .get(&"licenses")
            .unwrap_or(Map::new(&env));

        if licenses.contains_key(license_id) {
            panic!("License type already exists");
        }

        licenses.set(license_id, (software_name, price, duration_days));
        env.storage().instance().set(&"licenses", &licenses);
    }

    /// User purchases a license
    pub fn purchase_license(env: Env, license_id: u64, user: Address, expiration: u64) {
        user.require_auth();

        let licenses: Map<u64, (String, u64, u64)> = env
            .storage()
            .instance()
            .get(&"licenses")
            .unwrap_or(Map::new(&env));

        if !licenses.contains_key(license_id) {
            panic!("License type does not exist");
        }

        let mut user_licenses: Map<(u64, Address), u64> = env
            .storage()
            .instance()
            .get(&"user_licenses")
            .unwrap_or(Map::new(&env));

        user_licenses.set((license_id, user), expiration);
        env.storage().instance().set(&"user_licenses", &user_licenses);
    }

    /// User verifies a license
    pub fn verify_license(env: Env, license_id: u64, user: Address) -> bool {
        let user_licenses: Map<(u64, Address), u64> = env
            .storage()
            .instance()
            .get(&"user_licenses")
            .unwrap_or(Map::new(&env));

        match user_licenses.get((license_id, user.clone())) {
            Some(expiration) => {
                // Check if current time (ledger timestamp) is before expiration
                let current_time: u64 = env.ledger().timestamp();
                current_time < expiration
            }
            None => false,
        }
    }

    /// Get license details
    pub fn get_license(env: Env, license_id: u64) -> (String, u64, u64) {
        let licenses: Map<u64, (String, u64, u64)> = env
            .storage()
            .instance()
            .get(&"licenses")
            .unwrap_or(Map::new(&env));

        licenses.get(license_id).unwrap_or_else(|| {
            panic!("License type does not exist")
        })
    }

    /// Get user license expiration
    pub fn get_user_license(env: Env, license_id: u64, user: Address) -> u64 {
        let user_licenses: Map<(u64, Address), u64> = env
            .storage()
            .instance()
            .get(&"user_licenses")
            .unwrap_or(Map::new(&env));

        user_licenses.get((license_id, user)).unwrap_or(0)
    }
}
