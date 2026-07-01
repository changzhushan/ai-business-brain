# Reverse-Skill 逆向工程技能包

> 2026-06-25 · 安全研究 · 逆向工程 · CTF
> GitHub: https://github.com/zhaoxuya520/reverse-skill

## 概述

Reverse-Skill 是一个完整的逆向工程技能集合，涵盖二进制分析、反编译、动态调试、CTF 解题等场景。包含 **11 个子技能** 和 **1 份 AI 辅助逆向参考资料**。

**安全评估：** 1 个 Socket 告警，Snyk 标记 Critical Risk（因为是安全工具类技能，属预期行为）。

---

## 11 个子技能一览

### 1. reverse-engineering（主技能）
完整的逆向工程工作流指南。
- **适用场景：** 理解编译/混淆/打包/虚拟化的目标行为
- **前置条件：** Python 3、Shell 访问、网络访问（安装工具）
- **核心工作流：** strings 提取 → ltrace/strace → Frida hook → angr 符号执行 → Qiling 模拟
- **快速技巧：** 内存转储策略、PIE 调试、加密模式识别、GDB PIE 相对断点

### 2. ida-reverse
IDA Pro 反汇编分析。
- IDA 脚本自动化、伪代码分析、函数重命名

### 3. radare2
radare2 CLI 分析。
- 静态分析、动态调试、r2pipe 自动化

### 4. apk-reverse
Android APK 逆向。
- APKTool 反编译、Smali 修改、Frida Android Hook

### 5. pwn-chain
漏洞利用链构造。
- ROP、栈溢出、堆利用链编排

### 6. binary-diff
二进制差分对比。
- BinDiff、Diaphora、版本差异分析

### 7. patch-diff-exploit
补丁差分漏洞利用。
- 通过补丁差异定位新增安全检查

### 8. edr-bypass-re
EDR 绕过逆向。
- 分析 EDR 驱动行为、反调试/反 Hook 逻辑

### 9. firmware-pentest
固件安全测试。
- 固件提取、QEMU 模拟、嵌入式漏洞分析

### 10. diagram-generator
架构图/流程图生成。
- 从二进制自动生成功能调用图

### 11. pentest-tools
渗透测试工具集。
- 常用安全工具整合

---

## 参考文档

### anti-analysis.md — 反分析绕过
- Linux 反调试：ptrace、/proc、定时、信号、直接系统调用
- Windows 反调试：PEB、NtQueryInformationProcess、TLS 回调、硬件/软件断点
- 反虚拟机/沙箱：CPUID、MAC、定时、痕迹检测
- 反 DBI：Frida 检测/绕过
- MBA（混合布尔算术）识别与简化

### tools.md — 静态分析工具
- GDB、Ghidra、radare2、IDA、Binary Ninja
- dogbolt.org 在线反编译对比
- RISC-V Capstone、Unicorn 模拟
- Python 字节码、WASM、Android APK、.NET

### tools-dynamic.md — 动态分析工具
- Frida（Hook、内存扫描、Android/iOS）
- angr 符号执行（路径探索、约束求解）
- lldb（macOS/LLVM）、x64dbg（Windows）
- Qiling（跨平台模拟）、Triton（动态符号执行）

### tools-advanced.md — 高级工具
- VMProtect/Themida 分析
- 二进制差分（BinDiff、Diaphora）
- 去混淆框架（D-810、GOOMBA、Miasm）
- Rizin/Cutter、RetDec
- 自定义 VM 字节码提升为 LLVM IR
- 高级 GDB（Python 脚本、条件断点、rr 逆向调试）

### patterns.md — 基础二进制模式
- 自定义 VM、反调试、Nanomites
- 自修改代码、XOR 密码
- LLVM 混淆、S-box/密钥流
- SECCOMP/BPF、异常处理器
- 恶意软件反分析

### patterns-ctf.md（1/2/3）— CTF 竞赛专用模式
- 隐藏模拟器指令、LD_PRELOAD 密钥提取
- 多层自解密暴力破解
- Z3 电路求解、滑动窗口 popcount
- RISC-V 高级扩展、ARM64/AArch64 逆向与利用

### languages.md / languages-compiled.md / languages-platforms.md — 语言/平台
- Python 字节码、WASM、Flutter、.NET
- Go、Rust、Swift、Kotlin、D
- macOS/iOS、嵌入式固件、内核驱动

### platforms.md / platforms-hardware.md — 平台/硬件
- ELF/PE/Mach-O 格式分析
- x86-64、ARM64、RISC-V
- 硬件逆向参考

### crypto-decode-tools.md — 密码学解码工具
- 常见加密模式识别与解码

### awesome-re-resources.md — 逆向资源汇总
- 精选逆向工程学习资源

### field-notes.md — 现场笔记
- 二进制类型速查、反调试绕过、CTF 案例笔记

---

## AI 辅助逆向（references/ai-assisted-re.md）

### 前沿工具
| 工具 | 用途 | 亮点 |
|------|------|------|
| LLM4Decompile | 汇编→C 源码反编译 | 支持 x86/ARM/MIPS，百万级训练数据 |
| Decaf (2026) | 编译器反馈验证反编译 | 反编译率 26% → 83.9% |
| Constraint-Guided Multi-Agent | 三级验证管道 | 84-97% 可重执行率，每次 .03-0.05 |
| REMEND (2026) | 从二进制提取数学方程 | 89.8-92.4% 准确率，0.132s/函数 |
| Glaurung | 开源 Ghidra 替代 | Rust 内核 + AI 原生架构 |

### AI 增强工作流
1. **LLM 辅助快速侦察** — strings 语义分类、导入表功能推断、反汇编模式识别
2. **神经反编译** — LLM4Decompile 生成 C 源码 → 重编译验证
3. **Multi-Agent 验证** — 语法正确性 → 可编译性 → 行为等价性
4. **LLM 辅助静态分析** — 函数重命名、类型恢复、算法识别、协议逆向

---

## 快速上手命令

`ash
# 初始分析
file binary
checksec --file=binary

# 快速提取 flag
strings binary | grep -E "flag\{|CTF\{"
rabin2 -z binary | grep -i "flag"

# 动态分析
ltrace ./binary
strace -f -s 500 ./binary

# Radare2 调试
r2 -d ./binary
aaa          # 分析
afl          # 列出函数
pdf @ main   # 反汇编 main
`

## 前置工具安装

`ash
# Python 包
pip install frida-tools angr qiling uncompyle6 capstone lief z3-solver

# Linux
apt install gdb radare2 binutils strace ltrace apktool upx

# macOS
brew install gdb radare2 binutils apktool ghidra pwndbg
`

---

## 适用人群

- CTF 选手（逆向/二进制方向）
- 安全研究人员
- 恶意软件分析师
- 嵌入式安全测试工程师
- 二进制漏洞研究者