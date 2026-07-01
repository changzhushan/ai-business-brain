# PanguAgent Windows 安装脚本
# 适用于 Windows 10/11 (x64/ARM64)

param(
    [ValidateSet('Community', 'Professional', 'Enterprise')]
    [string] = 'Community',
    
    [switch],
    [switch],
    [string]
)

Continue = 'Stop'

# 颜色配置
 = @{
    Primary = 'Orange'
    Success = 'Green'
    Warning = 'Yellow'
    Error = 'Red'
    Info = 'Cyan'
}

function Write-Primary { param() Write-Host  -ForegroundColor .Primary }
function Write-Success { param() Write-Host  -ForegroundColor .Success }
function Write-Warning-Custom { param() Write-Host  -ForegroundColor .Warning }
function Write-Error-Custom { param() Write-Host  -ForegroundColor .Error }
function Write-Info { param() Write-Host  -ForegroundColor .Info }

# 环境检查
function Test-Environment {
    Write-Primary '=== PanguAgent Windows Installer ==='
    Write-Info ''
    
    if (-not ) {
        Write-Info 'Checking system compatibility...'
         = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
         = [int].CurrentBuildNumber
        
        if ( -lt 19041) {
            Write-Error-Custom 'Error: Requires Windows 10 version 2004 (build 19041) or higher'
            exit 1
        }
        Write-Success 'OK: OS version meets requirements'
        
         = Get-PSDrive -LiteralPath 'C:'
         = [math]::Round(.Free / 1GB, 2)
        if ( -lt 5) {
            Write-Warning-Custom 'Warning: Low disk space (need at least 5GB)'
        } else {
            Write-Success "OK: Disk space sufficient ( GB available)"
        }
        
         = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 2)
        if ( -lt 4) {
            Write-Warning-Custom 'Warning: Low memory (need at least 4GB RAM)'
        } else {
            Write-Success "OK: Memory sufficient ( GB)"
        }
    }
    Write-Info ''
}

# 安装 Rust
function Install-Rust {
    Write-Info 'Checking Rust toolchain...'
     = Get-Command rustc -ErrorAction SilentlyContinue
    if () {
         = rustc --version
        Write-Success "OK: Rust installed: "
    } else {
        Write-Info 'Installing Rust toolchain...'
        try {
            Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile 'C:\Users\Administrator\AppData\Local\Temp\rustup-init.exe' -ErrorAction Stop
            Start-Process -FilePath 'C:\Users\Administrator\AppData\Local\Temp\rustup-init.exe' -ArgumentList '--default-toolchain=stable','--no-modify-path','-y' -Wait -ErrorAction Stop
            Write-Success 'OK: Rust toolchain installed'
        } catch {
            Write-Error-Custom "Error: Rust installation failed - "
            exit 1
        }
    }
}

# 构建项目
function Build-Project {
    Write-Info 'Building PanguAgent...'
    try {
        if (-not ) {
             = Join-Path C:\Program Files 'PanguAgent'
        }
        
         = Join-Path  '..'
         = Join-Path  'Cargo.toml'
        
        Push-Location 
        cargo build --release --manifest-path  --workspace
        Pop-Location
        
        if ( -ne 0) {
            throw 'Build failed'
        }
        
        Write-Success 'Build successful'
        
        if (Test-Path ) {
            Remove-Item  -Recurse -Force -ErrorAction SilentlyContinue
        }
        New-Item -ItemType Directory -Path  -Force | Out-Null
        
        Copy-Item (Join-Path  'target\release\pangu*.exe')  -Force -ErrorAction SilentlyContinue
        
        Write-Success "Files copied to: "
    } catch {
        Write-Error-Custom "Error: Build failed - "
        exit 1
    }
}

# 创建快捷方式
function Create-Shortcuts {
    Write-Info 'Creating Start Menu shortcuts...'
     = New-Object -ComObject WScript.Shell
     = [Environment]::GetFolderPath('StartMenu')
    
     = .CreateShortcut("\PanguAgent CLI.lnk")
    .TargetPath = Join-Path  'pangu-cli.exe'
    .WorkingDirectory = 
    .Save()
    
    Write-Success 'Shortcuts created'
}

# 主安装流程
function Main {
    Test-Environment
    Install-Rust
    Build-Project
    Create-Shortcuts
    
    Write-Primary ''
    Write-Success '=== Installation Complete ==='
    Write-Info "Install path: "
    Write-Info "Run 'pangu' to start CLI mode"
    Write-Info "Visit https://pangu-agent.dev for more info"
}

Main