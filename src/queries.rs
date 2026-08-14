use cosmwasm_std::{Deps, StdError, StdResult};

use crate::msg::{
    ActiveResponse, AggregationMethodResponse, BufferSizeResponse, CurrentEpochResponse,
    InvalidMetricsResponse, ThresholdResponse, TrimKResponse, UserListResponse, VectorSizeResponse,
};
use crate::state::config_read;
use crate::techniques::Methods;

/*fn query_own_vectors(deps: Deps) -> StdResult<OwnVectorsResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    let mut valid_vectors = vec![];
    let mut invalid_vectors = vec![];

    /*for entry in state.valid_entries {
        if (entry.owner == deps.querier.clone()) {
            valid_vectors.push(entry.vector);
        }
    }

    for entry in state.invalid_entries {
        if (entry.owner == deps.querier.clone()) {
            invalid_vectors.push(entry.vector);
        }
    }*/

    Ok(OwnVectorsResponse{
        valid_vectors : valid_vectors,
        invalid_vectors : invalid_vectors
    })
}*/

pub fn query_current_epoch(deps: Deps) -> StdResult<CurrentEpochResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    Ok(CurrentEpochResponse {
        buffer_id: state.buffer_id,
        global_model: state.global_model,
    })
}

pub fn query_threshold(deps: Deps) -> StdResult<ThresholdResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    Ok(ThresholdResponse {
        threshold: state.threshold,
    })
}

pub fn query_is_active(deps: Deps) -> StdResult<ActiveResponse> {
    let state = config_read(deps.storage).load()?;
    Ok(ActiveResponse {
        is_active: state.is_active,
    })
}

pub fn query_trim_k(deps: Deps) -> StdResult<TrimKResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    Ok(TrimKResponse {
        trim_k: state.trim_k,
    })
}

pub fn query_aggregation_method(deps: Deps) -> StdResult<AggregationMethodResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    let method_name = Methods::get_method_name(state.aggregation.into());

    Ok(AggregationMethodResponse { name: method_name })
}

pub fn query_invalid_metrics(deps: Deps) -> StdResult<InvalidMetricsResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    let mut vector: Vec<i32> = Vec::new();
    for entry in state.invalid_entries.clone() {
        vector.push(entry.technique_data)
    }

    Ok(InvalidMetricsResponse {
        invalid_metrics: vector,
    })
}

pub fn query_user_list(deps: Deps) -> StdResult<UserListResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }
    let mut users: Vec<String> = Vec::new();
    for user in state.users {
        users.push(user.to_string())
    }

    Ok(UserListResponse { users: users })
}

pub fn query_vector_size(deps: Deps) -> StdResult<VectorSizeResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }

    Ok(VectorSizeResponse {
        vector_size: state.vector_size,
    })
}

pub fn query_buffer_size(deps: Deps) -> StdResult<BufferSizeResponse> {
    let state = config_read(deps.storage).load()?;
    if state.is_active != true {
        return Err(StdError::generic_err("The contract is deactivated"));
    }

    Ok(BufferSizeResponse {
        buffer_size: state.buffer_size,
    })
}
