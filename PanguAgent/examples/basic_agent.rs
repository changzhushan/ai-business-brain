//! 示例：基本 Agent 使用
use pangu_core::{Agent, AgentConfig, AgentRole};

fn main() {
    let config = AgentConfig {
        default_model: \"gpt-4\".to_string(),
        memory_path: \"~/.pangu/memory\".to_string(),
        tool_timeout_secs: 60,
        max_retries: 3,
        enable_sandbox: true,
        embedding_model: \"bge-m3\".to_string(),
        max_tokens: 8192,
        language: \"en-US\".to_string(),
    };
    
    let agent = Agent::new(config, \"demo-agent\".to_string(), AgentRole::Orchestrator);
    println!(\"Agent {} initialized\", agent.id);
}
