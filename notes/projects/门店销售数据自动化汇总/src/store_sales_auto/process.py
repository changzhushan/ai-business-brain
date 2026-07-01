# ============================================================
# 数据处理模块
# 多维汇总 + 利润计算
# ============================================================

import pandas as pd
import logging

logger = logging.getLogger(__name__)


def aggregate_sales(df):
    """
    按门店、品类、日期多维汇总
    
    参数:
        df: 原始销售数据 DataFrame
    
    返回:
        DataFrame: 汇总后的数据
    """
    if df.empty:
        return pd.DataFrame()
    
    # 确保日期列为 datetime
    df["日期"] = pd.to_datetime(df["日期"], errors="coerce")
    
    # 多维汇总
    grouped = df.groupby(["门店", "品类", "日期"]).agg(
        销量=("数量", "sum"),
        销售额=("销售额", "sum"),
        平均单价=("单价", "mean"),
        成本=("成本", "sum"),
        订单数=("数量", "count"),
    ).reset_index()
    
    # 计算平均单价
    grouped["平均单价"] = grouped["销售额"] / grouped["销量"]
    
    logger.info(f"汇总完成: {len(grouped)} 条记录")
    return grouped


def calculate_profit(df):
    """
    计算利润指标
    
    参数:
        df: 汇总数据 DataFrame
    
    返回:
        DataFrame: 带利润指标的数据
    """
    if df.empty:
        return df
    
    # 毛利 = 销售额 - 成本
    df["毛利"] = df["销售额"] - df["成本"]
    
    # 毛利率 = 毛利 / 销售额
    df["毛利率"] = df.apply(
        lambda row: row["毛利"] / row["销售额"] if row["销售额"] > 0 else 0,
        axis=1
    )
    
    # 每单平均销售额
    df["平均每单"] = df["销售额"] / df["订单数"]
    
    logger.info("利润计算完成")
    return df
