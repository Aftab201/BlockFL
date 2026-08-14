use cosmwasm_std::{DepsMut, MessageInfo, Response, StdError, StdResult};

use crate::state::{config, Entry, TmpEntry};
use crate::techniques::Methods;

pub static METHODS_WITHOUT_REF_NEEDED: [Methods; 5] = [Methods::Norm_Bounding_L2, Methods::Norm_Bounding_Linf, Methods::Krum, Methods::Trimmed_Mean, Methods::Median];
pub static METHODS_UPDATE_THRESHOLD: [Methods; 2] = [Methods::Norm_Bounding_L2, Methods::Norm_Bounding_Linf];
pub static METHODS_GREATER_THAN_THRESHOLD: [Methods; 1] = [Methods::Cosine_Similarity];
pub static METHODS_CHECK_WHEN_FULL: [Methods; 3] = [Methods::Krum, Methods::Trimmed_Mean, Methods::Median];
pub const VECTOR_ADDED: &str = "Vector Added";
pub const VECTOR_PARTIALLY_ADDED: &str = "Vector Partially Added";
pub const VECTOR_REJECTED: &str = "Vector Rejected";
pub const VECTOR_TOO_LARGE: &str = "Total vector length too high, your vector has been reset";
pub const UNKNOWN_USER: &str = "Unknown User";
pub const VECTOR_ALREADY_SENT: &str = "You've already sent a vector";
pub const DUPLICATE_SEGMENT_NUMBER: &str = "You've already sent a vector with this segment";
pub const USER_ADDED: &str = "User added";
pub const USER_REVOKED: &str = "User revoked";
pub const WRONG_BUFFER_ID: &str = "Wrong buffer ID";
pub const VECTOR_SIZE_SET: &str = "The vector size has been set";
pub const CONTRACT_DEACTIVATED: &str = "The contract is deactivated";
pub const CONTRACT_NOW_DEACTIVATED: &str = "The contract is now deactivated";
pub const OWNER_ONLY: &str = "Only the owner of the contract can execute this transaction";
pub const ALREADY_EXISTING_USER: &str = "This user already exists";
pub const BUFFER_SET: &str = "Buffer set";
pub const WRONG_BUFFER_SIZE: &str = "The size of the buffer should be greater than the number of users divided by two";

