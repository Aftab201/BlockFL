use cosmwasm_std::testing::*;
mod common;

use cosmwasm_std::Api;
use secret_contract_example::contract::execute;
use secret_contract_example::msg::ExecuteMsg;
use secret_contract_example::transactions::VECTOR_ALREADY_SENT;
use secret_contract_example::transactions::WRONG_BUFFER_ID;
use secret_contract_example::transactions::{UNKNOWN_USER, USER_ADDED, USER_REVOKED};
use secret_contract_example::transactions::{
    VECTOR_ADDED, VECTOR_PARTIALLY_ADDED, VECTOR_TOO_LARGE,
};

use crate::common::OWNER;

#[test]
fn unkown_user_test() {
    let mut deps = common::instantiation(
        0,
        vec![],
        3,
        4,
        0,
        vec!["secreta".to_string(), "secretb".to_string(), "secretc".to_string()],
        4,
        0,
    );

    let info = common::info("secreta");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);

    let info = common::info("secretd"); // unknown user

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(UNKNOWN_USER, res.attributes[0].value);

    let info = common::info(OWNER);

    let exec_msg = ExecuteMsg::AddUser {
        address: "secretd".to_string(),
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(USER_ADDED, res.attributes[0].value);

    let info = common::info("secretd"); // now known user

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);

    let info = common::info(OWNER);

    let exec_msg = ExecuteMsg::RevokeUser {
        address: "secretc".to_string(),
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(USER_REVOKED, res.attributes[0].value);

    let info = common::info("secretc"); // now unknown user

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 1,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(UNKNOWN_USER, res.attributes[0].value);
}

#[test]
fn buffer_id_test() {
    let mut deps = common::instantiation(
        0,
        vec![],
        3,
        4,
        0,
        vec!["secreta".to_string(), "secretb".to_string(), "secretc".to_string()],
        4,
        0,
    );
    let info = common::info("secreta");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);

    let info = common::info("secretb");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 1,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(WRONG_BUFFER_ID, res.attributes[0].value);
}

#[test]
fn send_several_vectors_test() {
    let mut deps = common::instantiation(
        100,
        vec![0, 2, 4, 5],
        3,
        4,
        0,
        vec!["secreta".to_string(), "secretb".to_string(), "secretc".to_string()],
        4,
        0,
    );

    let info = common::info("secreta");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);

    let info = common::info("secreta");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ALREADY_SENT, res.attributes[0].value);

    let info = common::info("secretb");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);

    let info = common::info("secretc");
    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);
    
    //RESET

    let info = common::info("secreta");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 1,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);
}

#[test]
fn send_split_vector_test() {
    let mut deps = common::instantiation(
        0,
        vec![],
        3,
        4,
        0,
        vec!["secreta".to_string(), "secretb".to_string(), "secretc".to_string()],
        4,
        0,
    );
    let info = common::info("secreta");

    let test_vec = vec![0, 2];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_PARTIALLY_ADDED, res.attributes[0].value);

    let info = common::info("secreta");

    let test_vec = vec![4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 1,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);

    let info = common::info("secretb");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);
}

#[test]
fn send_too_large_vector_test() {
    let mut deps = common::instantiation(
        0,
        vec![],
        3,
        4,
        0,
        vec!["secreta".to_string(), "secretb".to_string(), "secretc".to_string()],
        4,
        0,
    );
    let info = common::info("secreta");

    let test_vec = vec![0, 2];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_PARTIALLY_ADDED, res.attributes[0].value);

    let info = common::info("secreta");

    let test_vec = vec![4, 6, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 1,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_TOO_LARGE, res.attributes[0].value);

    let info = common::info("secreta");

    let test_vec = vec![0, 2, 4, 6];
    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: test_vec,
    };
    let res = execute(deps.as_mut(), mock_env(), info, exec_msg).unwrap();
    deps.api
        .debug(format!("{:?}", res.attributes[0].value).as_str());
    assert_eq!(VECTOR_ADDED, res.attributes[0].value);
}
