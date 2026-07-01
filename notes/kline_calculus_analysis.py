"""
微积分在股票K线分析中的应用 - 数值微分演示脚本
=================================================
功能：使用数值微分方法分析股票价格的涨跌速度和加速度
作者：AI Business Brain
日期：2026-06-29

依赖库：numpy, matplotlib, scipy
安装：pip install numpy matplotlib scipy
"""

import numpy as np
import matplotlib.pyplot as plt
from scipy.signal import savgol_filter
from datetime import datetime, timedelta


def generate_mock_stock_data(days=60, seed=42):
    np.random.seed(seed)
    dates = [datetime(2026, 3, 1) + timedelta(days=i) for i in range(days)]
    t = np.arange(days, dtype=float)
    trend = 100 + 8 * np.sin(np.pi * t / 30) - 0.02 * t
    noise = np.random.normal(0, 0.5, days)
    prices = trend + noise
    return dates, prices


def numerical_derivative_first_order(prices, dt=1.0, method="central"):
    if method == "central":
        deriv = (prices[2:] - prices[:-2]) / (2 * dt)
        result = np.full(len(prices), np.nan)
        result[1:-1] = deriv
    elif method == "forward":
        deriv = (prices[1:] - prices[:-1]) / dt
        result = np.full(len(prices), np.nan)
        result[:-1] = deriv
    else:
        deriv = (prices[1:] - prices[:-1]) / dt
        result = np.full(len(prices), np.nan)
        result[1:] = deriv
    return result


def numerical_derivative_second_order(prices, dt=1.0):
    accel = (prices[2:] - 2 * prices[1:-1] + prices[:-2]) / (dt ** 2)
    result = np.full(len(prices), np.nan)
    result[1:-1] = accel
    return result


def smooth_and_differentiate(prices, window_length=7, polyorder=2):
    window_length = min(window_length, len(prices))
    if window_length % 2 == 0:
        window_length -= 1
    if window_length < polyorder + 2:
        window_length = polyorder + 2
    smoothed = savgol_filter(prices, window_length, polyorder)
    deriv1 = numerical_derivative_first_order(smoothed, method="central")
    deriv2 = numerical_derivative_second_order(smoothed)
    return smoothed, deriv1, deriv2


def identify_turning_points(prices, smoothed, deriv1, deriv2, tolerance=0.5):
    peaks = []
    valleys = []
    for i in range(1, len(prices) - 1):
        if np.isnan(deriv1[i]) or np.isnan(deriv2[i]):
            continue
        if abs(deriv1[i]) < tolerance and deriv2[i] < 0:
            peaks.append(i)
        if abs(deriv1[i]) < tolerance and deriv2[i] > 0:
            valleys.append(i)
    return peaks, valleys


