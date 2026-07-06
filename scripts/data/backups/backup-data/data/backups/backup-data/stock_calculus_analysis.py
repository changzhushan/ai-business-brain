# =============================================================================
# 微积分在股票K线分析中的应用
# =============================================================================
# 核心理念：
#   P(t)      -> 股价随时间变化的函数
#   P'(t)     -> 一阶导数 = 涨跌速度（正=涨，负=跌，绝对值=猛烈程度）
#   P''(t)    -> 二阶导数 = 涨跌加速度（正=加速涨/减速跌，负=减速涨/加速跌）
#   
# 极值判据：
#   波峰（卖点）: P'(t)=0 且 P''(t)<0  -> 涨不动了，该跑
#   波谷（买点）: P'(t)=0 且 P''(t)>0  -> 跌不动了，可以买
#   拐点:        P''(t)=0              -> 趋势转换
# =============================================================================

import numpy as np
import matplotlib.pyplot as plt
from scipy.signal import savgol_filter
from scipy.ndimage import gaussian_filter1d
import warnings
warnings.filterwarnings("ignore")

# 设置中文字体
plt.rcParams["font.sans-serif"] = ["SimHei", "Microsoft YaHei", "WenQuanYi Micro Hei"]
plt.rcParams["axes.unicode_minus"] = False


# ---------------------------------------------------------------------------
# 1. 数值微分模块
# ---------------------------------------------------------------------------

class NumericalDerivative:
    """
    数值微分计算器
    
    提供三种导数计算方法：
    - 中心差分法（推荐，精度 O(h²)）
    - Savitzky-Golay 滤波求导（平滑+求导一体，最适合金融数据）
    - 高斯平滑后差分（简单粗暴，适合噪声极大的数据）
    """
    
    def __init__(self, dt=1.0, method="savgol"):
        """
        参数:
            dt: 时间间隔（默认1，表示相邻K线的时间单位）
            method: 计算方法
                - "central": 中心差分法
                - "savgol":  Savitzky-Golay 滤波求导（推荐）
                - "gaussian": 高斯平滑后差分
        """
        self.dt = dt
        self.method = method
    
    def first_derivative(self, y):
        """计算一阶导数 dy/dt"""
        if self.method == "central":
            return self._central_diff(y)
        elif self.method == "savgol":
            return self._savgol_derivative(y, deriv=1)
        elif self.method == "gaussian":
            smoothed = gaussian_filter1d(y, sigma=2)
            return self._central_diff(smoothed)
        else:
            raise ValueError(f"未知方法: {self.method}")
    
    def second_derivative(self, y):
        """计算二阶导数 d²y/dt²"""
        if self.method == "central":
            n = len(y)
            d2 = np.zeros(n)
            d2[1:-1] = (y[2:] - 2*y[1:-1] + y[:-2]) / (self.dt ** 2)
            return d2
        elif self.method == "savgol":
            return self._savgol_derivative(y, deriv=2)
        elif self.method == "gaussian":
            smoothed = gaussian_filter1d(y, sigma=2)
            n = len(smoothed)
            d2 = np.zeros(n)
            d2[1:-1] = (smoothed[2:] - 2*smoothed[1:-1] + smoothed[:-2]) / (self.dt ** 2)
            return d2
        else:
            raise ValueError(f"未知方法: {self.method}")
    
    def _central_diff(self, y):
        """中心差分法：f'(x) ≈ [f(x+h) - f(x-h)] / (2h)"""
        n = len(y)
        dy = np.zeros(n)
        dy[1:-1] = (y[2:] - y[:-2]) / (2 * self.dt)
        dy[0] = (y[1] - y[0]) / self.dt       # 边界用向前差分
        dy[-1] = (y[-1] - y[-2]) / self.dt    # 边界用向后差分
        return dy
    
    def _savgol_derivative(self, y, deriv=1, window_length=11, polyorder=3):
        """
        Savitzky-Golay 滤波求导
        
        原理：在滑动窗口内用多项式拟合数据，然后对多项式求导。
        优点：同时完成平滑和求导，不会像先平滑再差分那样损失太多细节。
        
        参数:
            y: 输入数据
            deriv: 导数阶数（1=一阶，2=二阶）
            window_length: 窗口大小（必须为奇数，越大越平滑）
            polyorder: 多项式阶数
        """
        if window_length > len(y):
            window_length = len(y) if len(y) % 2 == 1 else len(y) - 1
        if window_length < 5:
            window_length = 5
        if polyorder >= window_length:
            polyorder = window_length - 1
        
        # scipy的savgol_filter要求window_length必须是奇数
        if window_length % 2 == 0:
            window_length += 1
            
        return np.gradient(savgol_filter(y, window_length=window_length, 
                                          polyorder=polyorder, 
                                          deriv=deriv, 
                                          delta=self.dt))


# ---------------------------------------------------------------------------
# 2. 极值检测模块
# ---------------------------------------------------------------------------

