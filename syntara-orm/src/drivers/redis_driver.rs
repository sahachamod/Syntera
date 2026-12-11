use std::collections::HashMap;

use redis::AsyncCommands;

use crate::{OrmError, OrmResult};

pub struct RedisDriver {
    conn: redis::aio::ConnectionManager,
}

impl RedisDriver {
    pub fn new(conn: redis::aio::ConnectionManager) -> Self {
        Self { conn }
    }

    pub fn connection(&self) -> &redis::aio::ConnectionManager {
        &self.conn
    }

    pub async fn get(&self, key: &str) -> OrmResult<Option<String>> {
        let mut conn = self.conn.clone();
        conn.get(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn set(&self, key: &str, value: &str) -> OrmResult<()> {
        let mut conn = self.conn.clone();
        conn.set(key, value)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn set_ex(&self, key: &str, value: &str, seconds: u64) -> OrmResult<()> {
        let mut conn = self.conn.clone();
        conn.set_ex(key, value, seconds)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn set_nx(&self, key: &str, value: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        conn.set_nx(key, value)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn del(&self, key: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        let count: i64 = conn
            .del(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(count > 0)
    }

    pub async fn del_many(&self, keys: &[&str]) -> OrmResult<u64> {
        let mut conn = self.conn.clone();
        conn.del(keys)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn exists(&self, key: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        conn.exists(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn expire(&self, key: &str, seconds: u64) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        conn.expire(key, seconds as i64)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn ttl(&self, key: &str) -> OrmResult<i64> {
        let mut conn = self.conn.clone();
        conn.ttl(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn incr(&self, key: &str, delta: i64) -> OrmResult<i64> {
        let mut conn = self.conn.clone();
        conn.incr(key, delta)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn decr(&self, key: &str, delta: i64) -> OrmResult<i64> {
        let mut conn = self.conn.clone();
        conn.decr(key, delta)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    // Hash operations

    pub async fn hget(&self, key: &str, field: &str) -> OrmResult<Option<String>> {
        let mut conn = self.conn.clone();
        conn.hget(key, field)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn hset(&self, key: &str, field: &str, value: &str) -> OrmResult<()> {
        let mut conn = self.conn.clone();
        conn.hset(key, field, value)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn hdel(&self, key: &str, field: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        let count: i64 = conn
            .hdel(key, field)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(count > 0)
    }

    pub async fn hgetall(&self, key: &str) -> OrmResult<HashMap<String, String>> {
        let mut conn = self.conn.clone();
        conn.hgetall(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn hexists(&self, key: &str, field: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        conn.hexists(key, field)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn hlen(&self, key: &str) -> OrmResult<u64> {
        let mut conn = self.conn.clone();
        conn.hlen(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    // List operations

    pub async fn lpush(&self, key: &str, value: &str) -> OrmResult<i64> {
        let mut conn = self.conn.clone();
        conn.lpush(key, value)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn rpush(&self, key: &str, value: &str) -> OrmResult<i64> {
        let mut conn = self.conn.clone();
        conn.rpush(key, value)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn lpop(&self, key: &str) -> OrmResult<Option<String>> {
        let mut conn = self.conn.clone();
        conn.lpop(key, None)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn rpop(&self, key: &str) -> OrmResult<Option<String>> {
        let mut conn = self.conn.clone();
        conn.rpop(key, None)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn lrange(&self, key: &str, start: i64, stop: i64) -> OrmResult<Vec<String>> {
        let mut conn = self.conn.clone();
        conn.lrange(key, start as isize, stop as isize)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn llen(&self, key: &str) -> OrmResult<u64> {
        let mut conn = self.conn.clone();
        conn.llen(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    // Set operations

    pub async fn sadd(&self, key: &str, member: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        let added: i64 = conn
            .sadd(key, member)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(added > 0)
    }

    pub async fn srem(&self, key: &str, member: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        let removed: i64 = conn
            .srem(key, member)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(removed > 0)
    }

    pub async fn smembers(&self, key: &str) -> OrmResult<Vec<String>> {
        let mut conn = self.conn.clone();
        conn.smembers(key)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn sismember(&self, key: &str, member: &str) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        conn.sismember(key, member)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    // Pub/Sub

    pub async fn publish(&self, channel: &str, message: &str) -> OrmResult<u64> {
        let mut conn = self.conn.clone();
        conn.publish(channel, message)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    // Key pattern operations

    pub async fn keys(&self, pattern: &str) -> OrmResult<Vec<String>> {
        let mut conn = self.conn.clone();
        conn.keys(pattern)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn flush_db(&self) -> OrmResult<()> {
        let mut conn = self.conn.clone();
        redis::cmd("FLUSHDB")
            .query_async(&mut conn)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))
    }

    pub async fn ping(&self) -> OrmResult<bool> {
        let mut conn = self.conn.clone();
        let result: String = redis::cmd("PING")
            .query_async(&mut conn)
            .await
            .map_err(|e| OrmError::QueryFailed(e.to_string()))?;
        Ok(result == "PONG")
    }
}
