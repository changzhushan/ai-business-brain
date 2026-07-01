# ============================================================
# 报表生成模块
# 生成 Excel 汇总报表 + Matplotlib 可视化图表
# ============================================================

import pandas as pd
import matplotlib
matplotlib.use("Agg")  # 非交互式后端
import matplotlib.pyplot as plt
import logging
from pathlib import Path

logger = logging.getLogger(__name__)


def export_summary(df, output_path):
    """
    导出汇总报表为 Excel
    
    参数:
        df: 汇总数据 DataFrame
        output_path: 输出文件路径
    """
    output_dir = Path(output_path).parent
    output_dir.mkdir(parents=True, exist_ok=True)
    
    # 选择关键列导出
    cols_to_export = [
        "门店", "品类", "日期", "销量", "销售额", 
        "平均单价", "成本", "毛利", "毛利率", "订单数"
    ]
    available_cols = [c for c in cols_to_export if c in df.columns]
    
    df[available_cols].to_excel(output_path, index=False, engine="openpyxl")
    logger.info(f"汇总报表已导出: {output_path}")


def generate_charts(df, charts_dir):
    """
    生成可视化图表
    
    参数:
        df: 汇总数据 DataFrame
        charts_dir: 图表输出目录
    
    返回:
        list: 生成的图表文件路径
    """
    charts_dir = Path(charts_dir)
    charts_dir.mkdir(parents=True, exist_ok=True)
    
    chart_files = []
    
    if df.empty:
        logger.warning("数据为空，跳过图表生成")
        return chart_files
    
    # 设置中文字体
    plt.rcParams["font.sans-serif"] = ["SimHei", "Microsoft YaHei", "DejaVu Sans"]
    plt.rcParams["axes.unicode_minus"] = False
    
    # 图表 1: 各门店销售总额对比（柱状图）
    _plot_store_sales(df, charts_dir, "门店销售对比.png")
    chart_files.append(str(charts_dir / "门店销售对比.png"))
    
    # 图表 2: 品类占比（饼图）
    _plot_category_share(df, charts_dir, "品类占比.png")
    chart_files.append(str(charts_dir / "品类占比.png"))
    
    # 图表 3: 销售趋势（折线图）
    _plot_sales_trend(df, charts_dir, "销售趋势.png")
    chart_files.append(str(charts_dir / "销售趋势.png"))
    
    # 图表 4: 门店利润排行（横向条形图）
    _plot_profit_ranking(df, charts_dir, "利润排行.png")
    chart_files.append(str(charts_dir / "利润排行.png"))
    
    logger.info(f"生成 {len(chart_files)} 张图表")
    return chart_files


def _plot_store_sales(df, charts_dir, filename):
    """门店销售对比柱状图"""
    store_sales = df.groupby("门店")["销售额"].sum().sort_values(ascending=False)
    
    fig, ax = plt.subplots(figsize=(10, 6))
    bars = ax.bar(store_sales.index, store_sales.values, color="#2563EB")
    
    ax.set_title("各门店销售总额对比", fontsize=14, fontweight="bold")
    ax.set_xlabel("门店")
    ax.set_ylabel("销售额 (¥)")
    
    # 在柱子上显示数值
    for bar, val in zip(bars, store_sales.values):
        ax.text(bar.get_x() + bar.get_width() / 2, bar.get_height() + 100,
                f"¥{val:,.0f}", ha="center", va="bottom", fontsize=9)
    
    plt.tight_layout()
    plt.savefig(charts_dir / filename, dpi=150)
    plt.close()


def _plot_category_share(df, charts_dir, filename):
    """品类占比饼图"""
    cat_sales = df.groupby("品类")["销售额"].sum().sort_values(ascending=False)
    top_n = min(8, len(cat_sales))
    cat_top = cat_sales.head(top_n)
    
    fig, ax = plt.subplots(figsize=(8, 8))
    wedges, texts, autotexts = ax.pie(
        cat_top.values,
        labels=cat_top.index,
        autopct="%1.1f%%",
        colors=plt.cm.Set3(range(top_n)),
        startangle=90,
    )
    
    ax.set_title("品类销售占比", fontsize=14, fontweight="bold")
    plt.tight_layout()
    plt.savefig(charts_dir / filename, dpi=150)
    plt.close()


def _plot_sales_trend(df, charts_dir, filename):
    """销售趋势折线图"""
    daily = df.groupby("日期")["销售额"].sum().sort_index()
    
    fig, ax = plt.subplots(figsize=(12, 5))
    ax.plot(daily.index, daily.values, marker="o", linewidth=2, color="#2563EB")
    ax.fill_between(daily.index, daily.values, alpha=0.1, color="#2563EB")
    
    ax.set_title("每日销售趋势", fontsize=14, fontweight="bold")
    ax.set_xlabel("日期")
    ax.set_ylabel("销售额 (¥)")
    plt.xticks(rotation=45)
    plt.tight_layout()
    plt.savefig(charts_dir / filename, dpi=150)
    plt.close()


def _plot_profit_ranking(df, charts_dir, filename):
    """门店利润排行"""
    profit = df.groupby("门店").agg(
        销售额=("销售额", "sum"),
        成本=("成本", "sum"),
    ).assign(毛利=lambda x: x["销售额"] - x["成本"])
    profit = profit.sort_values("毛利", ascending=True)
    
    fig, ax = plt.subplots(figsize=(10, 6))
    bars = ax.barh(profit.index, profit["毛利"], color="#16A34A")
    
    ax.set_title("门店利润排行", fontsize=14, fontweight="bold")
    ax.set_xlabel("毛利 (¥)")
    
    for bar, val in zip(bars, profit["毛利"].values):
        ax.text(val + 50, bar.get_y() + bar.get_height() / 2,
                f"¥{val:,.0f}", ha="left", va="center", fontsize=9)
    
    plt.tight_layout()
    plt.savefig(charts_dir / filename, dpi=150)
    plt.close()