class ExtremumDetector:
    """
    极值检测器
    
    基于数值微分结果，检测股价的局部极大值（波峰）和局部极小值（波谷）。
    """
    
    def __init__(self, derivative_calculator: NumericalDerivative):
        self.deriv = derivative_calculator
    
    def find_peaks(self, price, tolerance=0.0):
        """
        寻找局部极大值点（波峰，潜在卖点）
        
        判据：P'(t) 由正变负（过零点且二阶导为负）
        """
        n = len(price)
        d1 = self.deriv.first_derivative(price)
        d2 = self.deriv.second_derivative(price)
        
        peaks = []
        peak_values = []
        peak_indices = []
        
        for i in range(1, n - 1):
            # 条件1: 一阶导数接近0（在容差范围内）
            if abs(d1[i]) <= tolerance:
                # 条件2: 二阶导数为负（确认是波峰）
                if d2[i] < 0:
                    peaks.append({
                        "index": i,
                        "price": price[i],
                        "time": i,
                        "first_deriv": d1[i],
                        "second_deriv": d2[i],
                        "signal": "SELL"
                    })
                    peak_values.append(price[i])
                    peak_indices.append(i)
        
        return peaks, peak_indices, peak_values
    
    def find_valleys(self, price, tolerance=0.0):
        """
        寻找局部极小值点（波谷，潜在买点）
        
        判据：P'(t) 由负变正（过零点且二阶导为正）
        """
        n = len(price)
        d1 = self.deriv.first_derivative(price)
        d2 = self.deriv.second_derivative(price)
        
        valleys = []
        valley_values = []
        valley_indices = []
        
        for i in range(1, n - 1):
            # 条件1: 一阶导数接近0
            if abs(d1[i]) <= tolerance:
                # 条件2: 二阶导数为正（确认是波谷）
                if d2[i] > 0:
                    valleys.append({
                        "index": i,
                        "price": price[i],
                        "time": i,
                        "first_deriv": d1[i],
                        "second_deriv": d2[i],
                        "signal": "BUY"
                    })
                    valley_values.append(price[i])
                    valley_indices.append(i)
        
        return valleys, valley_indices, valley_values
    
    def find_inflection_points(self, price):
        """
        寻找拐点（趋势转换点）
        
        判据：P''(t) 过零点（加速度方向改变）
        """
        n = len(price)
        d2 = self.deriv.second_derivative(price)
        
        inflections = []
        
        for i in range(1, n - 1):
            # 二阶导数符号变化
            if d2[i-1] * d2[i+1] < 0:
                inflections.append({
                    "index": i,
                    "price": price[i],
                    "acceleration_change": "positive_to_negative" if d2[i] > 0 else "negative_to_positive",
                    "interpretation": self._interpret_inflection(d2[i-1], d2[i+1])
                })
        
        return inflections
    
    def _interpret_inflection(self, d2_prev, d2_next):
        """解释拐点的金融含义"""
        if d2_prev > 0 and d2_next < 0:
            return "从加速涨转为减速涨（或从减速跌转为加速跌）"
        elif d2_prev < 0 and d2_next > 0:
            return "从减速涨转为加速涨（或从加速跌转为减速跌）"
        return "加速度方向改变"


# ---------------------------------------------------------------------------
# 3. 可视化模块
# ---------------------------------------------------------------------------