pub fn try_send_vector(
    deps: DepsMut,
    info: MessageInfo,
    buffer_id: i32,
    segment: i32,
    vector: Vec<i32>,
) -> StdResult<Response> {
    let sender_address = info.sender.clone();
    let state = config(deps.storage).load()?;
    let mut status: &str = "";

    let mut valid_user: bool = false;

    if !state.is_active {
        return Ok(generate_response(CONTRACT_DEACTIVATED));
    }

    for user in state.users {
        if sender_address == user {
            valid_user = true;
            break;
        }
    }
    if !valid_user {
        return Ok(generate_response(UNKNOWN_USER));
    }
    for entry in state.valid_entries.clone() {
        if sender_address == entry.owner {
            return Ok(generate_response(VECTOR_ALREADY_SENT));
        }
    }
    for entry in state.invalid_entries.clone() {
        if sender_address == entry.owner {
            return Ok(generate_response(VECTOR_ALREADY_SENT));
        }
    }

    if buffer_id != state.buffer_id {
        return Ok(generate_response(WRONG_BUFFER_ID));
    }

    let mut index: usize = 0;
    for tmp_entry in state.temp_entries.clone() {
        if tmp_entry.owner == sender_address {
            break;
        }
        index += 1;
    }

    config(deps.storage).update(|mut state| -> Result<_, StdError> {
        if index < state.temp_entries.len() {
            // Entry found
            for part in state.temp_entries[index].clone().vector_parts {
                if part.0 == segment {
                    status = DUPLICATE_SEGMENT_NUMBER;
                    return Ok(state);
                }
            }

            if let Some(tmp_entry) = state.temp_entries.get_mut(index) {
                tmp_entry.vector_parts.push((segment, vector));
            }
        } else {
            // Entry creation needed
            let mut tmp_entry = TmpEntry {
                owner: sender_address.clone(),
                vector_parts: vec![],
            };
            tmp_entry.vector_parts.push((segment, vector));
            state.temp_entries.push(tmp_entry);
        }

        let total_len = tmp_entry_total_vector_len(state.temp_entries[index].clone());

        if total_len == (state.vector_size as usize) {
            let mut entry = Entry {
                owner: sender_address.clone(),
                vector: order_vectors(state.temp_entries[index].clone()),
                technique_data: 0,
            };
            state.temp_entries.remove(index);

            let check_when_full = METHODS_CHECK_WHEN_FULL.contains(&state.aggregation.into());
            if !check_when_full {
                let technique_method = Methods::get_method_fn(state.aggregation.into());
                let technique_data: i32 = technique_method(
                    deps.api,
                    entry.vector.clone(),
                    state.reference_vector.clone(),
                    state.trim_k,
                );
                entry.technique_data = technique_data;

                let gt = METHODS_GREATER_THAN_THRESHOLD.contains(&state.aggregation.into());
                if (gt && technique_data >= state.threshold)
                    || (!gt && technique_data <= state.threshold)
                {
                    state.valid_entries.push(entry);
                    state.nb_vectors += 1;
                    status = VECTOR_ADDED;
                } else {
                    state.invalid_entries.push(entry);
                    status = VECTOR_REJECTED;
                }
            } else {
                state.valid_entries.push(entry);
                state.nb_vectors += 1;
                status = VECTOR_ADDED;
            }
        } else if total_len > (state.vector_size as usize) {
            status = VECTOR_TOO_LARGE;
            state.temp_entries.remove(index);
        } else {
            status = VECTOR_PARTIALLY_ADDED;
        }

        Ok(state)
    })?;

    //RESET
    config(deps.storage).update(|mut state| -> Result<_, StdError> {           
        if state.nb_vectors == state.buffer_size {
            let check_when_full = METHODS_CHECK_WHEN_FULL.contains(&state.aggregation.into());
            if !check_when_full {
                let mean = compute_mean(state.valid_entries.clone(), state.aggregation);
                state.reference_vector = mean.clone();
                state.global_model = mean.clone();
                if METHODS_UPDATE_THRESHOLD.contains(&state.aggregation.into()) {
                    state.threshold = Methods::update_threshold(state.reference_vector.clone(), state.valid_entries.clone());
                }
            } else {
                let technique_global_computation =
                    Methods::get_global_computation(state.aggregation.into());
                state.global_model = technique_global_computation(
                    deps.api,
                    state.valid_entries.clone(),
                    state.nb_malicious,
                    state.trim_k,
                );
            }
            state.nb_vectors = 0;
            state.valid_entries = vec![];
            state.invalid_entries = vec![];
            state.temp_entries = vec![];
            state.buffer_id += 1;
        }
        Ok(state)
    })?;

    /*deps.api
        .debug(format!("Valid vectors : {:?}", state.buffer_id).as_str());*/

    Ok(generate_response(status))
}

fn compute_mean(entries: Vec<Entry>, aggregation: i32) -> Vec<i32> {
    let mut mean: Vec<i32> = vec![0; entries[0].vector.len()];
    let mut num_vector: i32 = 0;
    //Check if weighted_mean (hamming distance, cosine similarity)
    if aggregation == 2 || aggregation == 3 {
        for entry in entries.clone() {
            for _j in 0..entry.technique_data {
                for (i, &value) in entry.vector.iter().enumerate() {
                    mean[i] += value * 10 + 5;
                }
                num_vector += 1;
            }
        }
    } else {
        for entry in entries.clone() {
            for (i, &value) in entry.vector.iter().enumerate() {
                mean[i] += value * 10 + 5;
            }
        }
        num_vector = entries.clone().len() as i32;
    }
    if num_vector == 0 {
        return mean;
    }
    mean.iter_mut().for_each(|x| *x = (*x / num_vector) / 10);
    mean
}

