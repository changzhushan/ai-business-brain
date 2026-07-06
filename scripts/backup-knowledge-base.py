import os, sys, zipfile, json, shutil, time

# 确定项目根目录（脚本所在目录的上级）
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
PROJECT_ROOT = os.path.dirname(SCRIPT_DIR)
BACKUP_DIR = os.path.join(PROJECT_ROOT, "data", "backups")
LOG_DIR = os.path.join(PROJECT_ROOT, "logs")
TEMP_DIR = os.path.join(BACKUP_DIR, "backup-data")
ZIP_PATH = os.path.join(BACKUP_DIR, "backup-latest.zip")
MANIFEST_FILE = os.path.join(BACKUP_DIR, "manifest.json")
LOG_FILE = os.path.join(LOG_DIR, "backup.log")

os.makedirs(BACKUP_DIR, exist_ok=True)
os.makedirs(LOG_DIR, exist_ok=True)

def log(msg, level="INFO"):
    ts = time.strftime("%Y-%m-%d %H:%M:%S")
    line = f"[{ts}] [{level}] {msg}"
    with open(LOG_FILE, "a", encoding="utf-8") as f:
        f.write(line + "\n")
    if level == "ERROR": print(f"\033[31m{msg}\033[0m")
    elif level == "WARN": print(f"\033[33m{msg}\033[0m")
    else: print(f"\033[90m{msg}\033[0m")

print(f"\n\033[36m=== 知识库定期备份（最新） ===\033[0m")
print(f"时间: {time.strftime('%Y-%m-%d %H:%M:%S')}")
print(f"源目录: {PROJECT_ROOT}\n")

log("开始备份知识库")

# 清理旧备份
for p in [ZIP_PATH, TEMP_DIR]:
    if os.path.exists(p):
        if os.path.isdir(p) and not os.path.islink(p): shutil.rmtree(p)
        else: os.remove(p)
        log("已删除旧备份")

os.makedirs(TEMP_DIR, exist_ok=True)

EXCLUDE_DIRS = {"node_modules", "__pycache__", ".git", "target", "data/backups", "data/backups/backup-data"}

start = time.time()
copied = 0
total_size = 0
for root, dirs, files in os.walk(PROJECT_ROOT):
    dirs[:] = [d for d in dirs if d not in EXCLUDE_DIRS]
    rel_root = os.path.relpath(root, PROJECT_ROOT)
    for fname in files:
        src = os.path.join(root, fname)
        dst = os.path.join(TEMP_DIR, rel_root, fname)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.copy2(src, dst)
        copied += 1
        total_size += os.path.getsize(src)

elapsed = time.time() - start
log(f"复制完成: {copied} 个文件, {total_size/1024/1024:.2f} MB, 耗时 {elapsed:.1f}s")

log("正在压缩...")
start = time.time()
with zipfile.ZipFile(ZIP_PATH, "w", zipfile.ZIP_DEFLATED) as zf:
    for root, dirs, files in os.walk(TEMP_DIR):
        for fname in files:
            fp = os.path.join(root, fname)
            arcname = os.path.relpath(fp, BACKUP_DIR)
            zf.write(fp, arcname)

zip_size = os.path.getsize(ZIP_PATH)
compress_elapsed = time.time() - start
log(f"压缩完成: {zip_size/1024/1024:.2f} MB, 耗时 {compress_elapsed:.1f}s")

# 创建 latest 快捷方式（用mklink代替symlink避免权限问题）
latest_link = os.path.join(BACKUP_DIR, "latest")
if os.path.islink(latest_link) or os.path.exists(latest_link):
    if os.path.islink(latest_link): os.unlink(latest_link)
    elif os.path.isdir(latest_link): shutil.rmtree(latest_link)
try:
    os.symlink(TEMP_DIR, latest_link)
except:
    # 权限不足时用目录复制替代
    log("symlink权限不足，使用目录复制", "WARN")
    if os.path.exists(latest_link): shutil.rmtree(latest_link)
    shutil.copytree(TEMP_DIR, latest_link)

date_str = time.strftime("%Y-%m-%d %H:%M:%S")
manifest = {"backupName": "backup-latest", "createdAt": date_str, "fileCount": copied, "totalSizeMB": round(total_size/1024/1024, 2), "compressedSizeMB": round(zip_size/1024/1024, 2)}

history = []
if os.path.exists(MANIFEST_FILE):
    try:
        with open(MANIFEST_FILE, "r", encoding="utf-8") as f: history = json.load(f).get("history", [])
    except: pass

history.append({"time": date_str, "files": copied, "sizeMB": round(total_size/1024/1024, 2), "compressedMB": round(zip_size/1024/1024, 2)})
if len(history) > 5: history = history[-5:]
manifest["history"] = history

with open(MANIFEST_FILE, "w", encoding="utf-8") as f: json.dump(manifest, f, indent=2, ensure_ascii=False)

ratio = round((1 - zip_size / total_size) * 100, 1)
print(f"\n\033[32m✅ 备份完成\033[0m")
print(f"   文件数: {copied}")
print(f"   原始大小: {total_size/1024/1024:.2f} MB")
print(f"   压缩大小: {zip_size/1024/1024:.2f} MB (压缩比 {ratio}%)")
print(f"   备份位置: {ZIP_PATH}")
