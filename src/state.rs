use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use cosmwasm_std::{Addr, Storage};
use cosmwasm_storage::{singleton, singleton_read, ReadonlySingleton, Singleton};

pub static CONFIG_KEY: &[u8] = b"config";

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct Entry {
    pub owner: Addr,
    pub vector: Vec<i32>,
    pub technique_data: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct TmpEntry {
    pub owner: Addr,
    pub vector_parts: Vec<(i32, Vec<i32>)>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct State {
    pub owner: Addr,
    pub threshold: i32,
    pub valid_entries: Vec<Entry>,
    pub temp_entries: Vec<TmpEntry>,
    pub invalid_entries: Vec<Entry>,
    pub reference_vector: Vec<i32>,
    pub global_model: Vec<i32>,
    pub nb_vectors: i64,
    pub is_active: bool,
    pub buffer_size: i64,
    pub vector_size: i64,
    pub buffer_id: i32,
    pub aggregation: i32,
    pub trim_k: i32,
    pub users: Vec<Addr>,
    pub nb_malicious: i32,
}

pub fn config(storage: &mut dyn Storage) -> Singleton<State> {
    singleton(storage, CONFIG_KEY)
}

pub fn config_read(storage: &dyn Storage) -> ReadonlySingleton<State> {
    singleton_read(storage, CONFIG_KEY)
}