class CalculusChart:
    """
    微积分K线分析图表生成器
    
    生成包含4个子图的组合图表：
    1. 股价 + 极值标记
    2. 一阶导数（涨跌速度）
    3. 二阶导数（涨跌加速度）
    4. 综合信号面板
    """
    
    def __init__(self, figsize=(16, 14)):
        self.fig, self.axes = plt.subplots(4, 1, figsize=figsize, 
                                            gridspec_kw={"height_ratios": [3, 2, 2, 1]},
                                            sharex=True)
        self.fig.suptitle("微积分在股票K线分析中的应用", fontsize=16, fontweight="bold", y=0.98)
    
    def plot(self, price, time_labels, peaks, valleys, inflections, 
             derivatives: NumericalDerivative, output_path=None):
        """
        绘制完整的微积分分析图表
        
        参数:
            price: 股价数组
            time_labels: 时间标签数组
            peaks: 波峰列表
            valleys: 波谷列表
            inflections: 拐点列表
            derivatives: 数值微分计算器实例
            output_path: 输出图片路径（可选）
        """
        ax1, ax2, ax3, ax4 = self.axes
        n = len(price)
        x = np.arange(n)
        
        # ---- 子图1: 股价曲线 + 极值标记 ----
        ax1.plot(x, price, color="#2196F3", linewidth=1.5, label="收盘价 P(t)", zorder=3)
        ax1.fill_between(x, price, alpha=0.1, color="#2196F3")
        
        # 标记波峰（红色倒三角）
        if peaks:
            peak_idx = [p["index"] for p in peaks]
            peak_price = [p["price"] for p in peaks]
            ax1.scatter(peak_idx, peak_price, color="#F44336", marker="v", 
                       s=100, zorder=5, label="波峰 P'=0, P''<0 (卖点)")
        
        # 标记波谷（绿色正三角）
        if valleys:
            valley_idx = [v["index"] for v in valleys]
            valley_price = [v["price"] for v in valleys]
            ax1.scatter(valley_idx, valley_price, color="#4CAF50", marker="^",
                       s=100, zorder=5, label="波谷 P'=0, P''>0 (买点)")
        
        ax1.set_ylabel("价格 (元)", fontsize=11)
        ax1.legend(loc="upper left", fontsize=9)
        ax1.grid(True, alpha=0.3)
        ax1.set_title("① 股价曲线与极值点检测", fontsize=12, fontweight="bold")
        
        # ---- 子图2: 一阶导数（涨跌速度）----
        d1 = derivatives.first_derivative(price)
        ax2.plot(x, d1, color="#FF9800", linewidth=1.2, label="一阶导数 P'(t) 涨跌速度")
        ax2.axhline(y=0, color="#333", linestyle="--", linewidth=0.8, alpha=0.5)
        
        # 标注波峰波谷处的一阶导
        if peaks:
            for p in peaks:
                ax2.annotate(f"P'≈{p['first_deriv']:.4f}", 
                           xy=(p["index"], p["first_deriv"]), 
                           xytext=(5, 10), textcoords="offset points",
                           fontsize=8, color="#F44336")
        
        ax2.set_ylabel("P'(t)", fontsize=11)
        ax2.legend(loc="upper right", fontsize=9)
        ax2.grid(True, alpha=0.3)
        ax2.set_title("② 一阶导数 — 涨跌速度", fontsize=12, fontweight="bold")
        
        # ---- 子图3: 二阶导数（涨跌加速度）----
        d2 = derivatives.second_derivative(price)
        ax3.plot(x, d2, color="#9C27B0", linewidth=1.2, label="二阶导数 P''(t) 涨跌加速度")
        ax3.axhline(y=0, color="#333", linestyle="--", linewidth=0.8, alpha=0.5)
        
        # 填充区域：上方=加速涨/减速跌，下方=减速涨/加速跌
        ax3.fill_between(x, d2, 0, where=(d2 > 0), alpha=0.15, color="#4CAF50", 
                         label="加速涨 / 减速跌")
        ax3.fill_between(x, d2, 0, where=(d2 < 0), alpha=0.15, color="#F44336",
                         label="减速涨 / 加速跌")
        
        ax3.set_ylabel("P''(t)", fontsize=11)
        ax3.legend(loc="upper right", fontsize=8)
        ax3.grid(True, alpha=0.3)
        ax3.set_title("③ 二阶导数 — 涨跌加速度", fontsize=12, fontweight="bold")
        
        # ---- 子图4: 交易信号面板 ----
        signals = []
        for p in peaks:
            signals.append((p["index"], "SELL", "🔴 卖点"))
        for v in valleys:
            signals.append((v["index"], "BUY", "🟢 买点"))
        
        signal_x = [s[0] for s in signals]
        signal_y = [1 if s[1] == "BUY" else -1 for s in signals]
        signal_text = [s[2] for s in signals]
        
        if signal_x:
            ax4.scatter(signal_x, signal_y, c=["#4CAF50" if s=="BUY" else "#F44336" 
                                                for s in [signals[i][1] for i in range(len(signals))]], 
                       s=200, zorder=5)
            for i, txt in enumerate(signal_text):
                ax4.annotate(txt, (signal_x[i], signal_y[i]), 
                           textcoords="offset points", xytext=(0, 15 if signal_y[i]>0 else -20),
                           ha="center", fontsize=9, fontweight="bold")
        
        ax4.set_ylim(-1.5, 1.5)
        ax4.set_ylabel("信号", fontsize=11)
        ax4.set_xlabel("时间序列（交易日/分钟）", fontsize=11)
        ax4.set_title("④ 交易信号汇总", fontsize=12, fontweight="bold")
        ax4.grid(False)
        ax4.set_yticks([])
        
        # 调整布局
        plt.tight_layout(rect=[0, 0, 1, 0.96])
        
        if output_path:
            plt.savefig(output_path, dpi=150, bbox_inches="tight")
            print(f"✅ 图表已保存: {output_path}")
        
        # plt.show()  # 注释掉避免阻塞


# ---------------------------------------------------------------------------
# 4. 主分析引擎
# ---------------------------------------------------------------------------

