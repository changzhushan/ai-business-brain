// CLI 界面组件
// 使用 ink! 框架构建交互式终端界面

import React, { useState, useEffect } from 'react';
import { Box, Text, TextInput, Color } from 'ink';

// 主题配置
const themes = {
  dark: {
    primary: '#00ff00',
    secondary: '#008000',
    background: '#000000',
    text: '#ffffff',
    accent: '#00ffff',
    warning: '#ffff00',
    error: '#ff0000',
  },
  light: {
    primary: '#006600',
    secondary: '#009900',
    background: '#ffffff',
    text: '#000000',
    accent: '#0066cc',
    warning: '#996600',
    error: '#cc0000',
  },
  pangu: {
    primary: '#ff6b35',
    secondary: '#f7931e',
    background: '#1a1a2e',
    text: '#eaeaea',
    accent: '#00d9ff',
    warning: '#ffd700',
    error: '#ff4757',
  }
};

// 主界面组件
export const PanguCLI = ({ theme = 'pangu', lang = 'zh' }) => {
  const [input, setInput] = useState('');
  const [history, setHistory] = useState([]);
  const [isProcessing, setIsProcessing] = useState(false);
  const currentTheme = themes[theme];

  // 处理用户输入
  const handleSubmit = async (e) => {
    if (e.key === 'enter' && !isProcessing) {
      setIsProcessing(true);
      const command = e.value;
      
      // 添加到历史记录
      setHistory(prev => [...prev, { type: 'user', content: command }]);
      
      // 模拟AI处理
      setTimeout(() => {
        setHistory(prev => [...prev, { 
          type: 'assistant', 
          content: getResponse(command, lang)
        }]);
        setIsProcessing(false);
      }, 1000);
      
      setInput('');
    }
  };

  // 获取响应（模拟）
  const getResponse = (command, language) => {
    const responses = {
      zh: {
        greeting: '你好！我是盘古Agent，有什么可以帮助你的吗？',
        processing: '正在处理你的请求...',
        error: '抱歉，处理请求时出现错误',
        success: '任务完成！'
      },
      en: {
        greeting: 'Hello! I am PanguAgent, how can I help you?',
        processing: 'Processing your request...',
        error: 'Sorry, an error occurred while processing your request',
        success: 'Task completed!'
      }
    };
    
    return responses[language]?.processing || responses.en.processing;
  };

  return (
    <Box 
      flexDirection="column" 
      width="100%" 
      height="100%"
      borderColor={currentTheme.primary}
      borderStyle="round"
      paddingX={1}
    >
      {/* 头部 */}
      <Box flexDirection="column">
        <Text color={currentTheme.primary} bold>
          盘古 Agent CLI v0.1.0
        </Text>
        <Text color={currentTheme.secondary}>
          Open the World, One Agent at a Time
        </Text>
      </Box>

      {/* 历史记录 */}
      <Box flexDirection="column" flexShrink={0}>
        {history.map((item, index) => (
          <Box key={index} flexDirection="column">
            <Text color={item.type === 'user' ? currentTheme.accent : currentTheme.text}>
              {item.type === 'user' ? '> ' : '🤖 '}{item.content}
            </Text>
          </Box>
        ))}
      </Box>

      {/* 输入区域 */}
      <Box flexDirection="column" marginTop={1}>
        {isProcessing ? (
          <Text color={currentTheme.warning}>
            {getResponse('', lang)}
          </Text>
        ) : (
          <TextInput
            value={input}
            onChange={setInput}
            onSubmit={handleSubmit}
            placeholder="输入你的请求..."
            onKeyDown={handleSubmit}
          />
        )}
      </Box>
    </Box>
  );
};

// 状态指示器组件
export const StatusIndicator = ({ status, theme = 'pangu' }) => {
  const colors = {
    pangu: {
      online: '#00ff00',
      offline: '#ff0000',
      processing: '#ffff00',
      error: '#ff4757'
    }
  };
  
  const currentColors = colors[theme];
  
  return (
    <Box>
      <Text color={currentColors[status] || currentColors.offline}>
        ● {status}
      </Text>
    </Box>
  );
};

// 模型选择器组件
export const ModelSelector = ({ models, onSelect, theme = 'pangu' }) => {
  const [selected, setSelected] = useState(0);
  const currentTheme = themes[theme];
  
  return (
    <Box flexDirection="column">
      <Text color={currentTheme.accent} bold>
        选择模型:
      </Text>
      {models.map((model, index) => (
        <Box key={index}>
          <Text 
            color={index === selected ? currentTheme.primary : currentTheme.text}
            onClick={() => {
              setSelected(index);
              onSelect(model);
            }}
          >
            {index === selected ? '▸ ' : '  '}{model.name}
          </Text>
        </Box>
      ))}
    </Box>
  );
};

export default PanguCLI;
