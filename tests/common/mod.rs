#![allow(dead_code)]
use cosmwasm_std::{testing::*, MessageInfo};
use cosmwasm_std::{Coin, Empty, OwnedDeps, Uint128};

use secret_contract_example::contract::instantiate;
use secret_contract_example::msg::InstantiateMsg;

pub const ANYONE: &str = "anyone";
pub const OWNER: &str = "owner";
pub const AUTHORIZED: &str = "authorized";

pub fn info(sender: &str) -> MessageInfo {
    let info = mock_info(
        sender,
        &[Coin {
            denom: "token".to_string(),
            amount: Uint128::new(2),
        }],
    );
    info
}

pub fn instantiation(
    _threshold: i32,
    _reference_vector: Vec<i32>,
    _buffer_size: i64,
    _aggregation: i32,
    _trim_k: i32,
    mut _users: Vec<String>,
    _vector_size: i64,
    _nb_malicious: i32,
) -> OwnedDeps<MockStorage, MockApi, MockQuerier, Empty> {
    let mut deps = mock_dependencies_with_balance(&[Coin {
        denom: "token".to_string(),
        amount: Uint128::new(2),
    }]);
    _users.push(AUTHORIZED.to_string());
    let info = info(OWNER);
    let init_msg = InstantiateMsg {
        threshold: _threshold,
        reference_vector: _reference_vector,
        aggregation: _aggregation,
        trim_k: _trim_k,
        users: _users,
        vector_size: _vector_size,
        buffer_size: _buffer_size,
        nb_malicious: _nb_malicious,
    };

    let _res = instantiate(deps.as_mut(), mock_env(), info, init_msg).unwrap();

    deps
}