class StockCalculusAnalyzer:
    """
    股票微积分分析主引擎
    
    用法:
        analyzer = StockCalculusAnalyzer(price_data, time_labels, method="savgol")
        results = analyzer.analyze()
        analyzer.plot(results)
    """
    
    def __init__(self, prices, time_labels=None, dt=1.0, method="savgol",
                 savgol_window=11, savgol_polyorder=3):
        """
        参数:
            prices: 价格数组（收盘价）
            time_labels: 时间标签（可选）
            dt: 时间间隔
            method: 数值微分方法
            savgol_window: Savitzky-Golay 窗口大小（越大越平滑，建议5-21的奇数）
            savgol_polyorder: Savitzky-Golay 多项式阶数（建议2-4）
        """
        self.prices = np.array(prices, dtype=float)
        self.time_labels = time_labels if time_labels else [str(i) for i in range(len(prices))]
        self.dt = dt
        self.n = len(prices)
        
        # 初始化数值微分器
        self.deriv = NumericalDerivative(dt=dt, method=method)
        # 调整SG参数
        self.deriv._savgol_derivative.__func__  # 确保方法存在
        
        # 初始化极值检测器
        self.detector = ExtremumDetector(self.deriv)
    
    def analyze(self, tolerance=0.001):
        """
        执行完整分析
        
        返回:
            dict: 包含价格统计、极值点、拐点、信号的完整分析结果
        """
        print("=" * 60)
        print("📊 微积分股票K线分析引擎")
        print("=" * 60)
        print(f"  数据点数: {self.n}")
        print(f"  价格范围: {self.prices.min():.2f} ~ {self.prices.max():.2f}")
        print(f"  数值方法: {self.deriv.method}")
        print("-" * 60)
        
        # 计算导数
        d1 = self.deriv.first_derivative(self.prices)
        d2 = self.deriv.second_derivative(self.prices)
        
        # 极值检测
        peaks, peak_indices, peak_prices = self.detector.find_peaks(self.prices, tolerance)
        valleys, valley_indices, valley_prices = self.detector.find_valleys(self.prices, tolerance)
        inflections = self.detector.find_inflection_points(self.prices)

        # 信号评分
        scorer = SignalScorer()
        for pk in peaks:
            pk['score'] = scorer.score_peak(pk, self.prices)
            pk['classify'] = scorer.classify_signal(pk['score'])
        for vl in valleys:
            vl['score'] = scorer.score_valley(vl, self.prices)
            vl['classify'] = scorer.classify_signal(vl['score'])

        # 交易信号生成
        bt = TradeSignalBacktester()
        all_sigs = bt.generate_signals(peaks, valleys)
        bt_result = bt.backtest(self.prices, all_sigs, min_score=40)
        results_bt = {
            'signals': all_sigs,
            'backtest': bt_result,
        }
        
        # 统计信息
        results = {
            "prices": self.prices,
            "time_labels": self.time_labels,
            "first_derivative": d1,
            "second_derivative": d2,
            "peaks": peaks,
            "valleys": valleys,
            "inflections": inflections,
            "peak_indices": peak_indices,
            "valley_indices": valley_indices,
            "statistics": {
                "price_min": float(self.prices.min()),
                "price_max": float(self.prices.max()),
                "price_mean": float(self.prices.mean()),
                "price_std": float(self.prices.std()),
                "d1_mean": float(d1.mean()),
                "d1_std": float(d1.std()),
                "d2_mean": float(d2.mean()),
                "d2_std": float(d2.std()),
                "num_peaks": len(peaks),
                "num_valleys": len(valleys),
                "num_inflections": len(inflections),
            }
        }
        
        results['results_bt'] = results_bt
        # 打印分析摘要
        self._print_summary(results)
        
        return results
    
    def _print_summary(self, results):
        """打印分析摘要"""
        stats = results["statistics"]
        
        print(f"\n📈 价格统计:")
        print(f"   最低价: {stats['price_min']:.2f}  最高价: {stats['price_max']:.2f}")
        print(f"   均价: {stats['price_mean']:.2f}  标准差: {stats['price_std']:.2f}")
        
        print(f"\n🔢 导数统计:")
        print(f"   一阶导均值: {stats['d1_mean']:.6f}  标准差: {stats['d1_std']:.6f}")
        print(f"   二阶导均值: {stats['d2_mean']:.6f}  标准差: {stats['d2_std']:.6f}")
        
        print(f"\n🎯 极值点检测:")
        print(f"   波峰（卖点）数量: {stats['num_peaks']}")
        for i, p in enumerate(results["peaks"]):
            print(f"     #{i+1}: 索引={p['index']}, 价格={p['price']:.2f}, "
                  f"P'={p['first_deriv']:.6f}, P''={p['second_deriv']:.6f}")
        
        print(f"   波谷（买点）数量: {stats['num_valleys']}")
        for i, v in enumerate(results["valleys"]):
            print(f"     #{i+1}: 索引={v['index']}, 价格={v['price']:.2f}, "
                  f"P'={v['first_deriv']:.6f}, P''={v['second_deriv']:.6f}")
        
        print(f"   拐点数量: {stats['num_inflections']}")
        for i, inf in enumerate(results["inflections"]):
            print(f"     #{i+1}: 索引={inf['index']}, 价格={inf['price']:.2f}, "
                  f"变化: {inf['interpretation']}")
        
        print("\n" + "=" * 60)
        print("💡 核心解读:")
        print("   • P'(t) > 0 且 P''(t) > 0 → 加速上涨（持有）")
        print("   • P'(t) > 0 且 P''(t) < 0 → 减速上涨（警惕！快到头了）")
        print("   • P'(t) < 0 且 P''(t) < 0 → 加速下跌（观望）")
        print("   • P'(t) < 0 且 P''(t) > 0 → 减速下跌（可能见底）")
        print("   • P'(t) ≈ 0 且 P''(t) < 0 → 波峰（卖点！）")
        print("   • P'(t) ≈ 0 且 P''(t) > 0 → 波谷（买点！）")
        print("=" * 60)


