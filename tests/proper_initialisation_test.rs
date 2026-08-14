use cosmwasm_std::from_binary;
use cosmwasm_std::testing::*;
mod common;

use cosmwasm_std::Api;
use secret_contract_example::contract::{instantiate, query};
use secret_contract_example::msg::{InstantiateMsg, QueryMsg, ThresholdResponse};

#[test]
fn proper_initialization() {
    let mut deps = mock_dependencies();

    let info = common::info(common::OWNER);

    let init_msg = InstantiateMsg {
        threshold: 100,
        reference_vector: vec![0, 2, 4, 6],
        aggregation: 4,
        trim_k: 0,
        users: vec!["secreta".to_string(), "secretb".to_string(), "secretc".to_string()],
        nb_malicious: 0,
        vector_size: 4,
        buffer_size: 3,
    };

    // we can just call .unwrap() to assert this was a success
    let res = instantiate(deps.as_mut(), mock_env(), info, init_msg).unwrap();

    assert_eq!(0, res.messages.len());

    // it worked, let's query the state
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetThreshold {}).unwrap();
    let value: ThresholdResponse = from_binary(&res).unwrap();
    deps.api
        .debug(format!("threshold : {}", value.threshold).as_str());
    assert_eq!(100, value.threshold);
}
