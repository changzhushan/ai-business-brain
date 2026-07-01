//! 集成测试 - 基本功能验证

#[cfg(test)]
mod tests {
    use pangu_core::{Agent, AgentConfig, AgentRole, RuleBasedPlanner, DefaultExecutor};

    #[test]
    fn test_agent_creation() {
        let config = AgentConfig {
            default_model: "gpt-4".to_string(),
            memory_path: "/tmp/pangu-test".to_string(),
            tool_timeout_secs: 60,
            max_retries: 3,
            enable_sandbox: true,
            embedding_model: "bge-m3".to_string(),
            max_tokens: 8192,
            language: "en-US".to_string(),
        };
        let agent = Agent::new(config, "test-agent".to_string(), AgentRole::Orchestrator);
        assert_eq!(agent.id, "test-agent");
    }

    #[test]
    fn test_planner() {
        let planner = RuleBasedPlanner::new();
        let graph = planner.plan("test task").unwrap();
        assert_eq!(graph.nodes.len(), 1);
        assert_eq!(graph.entry_point, "task-0");
    }

    #[test]
    fn test_executor() {
        let executor = DefaultExecutor::new();
        let node = pangu_core::planner::TaskNode {
            id: "test".to_string(),
            action: pangu_core::planner::ActionType::Custom("test".to_string()),
            dependencies: vec![],
            tools: vec![],
            timeout: std::time::Duration::from_secs(60),
            description: "test task".to_string(),
        };
        let result = executor.execute(&node).unwrap();
        assert!(result.success);
    }
}
