#[cfg(test)]
mod tests {
    use super::super::day_bucket_expr;
    use crate::setting::DatabaseKind;

    #[test]
    fn day_bucket_dialects() {
        assert!(day_bucket_expr(DatabaseKind::Sqlite, "created_at").contains("strftime"));
        assert!(day_bucket_expr(DatabaseKind::Mysql, "created_at").contains("FROM_UNIXTIME"));
        assert!(day_bucket_expr(DatabaseKind::Postgres, "created_at").contains("to_timestamp"));
    }
}
