use cosmwasm_std::{testing::*, DepsMut};
mod common;

use cosmwasm_std::from_binary;
use secret_contract_example::contract::{execute, query};
use secret_contract_example::msg::{
    CurrentEpochResponse, ExecuteMsg, InvalidMetricsResponse, QueryMsg,
};
use secret_contract_example::transactions::{VECTOR_ADDED, VECTOR_REJECTED};

#[test]
fn norm_bounding_l2_test() {
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut deps = common::instantiation(
        100,
        vec![],
        2,
        1,
        0,
        vec!["secreta".to_string(), "secretb".to_string()],
        3,
        0,
    );

    //[7,6,5] => squared_norm = 110
    send_vector(deps.as_mut(), vec![7, 6, 5], "secreta", VECTOR_REJECTED);
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetInvalidMetrics {}).unwrap();
    let value: InvalidMetricsResponse = from_binary(&res).unwrap();
    assert_eq!(vec![110], value.invalid_metrics);

    //[7,5,5] => squared_norm = 99
    send_vector(deps.as_mut(), vec![7, 5, 5], "secretb", VECTOR_ADDED);
}

#[test]
fn norm_bounding_linf_test() {
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut deps = common::instantiation(
        10,
        vec![],
        2,
        8,
        0,
        vec!["secreta".to_string(), "secretb".to_string()],
        3,
        0,
    );

    //[7,-15,5] => norm_inf = 15
    send_vector(deps.as_mut(), vec![7, -15, 5], "secreta", VECTOR_REJECTED);
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetInvalidMetrics {}).unwrap();
    let value: InvalidMetricsResponse = from_binary(&res).unwrap();
    assert_eq!(vec![15], value.invalid_metrics);

    //[7,-6,5] => norm_inf = 7
    send_vector(deps.as_mut(), vec![7, -6, 5], "secretb", VECTOR_ADDED);
}

#[test]
fn cosine_similarity_test() {
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut deps = common::instantiation(
        0,
        vec![0, 2, 4, 6],
        10,
        2,
        0,
        vec![
            "secreta".to_string(),
            "secretb".to_string(),
            "secretc".to_string(),
        ],
        4,
        0,
    );

    send_vector(
        deps.as_mut(),
        vec![-1, -3, -5, -7],
        "secretb",
        VECTOR_REJECTED,
    );
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetInvalidMetrics {}).unwrap();
    let value: InvalidMetricsResponse = from_binary(&res).unwrap();
    assert_eq!(vec![-144], value.invalid_metrics);

    send_vector(deps.as_mut(), vec![1, 3, 5, 7], "secretc", VECTOR_ADDED);
}

#[test]
fn hamming_distance_test() {
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut deps = common::instantiation(
        5,
        vec![0, 2, 4],
        10,
        3,
        0,
        vec!["secreta".to_string(), "secretb".to_string()],
        3,
        0,
    );

    //[0,2,4] => [000, 010, 100]
    //[7,5,5] => [111, 101, 101] => 7
    send_vector(deps.as_mut(), vec![7, 5, 5], "secreta", VECTOR_REJECTED);
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetInvalidMetrics {}).unwrap();
    let value: InvalidMetricsResponse = from_binary(&res).unwrap();
    assert_eq!(vec![7], value.invalid_metrics);

    //[0,2,4] => [000, 010, 100]
    //[7,6,5] => [111, 110, 101] => 5
    send_vector(deps.as_mut(), vec![7, 6, 5], "secretb", VECTOR_ADDED);
}

