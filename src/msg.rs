use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    pub threshold: i32,
    pub reference_vector: Vec<i32>,
    pub aggregation: i32,
    pub trim_k: i32,
    pub users: Vec<String>,
    pub vector_size: i64,
    pub buffer_size: i64,
    pub nb_malicious: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    SendVector {
        buffer_id: i32,
        segment: i32,
        vector: Vec<i32>,
    },
    DeactivateContract {},
    AddUser {
        address: String,
    },
    RevokeUser {
        address: String,
    },
    SetBufferSize {
        size: i64,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetThreshold {},
    GetCurrentEpoch {},
    GetActive {},
    GetTrimK {},
    GetAggregationMethod {},
    GetInvalidMetrics {},
    GetUserList {},
    GetVectorSize {},
    GetBufferSize {},
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct CurrentEpochResponse {
    pub buffer_id: i32,
    pub global_model: Vec<i32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct ThresholdResponse {
    pub threshold: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct ActiveResponse {
    pub is_active: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct TrimKResponse {
    pub trim_k: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct AggregationMethodResponse {
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct InvalidMetricsResponse {
    pub invalid_metrics: Vec<i32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct UserListResponse {
    pub users: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct VectorSizeResponse {
    pub vector_size: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq, JsonSchema)]
pub struct BufferSizeResponse {
    pub buffer_size: i64,
}
