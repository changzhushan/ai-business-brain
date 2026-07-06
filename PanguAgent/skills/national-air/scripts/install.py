#!/usr/bin/env python3
"""
National Air ── 跨平台 AI 安装代理

自动检测操作系统、安装依赖、配置 OpenClaw + Hermes + Claude
并支持国内外大模型。

用法:
    python3 national-air.py           # 交互模式
    python3 national-air.py --auto    # 自动模式（谨慎使用）
    python3 national-air.py --detect  # 仅检测环境
    python3 national-air.py --help    # 帮助信息
"""

import os
import sys
import platform
import subprocess
import json
import shutil
from pathlib import Path
from datetime import datetime

# ──────────────────────────────────────────────────────
# 常量
# ──────────────────────────────────────────────────────
VERSION = "1.0.0"
OPENCLAW_REPO = "https://github.com/openclaw/openclaw.git"
OPENCLAW_HOME = Path.home() / "openclaw"
OPENCLAW_CONFIG = Path.home() / ".openclaw-d" / "openclaw.json"
ENV_FILE = Path.home() / ".openclaw" / ".env"
LOG_FILE = Path.home() / ".openclaw" / "national-air" / "install.log"
WORKSPACE = Path.home() / ".openclaw-d" / "workspace"


# ──────────────────────────────────────────────────────
# 工具函数
# ──────────────────────────────────────────────────────

def log(msg: str, level: str = "INFO"):
    """写入日志"""
    os.makedirs(LOG_FILE.parent, exist_ok=True)
    timestamp = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    line = f"[{timestamp}] [{level}] {msg}"
    print(line)
    with open(LOG_FILE, "a", encoding="utf-8") as f:
        f.write(line + "\n")


def run(cmd: list[str], check: bool = True, capture: bool = False) -> subprocess.CompletedProcess:
    """执行系统命令"""
    log(f"执行: {' '.join(cmd)}")
    try:
        result = subprocess.run(
            cmd,
            check=check,
            capture_output=capture,
            text=True,
            timeout=300
        )
        if capture:
            return result
        log(f"成功: {' '.join(cmd)}", "OK")
        return result
    except subprocess.CalledProcessError as e:
        log(f"失败 (code={e.returncode}): {' '.join(cmd)}", "ERROR")
        if e.stderr:
            log(f"stderr: {e.stderr.strip()}", "ERROR")
        if not check:
            return e
        sys.exit(1)
    except FileNotFoundError:
        log(f"命令未找到: {cmd[0]}", "WARN")
        raise


def confirm(prompt: str) -> bool:
    """请求用户确认"""
    response = input(f"\n⚠️  {prompt} [y/N] ").strip().lower()
    return response in ("y", "yes", "是")


# ──────────────────────────────────────────────────────
# 环境检测
# ──────────────────────────────────────────────────────

def detect_os() -> dict:
    """检测操作系统和架构"""
    system = platform.system().lower()
    machine = platform.machine().lower()

    info = {
        "system": system,
        "machine": machine,
        "distro": "unknown",
        "package_manager": "unknown",
        "is_wsl": False,
        "python_version": platform.python_version(),
        "node_version": None,
        "has_git": False,
    }

    # WSL 检测
    if system == "linux" and "microsoft" in platform.uname().release.lower():
        info["is_wsl"] = True

    # 发行版检测
    if system == "linux":
        if os.path.exists("/etc/debian_version"):
            info["distro"] = "debian"
            info["package_manager"] = "apt"
        elif os.path.exists("/etc/redhat-release"):
            info["distro"] = "rhel"
            # 检测 dnf vs yum
            info["package_manager"] = "dnf" if shutil.which("dnf") else "yum"
        elif os.path.exists("/etc/arch-release"):
            info["distro"] = "arch"
            info["package_manager"] = "pacman"
        elif os.path.exists("/etc/SuSE-release"):
            info["distro"] = "suse"
            info["package_manager"] = "zypper"
        elif os.path.exists("/etc/harmonyos"):
            info["distro"] = "harmonyos"
            info["package_manager"] = "ohpm"

    # 工具链检测
    try:
        result = subprocess.run(["node", "--version"], capture_output=True, text=True, timeout=5)
        info["node_version"] = result.stdout.strip()
    except Exception:
        pass

    info["has_git"] = shutil.which("git") is not None

    return info


