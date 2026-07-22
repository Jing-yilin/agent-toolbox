use crate::client::MinerUClient;
use anyhow::Result;
use serde_json::Value;

pub fn run_task(c: &MinerUClient, task_id: &str) -> Result<Value> {
    c.get_task(task_id)
}

pub fn run_batch(c: &MinerUClient, batch_id: &str) -> Result<Value> {
    c.get_batch(batch_id)
}

pub fn run_agent(c: &MinerUClient, task_id: &str) -> Result<Value> {
    c.agent_status(task_id)
}