# ---------------------------------------------------------------------------
# 5. 演示模式：使用模拟数据
# ---------------------------------------------------------------------------


# ===========================================================================
# 4. 信号强度评分系统
# ===========================================================================

class SignalScorer:
    """信号强度评分 - 量化买卖信号强弱 (0-100)"""

    @staticmethod
    def score_peak(peak_info, prices):
        score = 0
        dp_abs = abs(peak_info.get('dp', 0))
        score += max(0, 30 * (1 - dp_abs * 10))
        d2p = peak_info.get('d2p', 0)
        score += max(0, 40 * min(1, abs(d2p) * 5))
        avg_p = np.mean(prices)
        std_p = np.std(prices)
        if std_p > 0:
            pos = (peak_info['price'] - avg_p) / std_p
            score += max(0, 30 * min(1, pos * 0.5 + 0.5))
        return min(100, max(0, score))

    @staticmethod
    def score_valley(valley_info, prices):
        score = 0
        dp_abs = abs(valley_info.get('dp', 0))
        score += max(0, 30 * (1 - dp_abs * 10))
        d2p = valley_info.get('d2p', 0)
        score += max(0, 40 * min(1, d2p * 5))
        avg_p = np.mean(prices)
        std_p = np.std(prices)
        if std_p > 0:
            pos = (valley_info['price'] - avg_p) / std_p
            score += max(0, 30 * min(1, -pos * 0.5 + 0.5))
        return min(100, max(0, score))

    @staticmethod
    def classify_signal(score):
        if score >= 80: return '极强'
        elif score >= 60: return '强'
        elif score >= 40: return '中等'
        else: return '弱'


# ===========================================================================
# 5. 交易信号回测模块
# ===========================================================================

class TradeSignalBacktester:
    """基于微积分极值点的简易回测引擎"""

    @staticmethod
    def generate_signals(peaks, valleys):
        all_signals = []
        for v in valleys:
            all_signals.append({'index': v['index'], 'price': v['price'], 'type': 'BUY', 'score': v.get('score', 0)})
        for pk in peaks:
            all_signals.append({'index': pk['index'], 'price': pk['price'], 'type': 'SELL', 'score': pk.get('score', 0)})
        all_signals.sort(key=lambda x: x['index'])
        return all_signals

    @staticmethod
    def backtest(prices, signals, min_score=40):
        trades = []
        current_pos = None
        for sig in signals:
            if sig['score'] < min_score: continue
            if sig['type'] == 'BUY' and current_pos is None:
                current_pos = (sig['index'], sig['price'], sig['score'])
            elif sig['type'] == 'SELL' and current_pos is not None:
                buy_idx, buy_price, buy_score = current_pos
                pnl_pct = (sig['price'] - buy_price) / buy_price * 100
                trades.append({'buy_idx': buy_idx, 'buy_price': buy_price, 'sell_idx': sig['index'],
                    'sell_price': sig['price'], 'hold_days': sig['index'] - buy_idx,
                    'pnl_pct': pnl_pct, 'buy_score': buy_score, 'sell_score': sig['score']})
                current_pos = None
        if current_pos is not None:
            buy_idx, buy_price, buy_score = current_pos
            pnl_pct = (prices[-1] - buy_price) / buy_price * 100
            trades.append({'buy_idx': buy_idx, 'buy_price': buy_price, 'sell_idx': len(prices)-1,
                'sell_price': prices[-1], 'hold_days': len(prices)-1-buy_idx,
                'pnl_pct': pnl_pct, 'buy_score': buy_score, 'sell_score': 0, 'unrealized': True})
        if trades:
            realized = [t for t in trades if not t.get('unrealized')]
            wins = [t for t in realized if t['pnl_pct'] > 0]
            peak = prices[0]
            max_dd = 0
            for pr in prices:
                if pr > peak: peak = pr
                dd = (peak - pr) / peak * 100
                if dd > max_dd: max_dd = dd
        else:
            wins = []; realized = []; max_dd = 0
        return {
            'trades': trades, 'total': len(trades), 'wins': len(wins),
            'win_rate': len(wins)/len(realized)*100 if realized else 0,
            'avg_hold': np.mean([t['hold_days'] for t in trades]) if trades else 0,
            'total_pnl': sum(t['pnl_pct'] for t in trades),
            'max_drawdown': max_dd,
            'avg_buy_score': np.mean([t['buy_score'] for t in trades]) if trades else 0,
            'avg_sell_score': np.mean([t['sell_score'] for t in trades if t['sell_score']>0]) if trades else 0
        }

    @staticmethod
    def print_report(bt_result, scenario_name='回测'):
        r = bt_result
        print(f'\n  [回测报告] {scenario_name}')
        print(f'  {chr(9472)*45}')
        print(f'  总交易: {r["total"]} 笔 | 盈利: {r["wins"]} 笔 | 胜率: {r["win_rate"]:.1f}%')
        print(f'  平均持仓: {r["avg_hold"]:.0f} 天 | 累计收益: {r["total_pnl"]:+.2f}% | 最大回撤: {r["max_drawdown"]:.2f}%')
        print(f'  平均买入评分: {r["avg_buy_score"]:.0f} | 平均卖出评分: {r["avg_sell_score"]:.0f}')
        for i, t in enumerate(r['trades'], 1):
            tag = ' [未平仓]' if t.get('unrealized') else ''
            print(f'    #{i}: 买@{t["buy_price"]:.2f}(日{t["buy_idx"]}) -> 卖@{t["sell_price"]:.2f}(日{t["sell_idx"]}) 持仓{t["hold_days"]}天 收益{t["pnl_pct"]:+.2f}%{tag}')