#[test]
fn krum_test() {
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let users: Vec<String> = vec![
        "secreta".to_string(),
        "secretb".to_string(),
        "secretc".to_string(),
        "secretd".to_string(),
        "secrete".to_string(),
        "secretf".to_string(),
    ];
    let mut deps = common::instantiation(0, vec![], 6, 4, 0, users.clone(), 3, 1);

    let user_vectors: Vec<Vec<i32>> = vec![
        vec![1, 2, 5],
        vec![4, 3, 2],
        vec![1, 5, 8],
        vec![9, 2, 4],
        vec![2, 5, 0],
        vec![0, 2, 1],
    ];
    //see doc for proof, [2,5,0] = global
    for i in 0..users.clone().len() {
        send_vector(
            deps.as_mut(),
            user_vectors[i.clone()].clone(),
            users[i.clone()].as_str(),
            VECTOR_ADDED,
        );
        println!(
            "vector : {:?} | user : {:?}",
            user_vectors[i.clone()].clone(),
            users[i.clone()]
        );
    }

    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCurrentEpoch {}).unwrap();
    let value: CurrentEpochResponse = from_binary(&res).unwrap();
    assert_eq!(vec![2, 5, 0], value.global_model);
}

#[test]
fn trimmed_mean_test() {
    let users: Vec<String> = vec![
        "secreta".to_string(),
        "secretb".to_string(),
        "secretc".to_string(),
        "secretd".to_string(),
        "secrete".to_string(),
        "secretf".to_string(),
        "secretg".to_string(),
    ];

    let user_vectors: Vec<Vec<i32>> = vec![
        vec![1, 2, 5],
        vec![4, 3, 4],
        vec![1, 5, 8],
        vec![9, 2, 4],
        vec![2, 5, 0],
        vec![0, 2, 1],
        vec![7, 4, 3],
    ];
    
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut deps = common::instantiation(
        0,
        vec![],
        7,
        5,
        2,
        users.clone(),
        3,
        1,
    );

    for i in 0..users.clone().len() {
        send_vector(
            deps.as_mut(),
            user_vectors[i.clone()].clone(),
            users[i.clone()].as_str(),
            VECTOR_ADDED,
        );
        println!(
            "vector : {:?} | user : {:?}",
            user_vectors[i.clone()].clone(),
            users[i.clone()]
        );
    }   
    
    //see doc for proof, [2,3,3] = global
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCurrentEpoch {}).unwrap();
    let value: CurrentEpochResponse = from_binary(&res).unwrap();
    assert_eq!(vec![2, 3, 4], value.global_model);
}

#[test]
fn trimmed_median_test() {
    let users: Vec<String> = vec![
        "secreta".to_string(),
        "secretb".to_string(),
        "secretc".to_string(),
        "secretd".to_string(),
        "secrete".to_string(),
        "secretf".to_string()
    ];

    let user_vectors: Vec<Vec<i32>> = vec![
        vec![1, 2, 5],
        vec![4, 3, 2],
        vec![1, 5, 8],
        vec![9, 2, 4],
        vec![2, 5, 0],
        vec![0, 2, 1]
    ];
    
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut deps = common::instantiation(
        0,
        vec![],
        6,
        6,
        2,
        users.clone(),
        3,
        1,
    );

    for i in 0..users.clone().len() {
        send_vector(
            deps.as_mut(),
            user_vectors[i.clone()].clone(),
            users[i.clone()].as_str(),
            VECTOR_ADDED,
        );
        println!(
            "vector : {:?} | user : {:?}",
            user_vectors[i.clone()].clone(),
            users[i.clone()]
        );
    }   
    
    //see doc for proof, [2,3,3] = global
    let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCurrentEpoch {}).unwrap();
    let value: CurrentEpochResponse = from_binary(&res).unwrap();
    assert_eq!(vec![2, 3, 3], value.global_model);
}
/*
#[test]
fn combined_cosine_hamming_test() {
    //threshold, _reference_vector, _buffer_size, _aggregation, _trim_k, _users, _vector_size
    let mut _deps = common::instantiation( 100,  vec![0, 2, 4, 5],  10, 7, 0, vec!["secreta".to_string(), "secretb".to_string()], 4, 0);
    todo!();
}*/

fn send_vector(deps: DepsMut, vector: Vec<i32>, sender: &str, expected_result: &str) {
    let info = common::info(sender);

    let exec_msg = ExecuteMsg::SendVector {
        buffer_id: 0,
        segment: 0,
        vector: vector,
    };
    let res = execute(deps, mock_env(), info.clone(), exec_msg).unwrap();
    assert_eq!(expected_result, res.attributes[0].value);
}