def plot_analysis(dates, prices, smoothed, deriv1, deriv2, peaks, valleys):
    fig, axes = plt.subplots(4, 1, figsize=(14, 16), sharex=True)
    fig.suptitle("微积分在股票K线分析中的应用 - 数值微分分析",
                 fontsize=16, fontweight="bold", y=0.995)
    plt.rcParams["font.sans-serif"] = ["SimHei", "Microsoft YaHei", "DejaVu Sans"]
    plt.rcParams["axes.unicode_minus"] = False
    ax1 = axes[0]
    ax1.plot(dates, prices, "b-", alpha=0.4, linewidth=1, label="原始收盘价")
    ax1.plot(dates, smoothed, "g-", linewidth=2, label="平滑后价格")
    peak_dates = [dates[i] for i in peaks]
    peak_prices = [smoothed[i] for i in peaks]
    valley_dates = [dates[i] for i in valleys]
    valley_prices = [smoothed[i] for i in valleys]
    ax1.scatter(peak_dates, peak_prices, color="red", s=100, zorder=5, marker="v",
                label="卖点（波峰）" + str(len(peaks)) + "个")
    ax1.scatter(valley_dates, valley_prices, color="green", s=100, zorder=5, marker="^",
                label="买点（波谷）" + str(len(valleys)) + "个")
    ax1.set_ylabel("价格（元）")
    ax1.legend(loc="upper left", fontsize=9)
    ax1.grid(True, alpha=0.3)
    ax1.set_title("价格曲线与买卖点识别")
    ax2 = axes[1]
    ax2.plot(dates, deriv1, "orange", linewidth=1.5, label="Derivative")
    ax2.axhline(y=0, color="black", linestyle="--", alpha=0.5)
    ax2.fill_between(dates, deriv1, 0, where=[d > 0 for d in deriv1],
                      alpha=0.2, color="red", label="上涨区间")
    ax2.fill_between(dates, deriv1, 0, where=[d < 0 for d in deriv1],
                      alpha=0.2, color="green", label="下跌区间")
    ax2.set_ylabel("一阶导数")
    ax2.legend(loc="upper left", fontsize=9)
    ax2.grid(True, alpha=0.3)
    ax2.set_title("一阶导数：价格变化速度")
    ax3 = axes[2]
    ax3.plot(dates, deriv2, "purple", linewidth=1.5, label="Acceleration")
    ax3.axhline(y=0, color="black", linestyle="--", alpha=0.5)
    ax3.fill_between(dates, deriv2, 0, where=[d > 0 for d in deriv2],
                      alpha=0.2, color="blue", label="加速区间")
    ax3.fill_between(dates, deriv2, 0, where=[d < 0 for d in deriv2],
                      alpha=0.2, color="yellow", label="减速区间")
    ax3.set_ylabel("二阶导数")
    ax3.legend(loc="upper left", fontsize=9)
    ax3.grid(True, alpha=0.3)
    ax3.set_title("二阶导数：价格变化加速度")
    ax4 = axes[3]
    signal = np.zeros(len(dates))
    for i in range(1, len(dates)):
        if not np.isnan(deriv1[i]) and not np.isnan(deriv1[i-1]):
            if deriv1[i-1] > 0 and deriv1[i] <= 0:
                signal[i] = -1
            elif deriv1[i-1] < 0 and deriv1[i] >= 0:
                signal[i] = 1
    markerlines, stemlines, baseline = ax4.stem(dates, signal); stemlines.set_color("gray"); markerlines.set_color("gray")
    ax4.set_ylabel("交易信号")
    ax4.set_xlabel("日期")
    ax4.set_ylim(-1.5, 1.5)
    ax4.grid(True, alpha=0.3)
    ax4.set_title("交易信号：基于导数符号变化")
    plt.tight_layout()
    output_path = r"E:\\Business woark\\Ai business brain\\notes\\kline_calculus_analysis.png"
    plt.savefig(output_path, dpi=150, bbox_inches="tight")
    print("图表已保存至: " + output_path)
    plt.show()
    return output_path


def main():
    print("=" * 60)
    print("  微积分在股票K线分析中的应用 - 数值微分分析")
    print("=" * 60)
    print("[1/5] 生成模拟股票数据...")
    dates, prices = generate_mock_stock_data(days=60)
    print("      数据范围: " + dates[0].strftime("%Y-%m-%d") + " 至 " + dates[-1].strftime("%Y-%m-%d"))
    print("      价格范围: %.2f ~ %.2f 元" % (min(prices), max(prices)))
    print("[2/5] 平滑处理...")
    smoothed, deriv1, deriv2 = smooth_and_differentiate(prices, window_length=7, polyorder=2)
    print("[3/5] 识别潜在买卖点...")
    peaks, valleys = identify_turning_points(prices, smoothed, deriv1, deriv2)
    print("      检测到 %d 个卖点（波峰）" % len(peaks))
    print("      检测到 %d 个买点（波谷）" % len(valleys))
    if peaks:
        print("      卖点详情:")
        for idx in peaks:
            print("        - %s: 价格 %.2f 元" % (dates[idx].strftime("%Y-%m-%d"), smoothed[idx]))
    if valleys:
        print("      买点详情:")
        for idx in valleys:
            print("        - %s: 价格 %.2f 元" % (dates[idx].strftime("%Y-%m-%d"), smoothed[idx]))
    print("[4/5] 统计分析摘要...")
    valid_deriv1 = deriv1[~np.isnan(deriv1)]
    valid_deriv2 = deriv2[~np.isnan(deriv2)]
    print("      平均涨跌速度: %.4f 元/天" % np.mean(valid_deriv1))
    print("      最大上涨速度: %.4f 元/天" % np.max(valid_deriv1))
    print("      最大下跌速度: %.4f 元/天" % np.min(valid_deriv1))
    print("      平均加速度: %.4f 元/天" % np.mean(valid_deriv2))
    print("[5/5] 生成分析图表...")
    output_path = plot_analysis(dates, prices, smoothed, deriv1, deriv2, peaks, valleys)
    print("=" * 60)
    print("  分析完成！")
    print("=" * 60)


if __name__ == "__main__":
    main()