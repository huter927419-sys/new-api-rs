use std::io::Read;

use serde::{Serialize, de::DeserializeOwned};

use super::AppError;

pub fn to_vec<T: Serialize>(value: &T) -> Result<Vec<u8>, AppError> {
    serde_json::to_vec(value).map_err(|e| AppError::msg(format!("json encode: {e}")))
}

pub fn to_string<T: Serialize>(value: &T) -> Result<String, AppError> {
    serde_json::to_string(value).map_err(|e| AppError::msg(format!("json encode: {e}")))
}

pub fn from_slice<T: DeserializeOwned>(data: &[u8]) -> Result<T, AppError> {
    serde_json::from_slice(data).map_err(|e| AppError::msg(format!("json decode: {e}")))
}

pub fn from_str<T: DeserializeOwned>(data: &str) -> Result<T, AppError> {
    serde_json::from_str(data).map_err(|e| AppError::msg(format!("json decode: {e}")))
}

pub fn from_reader<T: DeserializeOwned, R: Read>(reader: R) -> Result<T, AppError> {
    serde_json::from_reader(reader).map_err(|e| AppError::msg(format!("json decode: {e}")))
}
