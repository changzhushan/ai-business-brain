# ============================================================
# 测试用例：门店销售数据自动化汇总系统
# 作者：qa-engineer Agent
# 日期：2026-06-26
# ============================================================

import unittest
import pandas as pd
import sys
from pathlib import Path

PROJECT_SRC = Path(__file__).parent.parent / "src"
sys.path.insert(0, str(PROJECT_SRC))

from store_sales_auto.process import aggregate_sales, calculate_profit


class TestDataProcessing(unittest.TestCase):
    """数据处理模块测试"""
    
    def setUp(self):
        self.sample_data = pd.DataFrame({
            "门店": ["A店", "A店", "B店", "B店", "C店"],
            "品类": ["汉堡", "可乐", "汉堡", "薯条", "可乐"],
            "日期": pd.to_datetime(["2026-06-25"] * 5),
            "数量": [10, 20, 15, 25, 30],
            "单价": [25.0, 8.0, 25.0, 10.0, 8.0],
            "成本": [15.0, 3.0, 15.0, 5.0, 3.0],
        })
        self.sample_data["销售额"] = self.sample_data["数量"] * self.sample_data["单价"]
    
    def test_aggregate_sales_not_empty(self):
        result = aggregate_sales(self.sample_data)
        self.assertFalse(result.empty)
    
    def test_aggregate_sales_count(self):
        result = aggregate_sales(self.sample_data)
        self.assertEqual(len(result), 5)
    
    def test_calculate_profit_fields(self):
        agg = aggregate_sales(self.sample_data)
        result = calculate_profit(agg)
        self.assertIn("毛利", result.columns)
        self.assertIn("毛利率", result.columns)
    
    def test_calculate_profit_value(self):
        agg = aggregate_sales(self.sample_data)
        result = calculate_profit(agg)
        first_row = result.iloc[0]
        expected_profit = first_row["销售额"] - first_row["成本"]
        self.assertAlmostEqual(first_row["毛利"], expected_profit, places=2)
    
    def test_empty_data_handled(self):
        empty_df = pd.DataFrame()
        self.assertTrue(aggregate_sales(empty_df).empty)
        self.assertTrue(calculate_profit(empty_df).empty)
    
    def test_negative_values_handled(self):
        neg_data = self.sample_data.copy()
        neg_data.loc[0, "销售额"] = -100
        result = calculate_profit(aggregate_sales(neg_data))
        self.assertFalse(result.empty)


class TestFullPipeline(unittest.TestCase):
    """集成测试"""
    
    def test_full_pipeline(self):
        df = pd.DataFrame({
            "门店": ["A店", "B店"],
            "品类": ["汉堡", "可乐"],
            "日期": pd.to_datetime(["2026-06-25", "2026-06-25"]),
            "数量": [10, 20],
            "单价": [25.0, 8.0],
            "成本": [15.0, 3.0],
        })
        df["销售额"] = df["数量"] * df["单价"]
        
        agg = aggregate_sales(df)
        profit = calculate_profit(agg)
        
        self.assertEqual(len(profit), 2)
        self.assertGreater(profit["毛利"].sum(), 0)
        self.assertGreater(profit["毛利率"].mean(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
