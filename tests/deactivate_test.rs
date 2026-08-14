use cosmwasm_std::from_binary;
use cosmwasm_std::testing::*;
mod common;

use cosmwasm_std::{Api, StdError};
use secret_contract_example::contract::{execute, query};
use secret_contract_example::msg::{ActiveResponse, ExecuteMsg, QueryMsg};
use secret_contract_example::transactions::CONTRACT_DEACTIVATED;
use secret_contract_example::transactions::OWNER_ONLY;

#[test]
fn deactivate_contract() {
    let mut deps = common::instantiation(
        100,
        vec![0, 2, 4, 6],
        10,
        4,
        0,
        vec![],
        4,
        0
    );

    //anyone deactivate
    let info = common::info(common::ANYONE);

    let exec_msg = ExecuteMsg::DeactivateContract {};
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(OWNER_ONLY, res.attributes[0].value);

    //Bien
    let info = common::info(common::OWNER);

    let exec_msg = ExecuteMsg::DeactivateContract {};
    let _res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();

    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetActive {}).unwrap();
    let value: ActiveResponse = from_binary(&res).unwrap();

    deps.api
        .debug(format!("Is the contract active ?  {}", value.is_active).as_str());
    assert_eq!(false, value.is_active);

    //deactivated
    let info = common::info(common::AUTHORIZED);

    let test_vector = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vector,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(CONTRACT_DEACTIVATED, res.attributes[0].value);

    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetThreshold {});

    match res {
        Err(StdError::GenericErr { .. }) => {}
        _ => panic!("Must return deactivate error"),
    }
}