# ===========================================================================
# 6. Excel 导出模块
# ===========================================================================

class ExcelExporter:
    """分析结果导出为多sheet Excel文件"""

    @staticmethod
    def export_excel(results, output_path):
        try:
            from openpyxl import Workbook
            from openpyxl.styles import Font, PatternFill, Alignment, Border, Side
        except ImportError:
            print('  openpyxl 未安装，跳过Excel导出')
            return
        wb = Workbook()
        hdr_font = Font(bold=True, size=11, color='FFFFFF')
        hdr_fill = PatternFill(start_color='4472C4', end_color='4472C4', fill_type='solid')
        tb = Border(left=Side('thin'), right=Side('thin'), top=Side('thin'), bottom=Side('thin'))
        def wh(ws, row, headers):
            for ci, h in enumerate(headers, 1):
                c = ws.cell(row=row, column=ci, value=h)
                c.font = hdr_font; c.fill = hdr_fill; c.alignment = Alignment(horizontal='center'); c.border = tb
        ws1 = wb.active
        ws1.title = '价格概览'
        wh(ws1, 1, ['指标', '值'])
        stats = [('最低价', f'{results["statistics"]["price_min"]:.2f}'), ('最高价', f'{results["statistics"]["price_max"]:.2f}'),
            ('均价', f'{results["statistics"]["price_mean"]:.2f}'), ('标准差', f'{results["statistics"]["price_std"]:.2f}'),
            ('数据点数', len(results['prices']))]
        for ri, (k, v) in enumerate(stats, 2):
            ws1.cell(row=ri, column=1, value=k).font = Font(bold=True)
            ws1.cell(row=ri, column=2, value=v).border = tb
        ws2 = wb.create_sheet('导数统计')
        wh(ws2, 1, ['指标', '值'])
        ds = [('一阶导均值', f'{results["statistics"]["d1_mean"]:.6f}'), ('一阶导标准差', f'{results["statistics"]["d1_std"]:.6f}'),
            ('二阶导均值', f'{results["statistics"]["d2_mean"]:.6f}'), ('二阶导标准差', f'{results["statistics"]["d2_std"]:.6f}')]
        for ri, (k, v) in enumerate(ds, 2):
            ws2.cell(row=ri, column=1, value=k).font = Font(bold=True)
            ws2.cell(row=ri, column=2, value=v).border = tb
        ws3 = wb.create_sheet('极值点')
        wh(ws3, 1, ['类型', '序号', '索引', '价格', 'P\'(t)', "P''(t)", '评分', '强度'])
        rn = 2
        for i, pk in enumerate(results.get('peaks', []), 1):
            ws3.cell(row=rn, column=1, value='波峰(卖点)').font = Font(color='FF0000')
            for ci, val in enumerate([i, pk['index'], round(pk['price'],2), round(pk.get('dp',0),6), round(pk.get('d2p',0),6), int(pk.get('score',0)), pk.get('classify','')], 2):
                ws3.cell(row=rn, column=ci, value=val).border = tb
            rn += 1
        for i, vl in enumerate(results.get('valleys', []), 1):
            ws3.cell(row=rn, column=1, value='波谷(买点)').font = Font(color='008000')
            for ci, val in enumerate([i, vl['index'], round(vl['price'],2), round(vl.get('dp',0),6), round(vl.get('d2p',0),6), int(vl.get('score',0)), vl.get('classify','')], 2):
                ws3.cell(row=rn, column=ci, value=val).border = tb
            rn += 1
        ws4 = wb.create_sheet('价格数据')
        wh(ws4, 1, ['索引', '价格', "P'(t)", "P''(t)"])
        fd = results['first_derivative']; sd = results['second_derivative']
        pl = min(100, len(results['prices']))
        for i in range(pl):
            ws4.cell(row=i+2, column=1, value=i).border = tb
            ws4.cell(row=i+2, column=2, value=round(results['prices'][i], 2)).border = tb
            ws4.cell(row=i+2, column=3, value=round(fd[i], 6)).border = tb
            ws4.cell(row=i+2, column=4, value=round(sd[i], 6)).border = tb
        wb.save(output_path)


