# ============================================================
# 门店销售数据自动化汇总系统
# 主入口脚本
# 作者：AI Business Brain (fullstack-dev Agent)
# 日期：2026-06-26
# ============================================================

import os
import sys
import logging
import yaml
from pathlib import Path
from datetime import datetime

# 添加项目根目录到路径
PROJECT_ROOT = Path(__file__).parent.resolve()
sys.path.insert(0, str(PROJECT_ROOT))

from store_sales_auto.read_data import load_store_data
from store_sales_auto.process import aggregate_sales, calculate_profit
from store_sales_auto.report import generate_charts, export_summary
from store_sales_auto.email_send import send_daily_report

# 配置日志
logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(message)s",
    datefmt="%Y-%m-%d %H:%M:%S"
)
logger = logging.getLogger(__name__)


def load_config(config_path=None):
    """加载配置文件"""
    if config_path is None:
        config_path = PROJECT_ROOT / "config" / "settings.yaml"
    
    if not config_path.exists():
        logger.warning(f"配置文件不存在: {config_path}")
        logger.info("使用默认配置...")
        return get_default_config()
    
    with open(config_path, "r", encoding="utf-8") as f:
        config = yaml.safe_load(f)
    
    logger.info(f"配置加载成功: {config_path}")
    return config


def get_default_config():
    """默认配置"""
    return {
        "stores": {
            "store_a": {"path": "data/store_a_sales.xlsx", "name": "A店"},
            "store_b": {"path": "data/store_b_sales.xlsx", "name": "B店"},
            "store_c": {"path": "data/store_c_sales.xlsx", "name": "C店"},
            "store_d": {"path": "data/store_d_sales.xlsx", "name": "D店"},
            "store_e": {"path": "data/store_e_sales.xlsx", "name": "E店"},
        },
        "output": {
            "summary_excel": "output/summary.xlsx",
            "charts_dir": "output/charts",
            "html_report": "output/daily-report.html",
        },
        "email": {
            "enabled": False,  # 默认关闭，需配置
            "smtp_server": "smtp.qq.com",
            "smtp_port": 465,
            "sender": "",
            "password": "",
            "receivers": [],
        },
        "schedule": {
            "hour": 22,
            "minute": 0,
        },
    }


def main():
    """主入口"""
    logger.info("=" * 50)
    logger.info("门店销售数据自动化汇总系统 - 启动")
    logger.info("=" * 50)
    
    start_time = datetime.now()
    
    try:
        # 1. 加载配置
        config = load_config()
        
        # 2. 读取所有门店数据
        logger.info("步骤 1/5: 读取门店销售数据...")
        all_data = load_store_data(config["stores"])
        if all_data.empty:
            logger.error("没有读取到任何数据，退出")
            sys.exit(1)
        logger.info(f"  共读取 {len(all_data)} 条销售记录")
        
        # 3. 数据处理与汇总
        logger.info("步骤 2/5: 数据处理与汇总...")
        aggregated = aggregate_sales(all_data)
        logger.info(f"  汇总完成，共 {len(aggregated)} 条汇总记录")
        
        # 4. 利润计算
        logger.info("步骤 3/5: 利润计算...")
        profit_data = calculate_profit(aggregated)
        total_profit = profit_data["毛利"].sum()
        logger.info(f"  总毛利: ¥{total_profit:,.2f}")
        
        # 5. 生成报表和图表
        logger.info("步骤 4/5: 生成报表和图表...")
        export_summary(profit_data, config["output"]["summary_excel"])
        charts = generate_charts(profit_data, config["output"]["charts_dir"])
        logger.info(f"  生成 {len(charts)} 张图表")
        
        # 6. 邮件推送（可选）
        if config["email"]["enabled"]:
            logger.info("步骤 5/5: 邮件推送...")
            send_daily_report(config, profit_data, charts)
        else:
            logger.info("步骤 5/5: 邮件推送已跳过（未启用）")
        
        elapsed = (datetime.now() - start_time).total_seconds()
        logger.info(f"✅ 全部完成！耗时 {elapsed:.1f} 秒")
        logger.info(f"📊 汇总报表: {config['output']['summary_excel']}")
        logger.info(f"📈 图表目录: {config['output']['charts_dir']}")
        
        return 0
        
    except FileNotFoundError as e:
        logger.error(f"文件未找到: {e}")
        logger.info("请检查数据文件路径是否正确")
        return 1
    except Exception as e:
        logger.error(f"执行失败: {e}", exc_info=True)
        return 1


if __name__ == "__main__":
    exit_code = main()
    sys.exit(exit_code)
