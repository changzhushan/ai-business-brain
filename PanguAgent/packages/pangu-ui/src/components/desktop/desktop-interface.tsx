// Desktop UI 组件
// 使用 React + Tailwind CSS 构建现代化桌面界面

import React, { useState } from 'react';

// 主应用布局
export const DesktopApp = () => {
  const [activeTab, setActiveTab] = useState('chat');
  const [sidebarOpen, setSidebarOpen] = useState(true);
  
  return (
    <div className="h-screen w-screen bg-gray-900 text-white flex">
      {/* 侧边栏 */}
      {sidebarOpen && (
        <div className="w-64 bg-gray-800 border-r border-gray-700 flex flex-col">
          <div className="p-4 border-b border-gray-700">
            <h1 className="text-xl font-bold text-orange-500">盘古 Agent</h1>
            <p className="text-sm text-gray-400">v0.1.0</p>
          </div>
          
          {/* 导航菜单 */}
          <nav className="flex-1 p-4">
            <MenuItem 
              icon="💬" 
              label="聊天" 
              active={activeTab === 'chat'} 
              onClick={() => setActiveTab('chat')}
            />
            <MenuItem 
              icon="🛠️" 
              label="工具" 
              active={activeTab === 'tools'} 
              onClick={() => setActiveTab('tools')}
            />
            <MenuItem 
              icon="🧠" 
              label="记忆" 
              active={activeTab === 'memory'} 
              onClick={() => setActiveTab('memory')}
            />
            <MenuItem 
              icon="⚙️" 
              label="设置" 
              active={activeTab === 'settings'} 
              onClick={() => setActiveTab('settings')}
            />
          </nav>
          
          {/* 底部状态 */}
          <div className="p-4 border-t border-gray-700">
            <StatusBadge status="online" />
          </div>
        </div>
      )}
      
      {/* 主内容区 */}
      <div className="flex-1 flex flex-col">
        {/* 顶部工具栏 */}
        <div className="h-12 bg-gray-800 border-b border-gray-700 flex items-center px-4">
          <button 
            onClick={() => setSidebarOpen(!sidebarOpen)}
            className="mr-4 text-gray-400 hover:text-white"
          >
            ☰
          </button>
          <h2 className="text-lg font-semibold">
            {getTabTitle(activeTab)}
          </h2>
        </div>
        
        {/* 内容区域 */}
        <div className="flex-1 p-4 overflow-auto">
          {activeTab === 'chat' && <ChatPanel />}
          {activeTab === 'tools' && <ToolsPanel />}
          {activeTab === 'memory' && <MemoryPanel />}
          {activeTab === 'settings' && <SettingsPanel />}
        </div>
      </div>
    </div>
  );
};

// 菜单项组件
const MenuItem = ({ icon, label, active, onClick }) => (
  <button
    onClick={onClick}
    className={w-full text-left px-3 py-2 rounded mb-1 }
  >
    <span className="mr-2">{icon}</span>
    {label}
  </button>
);

// 状态徽章组件
const StatusBadge = ({ status }) => {
  const colors = {
    online: 'bg-green-500',
    offline: 'bg-red-500',
    processing: 'bg-yellow-500'
  };
  
  return (
    <div className="flex items-center">
      <div className={w-2 h-2 rounded-full  mr-2}></div>
      <span className="text-sm text-gray-400 capitalize">{status}</span>
    </div>
  );
};

// 聊天面板组件
const ChatPanel = () => {
  const [messages, setMessages] = useState([]);
  const [input, setInput] = useState('');
  
  const sendMessage = () => {
    if (input.trim()) {
      setMessages([...messages, { role: 'user', content: input }]);
      setInput('');
      
      // 模拟AI响应
      setTimeout(() => {
        setMessages(prev => [...prev, { 
          role: 'assistant', 
          content: '这是AI的响应内容' 
        }]);
      }, 1000);
    }
  };
  
  return (
    <div className="h-full flex flex-col">
      {/* 消息列表 */}
      <div className="flex-1 overflow-auto mb-4">
        {messages.map((msg, index) => (
          <div 
            key={index}
            className={mb-2 p-2 rounded }
          >
            {msg.content}
          </div>
        ))}
      </div>
      
      {/* 输入区域 */}
      <div className="flex">
        <input
          type="text"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyPress={(e) => e.key === 'Enter' && sendMessage()}
          placeholder="输入你的请求..."
          className="flex-1 p-2 bg-gray-700 border border-gray-600 rounded-l"
        />
        <button
          onClick={sendMessage}
          className="px-4 py-2 bg-orange-500 text-white rounded-r hover:bg-orange-600"
        >
          发送
        </button>
      </div>
    </div>
  );
};