pub fn try_deactivate_contract(deps: DepsMut, info: MessageInfo) -> StdResult<Response> {
    let sender_address = info.sender.clone();
    let mut log: &str = CONTRACT_NOW_DEACTIVATED;
    config(deps.storage).update(|mut state| -> Result<_, StdError> {
        if state.is_active != true {
            log = CONTRACT_DEACTIVATED;
            return Ok(state);
        }
        if sender_address != state.owner {
            log = OWNER_ONLY;
            return Ok(state);
        }
        state.is_active = false;
        Ok(state)
    })?;

    Ok(generate_response(log))
}

pub fn try_add_user(
    deps: DepsMut,
    info: MessageInfo,
    address_string: String,
) -> StdResult<Response> {
    let sender_address = info.sender.clone();
    let mut log: &str = USER_ADDED;
    config(deps.storage).update(|mut state| -> Result<_, StdError> {
        if !state.is_active {
            log = CONTRACT_DEACTIVATED;
            return Ok(state);
        }
        if sender_address != state.owner {
            log = OWNER_ONLY;
            return Ok(state);
        }

        let address = deps.api.addr_validate(&address_string)?;

        for user in state.users.clone() {
            if user == address {
                log = ALREADY_EXISTING_USER;
                return Ok(state);
            }
        }

        state.users.push(address);

        if state.buffer_size * 2 < state.users.len().try_into().unwrap() {
            state.buffer_size += 1;
        }

        Ok(state)
    })?;

    Ok(generate_response(log))
}

pub fn try_revoke_user(
    deps: DepsMut,
    info: MessageInfo,
    address_string: String,
) -> StdResult<Response> {
    let sender_address = info.sender.clone();
    let mut log: &str = USER_REVOKED;
    config(deps.storage).update(|mut state| -> Result<_, StdError> {
        if !state.is_active {
            log = CONTRACT_DEACTIVATED;
            return Ok(state);
        }
        if sender_address != state.owner {
            log = OWNER_ONLY;
            return Ok(state);
        }

        let address = deps.api.addr_validate(&address_string)?;

        let mut index = 0;
        for i in 0..state.users.len() {
            if state.users[i] == address {
                index = i + 1;
                break;
            }
        }
        if index == 0 {
            log = UNKNOWN_USER;
            return Ok(state);
        }
        state.users.remove(index - 1);

        Ok(state)
    })?;

    Ok(generate_response(log))
}

pub fn try_set_buffer_size(
    deps: DepsMut,
    info: MessageInfo,
    buffer_size: i64,
) -> StdResult<Response> {
    let sender_address = info.sender.clone();
    let mut log: &str = WRONG_BUFFER_SIZE;
    config(deps.storage).update(|mut state| -> Result<_, StdError> {
        if !state.is_active {
            log = CONTRACT_DEACTIVATED;
            return Ok(state);
        }
        if sender_address != state.owner {
            log = OWNER_ONLY;
            return Ok(state);
        }

        if buffer_size * 2 >= state.users.len().try_into().unwrap() {
            log = BUFFER_SET;
            state.buffer_size = buffer_size;
        } else {
            log = WRONG_BUFFER_SIZE;
        }

        Ok(state)
    })?;

    Ok(generate_response(log))
}

fn tmp_entry_total_vector_len(entry: TmpEntry) -> usize {
    let mut len: usize = 0;
    for part in entry.vector_parts {
        len += part.1.len();
    }
    len
}

fn order_vectors(tmp_entry: TmpEntry) -> Vec<i32> {
    //return the reordered vector after concatenation
    let mut vector: Vec<i32> = Vec::new();
    let mut sorted_parts: Vec<(i32, Vec<i32>)> = tmp_entry.vector_parts.clone();
    sorted_parts.sort_by(|a, b| a.0.cmp(&b.0));

    for part in sorted_parts {
        vector.extend(part.1.iter().cloned());
    }

    vector
}

pub fn generate_response(message: &str) -> Response {
    return Response::default().add_attribute_plaintext("status", message);
}
