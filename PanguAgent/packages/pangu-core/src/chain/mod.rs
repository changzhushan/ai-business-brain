//! 链式调用模块 (LangChain风格)
//! 支持顺序链、路由链、静态链

use serde_json::Value;

/// 链类型
#[derive(Debug, Clone)]
pub enum ChainType {
    Sequential,
    Router,
    Static,
    LLM,
    Tool,
}

/// 链接口
pub trait Chain {
    fn run(&self, input: Value) -> PgResult<Value>;
    fn get_type(&self) -> ChainType;
    fn name(&self) -> &str;
}

#[derive(Debug, thiserror::Error)]
pub enum ChainError {
    #[error("Chain execution failed: {0}")]
    ExecutionFailed(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

pub type PgResult<T> = std::result::Result<T, ChainError>;

/// 顺序链
pub struct SequentialChain {
    pub name: String,
    pub chains: Vec<Box<dyn Chain>>,
}

impl SequentialChain {
    pub fn new(name: String) -> Self {
        Self { name, chains: vec![] }
    }

    pub fn add_chain(&mut self, chain: Box<dyn Chain>) {
        self.chains.push(chain);
    }
}

impl Chain for SequentialChain {
    fn run(&self, input: Value) -> PgResult<Value> {
        let mut current = input;
        for chain in &self.chains {
            current = chain.run(current)?;
        }
        Ok(current)
    }

    fn get_type(&self) -> ChainType { ChainType::Sequential }
    fn name(&self) -> &str { &self.name }
}

/// 路由链
pub struct RouterChain {
    pub name: String,
    pub routes: Vec<(String, Box<dyn Chain>)>,
    pub default_chain: Option<Box<dyn Chain>>,
}

impl RouterChain {
    pub fn new(name: String) -> Self {
        Self { name, routes: vec![], default_chain: None }
    }

    pub fn add_route(&mut self, key: String, chain: Box<dyn Chain>) {
        self.routes.push((key, chain));
    }

    pub fn set_default(&mut self, chain: Box<dyn Chain>) {
        self.default_chain = Some(chain);
    }
}

impl Chain for RouterChain {
    fn run(&self, input: Value) -> PgResult<Value> {
        // TODO: 实现路由逻辑
        if let Some(default) = &self.default_chain {
            default.run(input)
        } else {
            Err(ChainError::ExecutionFailed("No routes configured".to_string()))
        }
    }

    fn get_type(&self) -> ChainType { ChainType::Router }
    fn name(&self) -> &str { &self.name }
}



