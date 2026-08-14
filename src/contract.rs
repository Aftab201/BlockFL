#![allow(warnings)]
#![allow(unused)]

use cosmwasm_std::{
    entry_point, to_binary, Api, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdError,
    StdResult, Timestamp,
};

use crate::msg::{
    ActiveResponse, AggregationMethodResponse, CurrentEpochResponse, ExecuteMsg, InstantiateMsg,
    InvalidMetricsResponse, QueryMsg, ThresholdResponse, TrimKResponse, VectorSizeResponse,
};
use crate::state::{config, config_read, Entry, State};

use crate::queries::{
    query_aggregation_method, query_buffer_size, query_current_epoch, query_invalid_metrics,
    query_is_active, query_threshold, query_trim_k, query_user_list, query_vector_size,
};
use crate::techniques::{
    combined_cosine_hamming, cosine_similarity, hamming_distance, krum, norm_bounding_L2,
    norm_bounding_Linf, Methods,
};
use crate::transactions::{
    try_add_user, try_deactivate_contract, try_revoke_user, try_send_vector, try_set_buffer_size,
};

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response> {
    if i64::from(2 * msg.trim_k) >= msg.vector_size && msg.trim_k < msg.nb_malicious && msg.aggregation == Methods::Trimmed_Mean.value(){
        return Ok(Response::new().add_attribute(
            "status",
            "trim_k should be less than half the vector size",
        ));
    }
    println!("{}", msg.buffer_size - i64::from( msg.nb_malicious + 2 ));
    if i64::from( msg.nb_malicious + 2 ) >= msg.buffer_size && msg.aggregation == Methods::Krum.value(){
        return Ok(Response::new().add_attribute(
            "status",
            "nb_malicious + 2 should be less than the buffer size",
        ));
    }

    if msg.aggregation == 2 && (msg.threshold != 0) {
        return Ok(Response::new().add_attribute(
            "status",
            "The threshold t should be 0 with cosine similarity agregation method",
        ));
    }

    if msg.buffer_size * 2 < msg.users.len().try_into().unwrap() {
        return Ok(Response::new().add_attribute(
            "status",
            "Buffer size should be bigger that 50% of number of users",
        ));
    }

    if (msg.vector_size as usize) != msg.reference_vector.len() && msg.reference_vector.len() != 0 {
        return Ok(Response::new().add_attribute(
            "status",
            "The length of the reference vector should be zero or equal to vector size",
        ));
    }

    let mut users = vec![];

    for addressStr in msg.users {
        let address = deps.api.addr_validate(&addressStr)?;
        users.push(address);
    }

    let state = State {
        owner: info.sender.clone(),
        threshold: msg.threshold,
        valid_entries: vec![],
        invalid_entries: vec![],
        temp_entries: vec![],
        reference_vector: msg.reference_vector.clone(),
        nb_vectors: 0,
        is_active: true,
        buffer_size: msg.buffer_size,
        vector_size: msg.vector_size,
        buffer_id: 0,
        aggregation: msg.aggregation,
        trim_k: msg.trim_k,
        users: users,
        nb_malicious: msg.nb_malicious,
        global_model: msg.reference_vector.clone(),
    };

    deps.api
        .debug(format!("Contract was initialized by {}", info.sender).as_str());
    config(deps.storage).save(&state)?;

    Ok(Response::default())
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response> {
    match msg {
        ExecuteMsg::SendVector {
            buffer_id,
            segment,
            vector,
        } => try_send_vector(deps, info, buffer_id, segment, vector),
        ExecuteMsg::DeactivateContract {} => try_deactivate_contract(deps, info),
        ExecuteMsg::AddUser { address } => try_add_user(deps, info, address),
        ExecuteMsg::RevokeUser { address } => try_revoke_user(deps, info, address),
        ExecuteMsg::SetBufferSize { size } => try_set_buffer_size(deps, info, size),
    }
}
#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        // QueryMsg::GetOwnVectors {} => to_binary(&query_own_vectors(deps)?),
        QueryMsg::GetCurrentEpoch {} => to_binary(&query_current_epoch(deps)?),
        QueryMsg::GetThreshold {} => to_binary(&query_threshold(deps)?),
        QueryMsg::GetActive {} => to_binary(&query_is_active(deps)?),
        QueryMsg::GetTrimK {} => to_binary(&query_trim_k(deps)?),
        QueryMsg::GetAggregationMethod {} => to_binary(&query_aggregation_method(deps)?),
        QueryMsg::GetInvalidMetrics {} => to_binary(&query_invalid_metrics(deps)?),
        QueryMsg::GetUserList {} => to_binary(&query_user_list(deps)?),
        QueryMsg::GetVectorSize {} => to_binary(&query_vector_size(deps)?),
        QueryMsg::GetBufferSize {} => to_binary(&query_buffer_size(deps)?),
    }
}