def print_detection_report(info: dict):
    """打印环境检测报告"""
    print("\n" + "=" * 60)
    print("  🖥️  National Air ── 环境检测报告")
    print("=" * 60)
    print(f"  操作系统:     {info['system']} ({info['machine']})")
    if info["distro"] != "unknown":
        print(f"  发行版:       {info['distro']}")
    if info["is_wsl"]:
        print(f"  📌 WSL 环境")
    print(f"  包管理器:     {info['package_manager']}")
    print(f"  Python:       {info['python_version']}")
    print(f"  Node.js:      {info['node_version'] or '未安装 ❌'}")
    print(f"  Git:          {'已安装 ✅' if info['has_git'] else '未安装 ❌'}")
    print("=" * 60 + "\n")


# ──────────────────────────────────────────────────────
# 依赖检查与安装
# ──────────────────────────────────────────────────────

def check_dependencies(info: dict) -> list[str]:
    """检查缺失的依赖"""
    missing = []
    py_major = int(info["python_version"].split(".")[0])
    py_minor = int(info["python_version"].split(".")[1])

    if py_major < 3 or (py_major == 3 and py_minor < 9):
        missing.append("python3.9+")
    if not info["node_version"]:
        missing.append("nodejs")
    if not info["has_git"]:
        missing.append("git")

    return missing


def install_dependencies_linux(info: dict, missing: list[str]):
    """Linux 安装依赖"""
    pm = info["package_manager"]
    install_cmds = {
        "apt": ["sudo", "apt", "install", "-y"],
        "dnf": ["sudo", "dnf", "install", "-y"],
        "yum": ["sudo", "yum", "install", "-y"],
        "pacman": ["sudo", "pacman", "-S", "--noconfirm"],
        "zypper": ["sudo", "zypper", "install", "-y"],
    }

    packages = {
        "python3.9+": ["python3", "python3-pip", "python3-venv"],
        "nodejs": ["nodejs", "npm"],
        "git": ["git"],
    }

    if pm not in install_cmds:
        log(f"不支持的包管理器: {pm}", "ERROR")
        print(f"❌ 请手动安装依赖: {', '.join(missing)}")
        return False

    pkgs_to_install = []
    for dep in missing:
        if dep in packages:
            pkgs_to_install.extend(packages[dep])

    # 添加编译工具
    pkgs_to_install.append("build-essential" if pm == "apt" else "base-devel")

    cmd = install_cmds[pm] + pkgs_to_install
    log(f"安装依赖: {' '.join(cmd)}")
    
    if confirm(f"即将执行: {' '.join(cmd)}"):
        run(cmd)
        return True
    return False


def install_dependencies_macos(missing: list[str]):
    """macOS 安装依赖"""
    if not shutil.which("brew"):
        log("Homebrew 未安装", "WARN")
        if confirm("安装 Homebrew?"):
            run(["/bin/bash", "-c",
                 "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"])

    brew_pkgs = []
    for dep in missing:
        if dep == "python3.9+":
            brew_pkgs.append("python@3.12")
        elif dep == "nodejs":
            brew_pkgs.append("node")
        elif dep == "git":
            brew_pkgs.append("git")

    if brew_pkgs:
        cmd = ["brew", "install"] + brew_pkgs
        log(f"安装依赖: {' '.join(cmd)}")
        if confirm(f"即将执行: {' '.join(cmd)}"):
            run(cmd)


# ──────────────────────────────────────────────────────
# OpenClaw 安装
# ──────────────────────────────────────────────────────