# ===========================================================================
# 7. 增强版真实数据获取
# ===========================================================================

class EnhancedDataFetcher:
    """增强版数据获取 - 支持A股/美股/港股"""

    @staticmethod
    def fetch_akshare(symbol, period='daily', count=120):
        try:
            import akshare as ak
            print(f'  正在通过 AKShare 获取 {symbol} 数据...')
            df = ak.stock_zh_a_hist(symbol=symbol, period=period, count=count, adjust='qfq')
            if df is not None and len(df) > 0:
                prices = df['收盘'].values.astype(float)
                dates = df['日期'].astype(str).tolist()
                print(f'  成功获取 {len(prices)} 条日K数据 ({dates[0]} ~ {dates[-1]})')
                return prices, dates
        except Exception as e:
            print(f'  AKShare 获取失败: {e}')
        return None, None

    @staticmethod
    def fetch_yfinance(symbol, period='1mo', interval='1d', count=120):
        try:
            import yfinance as yf
            print(f'  正在通过 yfinance 获取 {symbol} 数据...')
            ticker = yf.Ticker(symbol)
            df = ticker.history(period=period, interval=interval)
            if df is not None and len(df) > 0:
                prices = df['Close'].values.astype(float)
                dates = df.index.strftime('%Y-%m-%d').tolist()
                print(f'  成功获取 {len(prices)} 条数据 ({dates[0]} ~ {dates[-1]})')
                return prices, dates
        except Exception as e:
            print(f'  yfinance 获取失败: {e}')
        return None, None

    @staticmethod
    def fetch(market='CN', symbol='000001', count=120):
        if market == 'CN':
            return EnhancedDataFetcher.fetch_akshare(symbol, count=count)
        elif market in ('US', 'HK'):
            return EnhancedDataFetcher.fetch_yfinance(symbol, count=count)
        return None, None

def demo_with_simulated_data():
    """
    使用模拟数据演示微积分K线分析
    
    模拟一个包含上涨、见顶、下跌、见底、反弹的完整周期
    """
    print("\n" + "🚀" * 30)
    print("演示模式：使用模拟数据")
    print("🚀" * 30 + "\n")
    
    # 生成模拟股价数据
    np.random.seed(42)
    n = 100
    
    # 时间序列
    t = np.linspace(0, n, n)
    
    # 模拟股价：正弦波 + 趋势 + 噪声
    trend = 0.02 * t                          # 缓慢上升趋势
    cycle = 5 * np.sin(2 * np.pi * t / 20)    # 20天周期
    noise = 0.3 * np.random.randn(n)           # 随机噪声
    price = 50 + trend + cycle + noise         # 基准价50
    
    # 添加一些真实的波峰波谷特征
    price[20:25] += 2    # 强化第一个波峰
    price[40:45] -= 2    # 强化第一个波谷
    price[60:65] += 3    # 强化第二个波峰
    price[80:85] -= 3    # 强化第二个波谷
    
    time_labels = [f"Day {i}" for i in range(n)]
    
    # 执行分析
    analyzer = StockCalculusAnalyzer(
        prices=price,
        time_labels=time_labels,
        dt=1.0,
        method="savgol",
        savgol_window=11,
        savgol_polyorder=3
    )
    
    results = analyzer.analyze(tolerance=0.15)
    
    # Excel导出
    output_dir = r"E:\\Business woark\\Ai business brain\\notes"
    xlsx_path = f"{output_dir}/calculus_stock_demo.xlsx"
    try:
        ExcelExporter.export_excel(results, xlsx_path)
        print(f"Excel已保存: calculus_stock_demo.xlsx")
    except Exception as e:
        print(f"Excel导出跳过: {e}")
    
    # 打印回测报告
    if results.get("results_bt") and results["results_bt"].get("backtest"):
        TradeSignalBacktester.print_report(results["results_bt"]["backtest"], "模拟数据")
    
    # 绘制图表
    chart = CalculusChart(figsize=(16, 14))
    chart.plot(
        price=results["prices"],
        time_labels=results["time_labels"],
        peaks=results["peaks"],
        valleys=results["valleys"],
        inflections=results["inflections"],
        derivatives=analyzer.deriv,
        output_path=f"{output_dir}/calculus_stock_demo.png"
    )
    
    return results


# ---------------------------------------------------------------------------
# 6. 真实数据模式：使用 AKShare 获取真实股票数据
# ---------------------------------------------------------------------------

