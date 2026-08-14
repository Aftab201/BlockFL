use cosmwasm_std::from_binary;
use cosmwasm_std::testing::*;
mod common;

use cosmwasm_std::Api;
use secret_contract_example::contract::{execute, query};
use secret_contract_example::msg::{CurrentEpochResponse, ExecuteMsg, QueryMsg};

#[test]
fn reset_test() {
    let users: Vec<String> = vec![
        "secreta".to_string(),
        "secretb".to_string(),
        "secretc".to_string(),
        "secretd".to_string(),
        "secrete".to_string(),
    ];
    let mut deps = common::instantiation(
        100,
        vec![0, 2, 4, 5],
        5,
        4,
        0, users.clone(),
        4,
        0
    );

    // Get Buffer Id
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCurrentEpoch {}).unwrap();
    let value: CurrentEpochResponse = from_binary(&res).unwrap();
    let buffer_id = value.buffer_id;
    deps.api
        .debug(format!("Init Buffer Id : {:?}", buffer_id).as_str());
    assert_eq!(0, buffer_id);

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    for i in 0..=4 {
        deps.api.debug(format!("i : {}", i).as_str());
        let info = common::info(&users[i]);
        let _res = execute(deps.as_mut(), mock_env(), info.clone(), exec_msg.clone()).unwrap();
    }

    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCurrentEpoch {}).unwrap();
    let value: CurrentEpochResponse = from_binary(&res).unwrap();

    deps.api
        .debug(format!("Global model : {:?}", value.global_model).as_str());
    assert_eq!(vec![0, 2, 4, 6], value.global_model);

    // Get Buffer Id
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCurrentEpoch {}).unwrap();
    let value: CurrentEpochResponse = from_binary(&res).unwrap();
    let buffer_id = value.buffer_id;
    deps.api
        .debug(format!("Ending Buffer Id : {:?}", buffer_id).as_str());
    assert_eq!(1, buffer_id);
}