def install_openclaw():
    """安装 OpenClaw 核心"""
    if OPENCLAW_HOME.exists():
        log(f"OpenClaw 已存在于 {OPENCLAW_HOME}", "OK")
        if confirm("重新安装 OpenClaw（将更新到最新版）?"):
            run(["git", "pull"], check=True)
        else:
            print("✅ 使用现有 OpenClaw")
            return True

    # 克隆仓库
    log("克隆 OpenClaw 仓库...")
    try:
        result = subprocess.run(
            ["git", "clone", OPENCLAW_REPO, str(OPENCLAW_HOME)],
            capture_output=True, text=True, timeout=120
        )
        if result.returncode != 0:
            log(f"克隆失败: {result.stderr}", "ERROR")
            return False
    except Exception as e:
        log(f"克隆异常: {e}", "ERROR")
        return False

    # 创建虚拟环境
    log("创建 Python 虚拟环境...")
    venv_path = OPENCLAW_HOME / ".venv"
    run([sys.executable, "-m", "venv", str(venv_path)])

    # 安装 Python 依赖
    log("安装 Python 依赖...")
    pip = str(venv_path / "bin" / "pip") if sys.platform != "win32" else str(venv_path / "Scripts" / "pip")
    run([pip, "install", "-r", str(OPENCLAW_HOME / "requirements.txt")])

    # 安装 Node.js 依赖
    log("安装 Node.js 依赖...")
    run(["npm", "install"], cwd=str(OPENCLAW_HOME))

    log("OpenClaw 安装完成 ✅", "OK")
    return True


# ──────────────────────────────────────────────────────
# 配置管理
# ──────────────────────────────────────────────────────

def setup_env_file():
    """配置 .env 文件"""
    os.makedirs(ENV_FILE.parent, exist_ok=True)

    env_vars = {
        "OPENAI_API_KEY": "OpenAI API Key (可选)",
        "ANTHROPIC_API_KEY": "Anthropic Claude API Key (可选)",
        "DEEPSEEK_API_KEY": "DeepSeek API Key (可选)",
        "ZHIPU_API_KEY": "智谱 GLM API Key (可选)",
        "DASHSCOPE_API_KEY": "阿里云通义千问 API Key (可选)",
        "BAIDU_API_KEY": "百度文心一言 API Key (可选)",
    }

    print("\n📝 配置 API 密钥（直接回车跳过）")
    print("  密钥将安全存储在 ~/.openclaw/.env (权限 600)\n")

    with open(ENV_FILE, "w") as f:
        f.write("# National Air ── API Key 配置文件\n")
        f.write(f"# 生成时间: {datetime.now().isoformat()}\n\n")

        for key, desc in env_vars.items():
            value = input(f"  {desc}: ").strip()
            if value:
                f.write(f"{key}={value}\n")

    # 设置权限
    os.chmod(ENV_FILE, 0o600)
    log(f"API 密钥已保存至 {ENV_FILE} (权限 600)", "OK")


def register_agent_in_openclaw():
    """在 OpenClaw 中注册 National Air Agent"""
    if not OPENCLAW_CONFIG.exists():
        log(f"OpenClaw 配置不存在: {OPENCLAW_CONFIG}", "WARN")
        print("⚠️  OpenClaw 尚未初始化，跳过 Agent 注册")
        return

    with open(OPENCLAW_CONFIG, "r") as f:
        config = json.load(f)

    # 确保 agents 存在
    if "agents" not in config:
        config["agents"] = {"defaults": {}, "list": []}

    # 检查是否已注册
    existing_ids = [a.get("id") for a in config["agents"].get("list", [])]
    if "national-air" in existing_ids:
        log("National Air Agent 已注册", "OK")
        return

    # 添加 National Air agent
    national_air_agent = {
        "id": "national-air",
        "name": "National Air",
        "systemPrompt": "你是一个名为 'National Air' 的全能 AI Agent...",
        "workspace": str(WORKSPACE / "national-air")
    }

    config["agents"]["list"].append(national_air_agent)

    # 写回
    with open(OPENCLAW_CONFIG, "w") as f:
        json.dump(config, f, indent=2, ensure_ascii=False)

    log("National Air Agent 注册成功 ✅", "OK")


