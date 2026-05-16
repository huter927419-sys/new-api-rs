use crate::setting::DatabaseKind;

#[cfg(test)]
mod tests;

/// Expression that yields `YYYY-MM-DD` for a unix `created_at` column.
pub fn day_bucket_expr(kind: DatabaseKind, created_col: &str) -> String {
    match kind {
        DatabaseKind::Sqlite => {
            format!("strftime('%Y-%m-%d', datetime({created_col}, 'unixepoch'))")
        }
        DatabaseKind::Mysql => format!("DATE(FROM_UNIXTIME({created_col}))"),
        DatabaseKind::Postgres => {
            format!("to_char(to_timestamp({created_col}), 'YYYY-MM-DD')")
        }
    }
}