def fetch_and_analyze_real_stock(symbol="000001", period="daily", 
                                  days=120, method="savgol", output_dir=None):
    """
    获取真实股票数据并分析
    
    参数:
        symbol: 股票代码（如 000001=平安银行, 600519=贵州茅台）
        period: 数据周期（daily/weekly/monthly）
        days: 获取天数
        method: 数值微分方法
        output_dir: 输出目录
    """
    try:
        import akshare as ak
    except ImportError:
        print("❌ 请先安装 akshare: pip install akshare")
        return None
    
    if output_dir is None:
        output_dir = r"E:\Business woark\Ai business brain\notes"
    
    print(f"\n📡 正在获取股票 {symbol} 的{period}数据（最近{days}天）...")
    
    try:
        if period == "daily":
            df = ak.stock_zh_a_hist(
                symbol=symbol,
                period="daily",
                adjust="qfq"  # 前复权
            )
            # 只取最近days条
            df = df.tail(days)
        elif period == "weekly":
            df = ak.stock_zh_a_hist(
                symbol=symbol,
                period="weekly",
                adjust="qfq"
            )
            df = df.tail(days // 5)
        elif period == "monthly":
            df = ak.stock_zh_a_hist(
                symbol=symbol,
                period="monthly",
                adjust="qfq"
            )
            df = df.tail(days // 20)
        else:
            print(f"❌ 不支持的周期: {period}")
            return None
        
        if df.empty:
            print("❌ 未获取到数据")
            return None
        
        print(f"✅ 获取成功！共 {len(df)} 条数据")
        print(f"   日期范围: {df['日期'].iloc[0]} ~ {df['日期'].iloc[-1]}")
        print(f"   价格范围: {df['收盘'].min():.2f} ~ {df['收盘'].max():.2f}")
        
    except Exception as e:
        print(f"❌ 获取数据失败: {e}")
        print("   提示：AKShare可能需要配置代理或使用模拟模式")
        return None
    
    # 提取数据
    prices = df["收盘"].values.astype(float)
    time_labels = df["日期"].values.tolist()
    
    # 执行分析
    analyzer = StockCalculusAnalyzer(
        prices=prices,
        time_labels=time_labels,
        dt=1.0,
        method=method,
        savgol_window=min(15, len(prices) // 5) if len(prices) > 15 else 5,
        savgol_polyorder=3
    )
    
    results = analyzer.analyze(tolerance=0.1)
    
    # 绘制图表
    chart = CalculusChart(figsize=(16, 14))
    chart.plot(
        price=results["prices"],
        time_labels=results["time_labels"],
        peaks=results["peaks"],
        valleys=results["valleys"],
        inflections=results["inflections"],
        derivatives=analyzer.deriv,
        output_path=f"{output_dir}/calculus_stock_{symbol}.png"
    )
    
    return results


# ---------------------------------------------------------------------------
# 7. 交互式演示入口
# ---------------------------------------------------------------------------

# -*- coding: utf-8 -*-
import sys
sys.stdout.reconfigure(encoding='utf-8') if hasattr(sys.stdout, 'reconfigure') else None

def main():
    """
    主入口函数
    
    支持模式：
    - (无参数): 模拟数据演示
    - --real [代码] [周期] [天数]: 真实A股数据
    - --us [代码]: 美股数据(yfinance)
    """
    import sys
    
    if len(sys.argv) > 1:
        cmd = sys.argv[1]
        if cmd == "--real":
            symbol = sys.argv[2] if len(sys.argv) > 2 else "000001"
            period = sys.argv[3] if len(sys.argv) > 3 else "daily"
            days = int(sys.argv[4]) if len(sys.argv) > 4 else 120
            fetch_and_analyze_real_stock(symbol=symbol, period=period, days=days)
        elif cmd == "--us":
            symbol = sys.argv[2] if len(sys.argv) > 2 else "AAPL"
            ef = EnhancedDataFetcher()
            prices, dates = ef.fetch_yfinance(symbol, period="3mo", count=int(days) if len(sys.argv) > 3 else 90)
            if prices is not None and len(prices) >= 20:
                analyzer = StockCalculusAnalyzer(prices=prices, time_labels=dates, dt=1.0, method="savgol", savgol_window=11)
                results = analyzer.analyze(tolerance=0.15)
                output_dir = r"E:\\Business woark\\Ai business brain\\notes"
                chart = CalculusChart(figsize=(16, 14))
                chart.plot(price=results["prices"], time_labels=results["time_labels"], peaks=results["peaks"],
                    valleys=results["valleys"], inflections=results["inflections"], derivatives=analyzer.deriv,
                    output_path=f"{output_dir}/calculus_{symbol}_real.png")
                try:
                    ExcelExporter.export_excel(results, f"{output_dir}/calculus_{symbol}_real.xlsx")
                except: pass
                if results.get("results_bt") and results["results_bt"].get("backtest"):
                    TradeSignalBacktester.print_report(results["results_bt"]["backtest"], symbol)
                print(f"\\n图表: calculus_{symbol}_real.png")
            else:
                print("美股数据获取失败，请检查网络连接")
        else:
            print(f"未知命令: {cmd}")
            print("用法: python stock_calculus_analysis.py [--real CODE] [--us CODE]")
    else:
        demo_with_simulated_data()


if __name__ == "__main__":
    main()