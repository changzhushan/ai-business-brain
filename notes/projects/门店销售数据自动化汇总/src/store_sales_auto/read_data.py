# ============================================================
# 数据读取模块
# 读取各门店 Excel 销售数据并统一格式
# ============================================================

import pandas as pd
import logging
from pathlib import Path

logger = logging.getLogger(__name__)


def load_store_data(stores_config):
    """
    读取所有门店的销售数据
    
    参数:
        stores_config: dict, 门店配置 {store_key: {"path": "...", "name": "..."}}
    
    返回:
        DataFrame: 合并后的所有门店数据
    """
    all_frames = []
    
    for store_key, store_info in stores_config.items():
        file_path = store_info.get("path", "")
        store_name = store_info.get("name", store_key)
        
        if not file_path:
            logger.warning(f"{store_name}: 未配置文件路径，跳过")
            continue
        
        full_path = Path(file_path)
        if not full_path.exists():
            logger.warning(f"{store_name}: 文件不存在 {file_path}，跳过")
            continue
        
        try:
            # 读取 Excel
            df = pd.read_excel(full_path, engine="openpyxl")
            
            # 添加门店列
            df["门店"] = store_name
            
            # 标准化字段名（假设输入字段：日期、品类、数量、单价、成本）
            expected_cols = {"日期", "品类", "数量", "单价", "成本"}
            if not expected_cols.issubset(set(df.columns)):
                logger.warning(
                    f"{store_name}: 字段不完整，期望 {expected_cols}，实际 {set(df.columns)}"
                )
                # 尝试自动映射
                df = _standardize_columns(df)
            
            # 计算销售额
            df["销售额"] = df["数量"] * df["单价"]
            
            all_frames.append(df)
            logger.info(f"{store_name}: 读取 {len(df)} 条记录")
            
        except Exception as e:
            logger.error(f"{store_name}: 读取失败 - {e}")
    
    if not all_frames:
        logger.error("没有成功读取任何门店数据")
        return pd.DataFrame()
    
    result = pd.concat(all_frames, ignore_index=True)
    logger.info(f"合并完成，共 {len(result)} 条记录")
    return result


def _standardize_columns(df):
    """尝试标准化列名"""
    col_map = {}
    for col in df.columns:
        col_lower = col.lower().strip()
        if "日期" in col_lower or "date" in col_lower:
            col_map[col] = "日期"
        elif "品类" in col_lower or "category" in col_lower or "商品" in col_lower:
            col_map[col] = "品类"
        elif "数量" in col_lower or "qty" in col_lower or "quantity" in col_lower:
            col_map[col] = "数量"
        elif "单价" in col_lower or "price" in col_lower or "售价" in col_lower:
            col_map[col] = "单价"
        elif "成本" in col_lower or "cost" in col_lower:
            col_map[col] = "成本"
    
    if col_map:
        df = df.rename(columns=col_map)
    
    return df
