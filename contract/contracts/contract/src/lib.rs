#![no_std]

use soroban_sdk::{
    contract, contractimpl, symbol_short,
    Address, Env, Map
};

#[contract]
pub struct RatingContract;

#[contractimpl]
impl RatingContract {

    // ⭐ Rate item
    pub fn rate(env: Env, user: Address, item_id: u32, score: i32) {
        user.require_auth();

        if score < 1 || score > 5 {
            panic!("Score must be between 1 and 5");
        }

        let key_total = symbol_short!("TOTAL");
        let key_count = symbol_short!("COUNT");

        let mut totals: Map<u32, i32> =
            env.storage().instance().get(&key_total).unwrap_or(Map::new(&env));

        let mut counts: Map<u32, i32> =
            env.storage().instance().get(&key_count).unwrap_or(Map::new(&env));

        let current_total = totals.get(item_id).unwrap_or(0);
        let current_count = counts.get(item_id).unwrap_or(0);

        totals.set(item_id, current_total + score);
        counts.set(item_id, current_count + 1);

        env.storage().instance().set(&key_total, &totals);
        env.storage().instance().set(&key_count, &counts);
    }

    // 📊 Get average rating
    pub fn get_average(env: Env, item_id: u32) -> i32 {
        let key_total = symbol_short!("TOTAL");
        let key_count = symbol_short!("COUNT");

        let totals: Map<u32, i32> =
            env.storage().instance().get(&key_total).unwrap_or(Map::new(&env));

        let counts: Map<u32, i32> =
            env.storage().instance().get(&key_count).unwrap_or(Map::new(&env));

        let total = totals.get(item_id).unwrap_or(0);
        let count = counts.get(item_id).unwrap_or(0);

        if count == 0 {
            return 0;
        }

        total / count
    }

    // 📈 Get total ratings
    pub fn get_total_score(env: Env, item_id: u32) -> i32 {
        let key_total = symbol_short!("TOTAL");

        let totals: Map<u32, i32> =
            env.storage().instance().get(&key_total).unwrap_or(Map::new(&env));

        totals.get(item_id).unwrap_or(0)
    }
}

stellar contract invoke \
  --id CCWXOPZGKXYUMOX3GTJ3OH4DLMJ2P6CYJKC6MORGBFLYF54ZDKVINFTT \
  --source student \
  --network testnet \
  -- \
  rate \
  --user student \
  --item_id 1 \
  --score 5