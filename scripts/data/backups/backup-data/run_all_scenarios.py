import numpy as np
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
import csv
import sys
sys.path.insert(0, r'E:\Business woark\Ai business brain\scripts')
from stock_calculus_analysis import (
    StockCalculusAnalyzer, CalculusChart,
    SignalScorer, TradeSignalBacktester
)

# ---- 内置行情模拟器 ----
def bull_market(days=100, start_price=50, noise=0.02):
    t = np.linspace(0, days, days)
    trend = 0.15 * t
    noise_arr = np.random.normal(0, noise * start_price, days)
    seasonal = 2 * np.sin(2 * np.pi * t / 20)
    price = start_price + trend + noise_arr + seasonal
    return np.maximum(price, start_price * 0.8)

def bear_market(days=100, start_price=50, noise=0.025):
    t = np.linspace(0, days, days)
    trend = -0.12 * t
    noise_arr = np.random.normal(0, noise * start_price, days)
    seasonal = 1.5 * np.sin(2 * np.pi * t / 15)
    price = start_price + trend + noise_arr + seasonal
    return np.maximum(price, start_price * 0.5)

def sideways_market(days=100, start_price=50, noise=0.02):
    t = np.linspace(0, days, days)
    noise_arr = np.random.normal(0, noise * start_price, days)
    seasonal = 3 * np.sin(2 * np.pi * t / 15)
    return start_price + noise_arr + seasonal

def v_shaped(days=100, start_price=50):
    t = np.linspace(0, days, days)
    price = np.zeros(days)
    mask1 = t <= days * 0.3
    price[mask1] = start_price - 15 * (t[mask1] / (days * 0.3)) ** 1.5
    mask2 = (t > days * 0.3) & (t <= days * 0.4)
    price[mask2] = start_price - 15 + 2 * np.sin(t[mask2] * 2)
    mask3 = t > days * 0.4
    price[mask3] = (start_price - 13) + 20 * ((t[mask3] - days * 0.4) / (days * 0.6)) ** 1.2
    return price

def double_top(days=100, start_price=50):
    t = np.linspace(0, days, days)
    price = np.zeros(days)
    mask1 = t <= days * 0.3
    price[mask1] = start_price + 10 * np.sin(np.pi * t[mask1] / (days * 0.3))
    mask2 = (t > days * 0.3) & (t <= days * 0.5)
    price[mask2] = start_price + 10 - 12 * ((t[mask2] - days * 0.3) / (days * 0.2))
    mask3 = (t > days * 0.5) & (t <= days * 0.7)
    price[mask3] = (start_price - 2) + 8 * np.sin(np.pi * (t[mask3] - days * 0.5) / (days * 0.2))
    mask4 = t > days * 0.7
    price[mask4] = (start_price + 6) - 15 * ((t[mask4] - days * 0.7) / (days * 0.3))
    return price

np.random.seed(42)
output_dir = r'E:\Business woark\Ai business brain\notes'

scenarios = [
    (bull_market, 'bull_market', 100, '牛市'),
    (bear_market, 'bear_market', 100, '熊市'),
    (sideways_market, 'sideways_market', 100, '震荡市'),
    (v_shaped, 'v_shaped', 100, 'V型反转'),
    (double_top, 'double_top', 100, '双顶形态'),
]

print('=' * 60)
print('全场景演示：5种市场行情')
print('=' * 60)

for func, name, days, cname in scenarios:
    prices = func(days)
    analyzer = StockCalculusAnalyzer(
        prices=prices, dt=1.0, method='savgol',
        savgol_window=min(15, days // 5)
    )
    results = analyzer.analyze(tolerance=0.12)
    results['scenario_cn'] = cname
    
    # 评分
    scorer = SignalScorer()
    for pk in results.get('peaks', []):
        pk['score'] = scorer.score_peak(pk, prices)
        pk['classify'] = scorer.classify_signal(pk['score'])
    for vl in results.get('valleys', []):
        vl['score'] = scorer.score_valley(vl, prices)
        vl['classify'] = scorer.classify_signal(vl['score'])
    
    # Chart
    chart = CalculusChart(figsize=(16, 14))
    chart.plot(
        price=results['prices'],
        time_labels=[str(i) for i in range(len(prices))],
        peaks=results.get('peaks', []),
        valleys=results.get('valleys', []),
        inflections=results.get('inflections', []),
        derivatives=analyzer.deriv,
        output_path=f'{output_dir}/calculus_{name}.png'
    )
    
    # CSV
    csv_path = f'{output_dir}/calculus_{name}.csv'
    with open(csv_path, 'w', newline='', encoding='utf-8-sig') as f:
        w = csv.writer(f)
        w.writerow(['指标', '值'])
        w.writerow(['行情类型', cname])
        w.writerow(['数据点数', len(prices)])
        w.writerow(['最低价', f'{results["statistics"]["price_min"]:.2f}'])
        w.writerow(['最高价', f'{results["statistics"]["price_max"]:.2f}'])
        w.writerow(['波峰数量', len(results.get('peaks', []))])
        w.writerow(['波谷数量', len(results.get('valleys', []))])
        w.writerow(['拐点数量', len(results.get('inflections', []))])
        w.writerow([])
        w.writerow(['--- 波峰详情 ---', ''])
        w.writerow(['序号', '索引', '价格', 'DP', 'D2P', '评分', '强度'])
        for idx, pk in enumerate(results.get('peaks', []), 1):
            w.writerow([idx, pk['index'], f'{pk["price"]:.2f}', f'{pk.get("dp",0):.6f}', f'{pk.get("d2p",0):.6f}', pk.get('score',0), pk.get('classify','')])
        w.writerow([])
        w.writerow(['--- 波谷详情 ---', ''])
        w.writerow(['序号', '索引', '价格', 'DP', 'D2P', '评分', '强度'])
        for idx, vl in enumerate(results.get('valleys', []), 1):
            w.writerow([idx, vl['index'], f'{vl["price"]:.2f}', f'{vl.get("dp",0):.6f}', f'{vl.get("d2p",0):.6f}', vl.get('score',0), vl.get('classify','')])
    
    # Backtest
    if results.get('peaks') or results.get('valleys'):
        all_sigs = TradeSignalBacktester.generate_signals(results.get('peaks', []), results.get('valleys', []))
        bt_report = TradeSignalBacktester.backtest(prices, all_sigs, min_score=40)
        TradeSignalBacktester.print_report(bt_report, cname)
    
    print(f'  [{cname}] 波峰:{len(results.get("peaks",[]))} 波谷:{len(results.get("valleys",[]))} -> {name}.png/csv')
    print()

print('=' * 60)
print('全部完成！图表和CSV已保存到 notes/ 目录')
print('=' * 60)