// 工具面板组件
const ToolsPanel = () => (
  <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4">
    <ToolCard 
      icon="📁" 
      title="文件管理" 
      description="管理和操作文件系统"
    />
    <ToolCard 
      icon="💻" 
      title="代码执行" 
      description="安全沙箱中执行代码"
    />
    <ToolCard 
      icon="🌐" 
      title="网络搜索" 
      description="在互联网上搜索信息"
    />
    <ToolCard 
      icon="📊" 
      title="数据分析" 
      description="分析和可视化数据"
    />
  </div>
);

// 工具卡片组件
const ToolCard = ({ icon, title, description }) => (
  <div className="bg-gray-800 p-4 rounded-lg border border-gray-700 hover:border-orange-500 transition-colors">
    <div className="text-2xl mb-2">{icon}</div>
    <h3 className="font-semibold mb-1">{title}</h3>
    <p className="text-sm text-gray-400">{description}</p>
  </div>
);

// 记忆面板组件
const MemoryPanel = () => (
  <div className="space-y-4">
    <MemorySection title="短期记忆" count={12} />
    <MemorySection title="长期记忆" count={156} />
    <MemorySection title="经验记忆" count={23} />
  </div>
);

// 记忆区块组件
const MemorySection = ({ title, count }) => (
  <div className="bg-gray-800 p-4 rounded-lg">
    <h3 className="font-semibold mb-2">{title}</h3>
    <p className="text-sm text-gray-400">包含 {count} 条记录</p>
  </div>
);

// 设置面板组件
const SettingsPanel = () => (
  <div className="space-y-6">
    <SettingsGroup title="模型设置">
      <SettingItem 
        label="默认模型" 
        type="select" 
        options={['GPT-4', 'Claude 3.5', 'Gemini Pro']}
      />
      <SettingItem 
        label="温度" 
        type="slider" 
        min={0} 
        max={2} 
        step={0.1} 
        defaultValue={0.7}
      />
    </SettingsGroup>
    
    <SettingsGroup title="通讯设置">
      <SettingItem 
        label="微信" 
        type="toggle" 
        defaultValue={false}
      />
      <SettingItem 
        label="Telegram" 
        type="toggle" 
        defaultValue={false}
      />
    </SettingsGroup>
  </div>
);

// 设置组组件
const SettingsGroup = ({ title, children }) => (
  <div className="bg-gray-800 p-4 rounded-lg">
    <h3 className="font-semibold mb-4">{title}</h3>
    <div className="space-y-3">
      {children}
    </div>
  </div>
);

// 设置项组件
const SettingItem = ({ label, type, ...props }) => (
  <div className="flex items-center justify-between">
    <span>{label}</span>
    {type === 'select' && (
      <select className="bg-gray-700 border border-gray-600 rounded px-2 py-1">
        {props.options?.map(opt => (
          <option key={opt} value={opt}>{opt}</option>
        ))}
      </select>
    )}
    {type === 'toggle' && (
      <input type="checkbox" className="rounded" {...props} />
    )}
    {type === 'slider' && (
      <input 
        type="range" 
        min={props.min} 
        max={props.max} 
        step={props.step} 
        defaultValue={props.defaultValue}
        className="w-32"
      />
    )}
  </div>
);

// 辅助函数
const getTabTitle = (tab) => {
  const titles = {
    chat: '聊天',
    tools: '工具',
    memory: '记忆',
    settings: '设置'
  };
  return titles[tab] || tab;
};

export default DesktopApp;