# ──────────────────────────────────────────────────────
# 验证
# ──────────────────────────────────────────────────────

def run_verification():
    """运行验证测试"""
    print("\n" + "=" * 60)
    print("  🧪 运行验证测试...")
    print("=" * 60)

    tests = []

    # 1. Python 可用
    tests.append(("Python", shutil.which("python3") is not None))

    # 2. Node.js 可用
    if shutil.which("node"):
        result = subprocess.run(["node", "--version"], capture_output=True, text=True, timeout=5)
        tests.append(("Node.js", result.stdout.strip()))
    else:
        tests.append(("Node.js", False))

    # 3. Git 可用
    tests.append(("Git", shutil.which("git") is not None))

    # 4. OpenClaw 目录
    tests.append(("OpenClaw 目录", OPENCLAW_HOME.exists()))

    # 5. .env 文件
    if ENV_FILE.exists():
        mode = oct(os.stat(ENV_FILE).st_mode)[-3:]
        tests.append((".env 配置文件", f"存在 (权限 {mode})"))
    else:
        tests.append((".env 配置文件", False))

    # 打印结果
    for name, status in tests:
        if status:
            print(f"  ✅ {name}: {status if status is not True else '正常'}")
        else:
            print(f"  ❌ {name}: 未就绪")

    print("=" * 60 + "\n")
    return all(
        isinstance(status, bool) and status or isinstance(status, str)
        for _, status in tests
    )


# ──────────────────────────────────────────────────────
# 主流程
# ──────────────────────────────────────────────────────

def main():
    print(f"\n  ✈️  National Air v{VERSION} ── 全能 AI 安装代理")
    print("  " + "─" * 40)
    print("  融合 Claude + Hermes + OpenClaw + 国内外大模型\n")

    # Parse args
    args = set(sys.argv[1:])
    if "--help" in args or "-h" in args:
        print(__doc__)
        return

    # Step 1: 检测环境
    print("📡 检测系统环境...")
    info = detect_os()
    print_detection_report(info)

    if "--detect" in args:
        return

    # Step 2: 检查依赖
    missing = check_dependencies(info)
    if missing:
        print(f"⚠️  缺少依赖: {', '.join(missing)}")
        if "--auto" not in args and not confirm("安装缺失的依赖?"):
            print("❌ 安装取消")
            return

        if info["system"] == "linux":
            install_dependencies_linux(info, missing)
        elif info["system"] == "darwin":
            install_dependencies_macos(missing)
        elif info["system"] == "windows":
            print("⚠️  Windows 请使用 PowerShell 脚本: Install-NationalAir.ps1")
        else:
            print(f"⚠️  不支持的平台: {info['system']}，请手动安装依赖")
    else:
        print("✅ 所有依赖已就绪\n")

    # Step 3: 安装 OpenClaw
    if "--auto" in args or confirm("安装/更新 OpenClaw?"):
        if not install_openclaw():
            print("❌ OpenClaw 安装失败，请查看日志")
            return

    # Step 4: 配置
    if "--auto" not in args:
        if ENV_FILE.exists():
            log(".env 已存在，跳过", "OK")
            if confirm("重新配置 API 密钥?"):
                setup_env_file()
        else:
            setup_env_file()

    # Step 5: 注册 Agent
    register_agent_in_openclaw()

    # Step 6: 验证
    print("\n🧪 验证安装...")
    success = run_verification()

    if success:
        print("\n" + "🎉" * 20)
        print("  ✈️  National Air 安装完成！")
        print("  你现在可以：")
        print("    1. 启动 OpenClaw: openclaw gateway start")
        print("    2. 查看状态:     openclaw gateway status")
        print("    3. 开始对话:     通过飞书/命令行使用 National Air")
        print("\n  问题反馈: 查看日志 → " + str(LOG_FILE))
        print("  " + "🎉" * 20 + "\n")
    else:
        print("\n⚠️  部分验证未通过。查看日志: " + str(LOG_FILE))


if __name__ == "__main__":
    main()
