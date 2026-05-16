use std::sync::{Arc, Mutex};

use evalexpr::{
    ContextWithMutableFunctions, ContextWithMutableVariables, Function, HashMapContext, Value,
    eval_with_context,
};

use super::compile::cache_body;
use super::types::{RequestInput, TokenParams, TraceResult};

fn fval(v: f64) -> Value {
    Value::Float(v)
}

pub fn run_expr(
    expr_str: &str,
    params: &TokenParams,
    request: &RequestInput,
) -> Result<(f64, TraceResult), String> {
    let body = cache_body(expr_str);
    let trace = Arc::new(Mutex::new(TraceResult::default()));
    let trace_clone = trace.clone();

    let mut context = HashMapContext::new();
    for (k, v) in [
        ("p", params.p),
        ("c", params.c),
        ("len", params.len),
        ("cr", params.cr),
        ("cc", params.cc),
        ("cc1h", params.cc1h),
        ("img", params.img),
        ("img_o", params.img_o),
        ("ai", params.ai),
        ("ao", params.ao),
    ] {
        context
            .set_value(k.to_string(), fval(v))
            .map_err(|e| e.to_string())?;
    }

    context
        .set_function(
            "tier".to_string(),
            Function::new(move |argument| {
                let args = argument.as_fixed_len_tuple(2)?;
                let name = args[0].as_string()?;
                let val = match &args[1] {
                    Value::Float(f) => *f,
                    Value::Int(i) => *i as f64,
                    other => other.as_float()?,
                };
                if let Ok(mut t) = trace_clone.lock() {
                    t.matched_tier = name;
                    t.cost = val;
                }
                Ok(fval(val))
            }),
        )
        .map_err(|e| e.to_string())?;

    let headers = normalize_headers(&request.headers);
    context
        .set_function(
            "header".to_string(),
            Function::new(move |argument| {
                let key = argument.as_string()?.to_lowercase();
                Ok(Value::from(
                    headers.get(&key).cloned().unwrap_or_default(),
                ))
            }),
        )
        .map_err(|e| e.to_string())?;

    let body_bytes = request.body.clone();
    context
        .set_function(
            "param".to_string(),
            Function::new(move |argument| {
                let path = argument.as_string()?;
                if path.is_empty() || body_bytes.is_empty() {
                    return Ok(Value::from(()));
                }
                let val: serde_json::Value =
                    serde_json::from_slice(&body_bytes).unwrap_or(serde_json::Value::Null);
                Ok(json_to_evalexpr(json_path_get(&val, &path)))
            }),
        )
        .map_err(|e| e.to_string())?;

    context
        .set_function(
            "has".into(),
            Function::new(|argument| {
                let args = argument.as_fixed_len_tuple(2)?;
                let src = args[0].as_string().unwrap_or_default();
                let sub = args[1].as_string().unwrap_or_default();
                Ok(Value::from(src.contains(&sub)))
            }),
        )
        .map_err(|e| e.to_string())?;

    context
        .set_function(
            "max".into(),
            Function::new(|argument| {
                let args = argument.as_fixed_len_tuple(2)?;
                let a: f64 = args[0].as_float()?;
                let b: f64 = args[1].as_float()?;
                Ok(fval(a.max(b)))
            }),
        )
        .map_err(|e| e.to_string())?;
    context
        .set_function(
            "min".into(),
            Function::new(|argument| {
                let args = argument.as_fixed_len_tuple(2)?;
                let a: f64 = args[0].as_float()?;
                let b: f64 = args[1].as_float()?;
                Ok(fval(a.min(b)))
            }),
        )
        .map_err(|e| e.to_string())?;

    context
        .set_function(
            "abs".into(),
            Function::new(|argument| {
                let x: f64 = argument.as_float()?;
                Ok(fval(x.abs()))
            }),
        )
        .map_err(|e| e.to_string())?;
    context
        .set_function(
            "ceil".into(),
            Function::new(|argument| {
                let x: f64 = argument.as_float()?;
                Ok(fval(x.ceil()))
            }),
        )
        .map_err(|e| e.to_string())?;
    context
        .set_function(
            "floor".into(),
            Function::new(|argument| {
                let x: f64 = argument.as_float()?;
                Ok(fval(x.floor()))
            }),
        )
        .map_err(|e| e.to_string())?;

    let out = eval_with_context(&body, &context).map_err(|e| e.to_string())?;
    let f = out.as_float().map_err(|e| e.to_string())?;
    let trace = trace.lock().map_err(|e| e.to_string())?.clone();
    Ok((f, trace))
}

fn normalize_headers(headers: &std::collections::HashMap<String, String>) -> std::collections::HashMap<String, String> {
    headers
        .iter()
        .map(|(k, v)| (k.to_lowercase(), v.clone()))
        .collect()
}

fn json_path_get(val: &serde_json::Value, path: &str) -> serde_json::Value {
    let mut cur = val;
    for part in path.split('.') {
        cur = &cur[part];
    }
    cur.clone()
}

fn json_to_evalexpr(v: serde_json::Value) -> Value {
    match v {
        serde_json::Value::Number(n) => fval(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => Value::from(s),
        serde_json::Value::Bool(b) => Value::from(b),
        _ => Value::from(()),
    }
}
