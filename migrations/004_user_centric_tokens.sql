-- User-centric quota: tokens are API keys only; billing uses users.quota / users.used_quota.
-- Legacy columns tokens.remain_quota / tokens.unlimited_quota are kept for compatibility but unused.

UPDATE tokens SET remain_quota = 0, unlimited_quota = 0 WHERE remain_quota != 0 OR unlimited_quota != 0;
