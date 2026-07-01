"""
数值积分在工程中的实际应用
============================
方法: 梯形法则 (Trapezoidal Rule)  vs  辛普森公式 (Simpson's 1/3 Rule)
作者: Agnes 演示
日期: 2026-06-28
"""

import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

def trapezoidal(f, a, b, n):
    """梯形法则数值积分
    公式: h/2 * [f(a) + 2*f(x1) + 2*f(x2) + ... + f(b)]
    其中 h = (b-a)/n
    """
    h = (b - a) / n
    x = np.linspace(a, b, n + 1)
    y = f(x)
    result = h * (0.5 * y[0] + np.sum(y[1:-1]) + 0.5 * y[-1])
    return result, x, y

def simpsons(f, a, b, n):
    """辛普森公式数值积分 (1/3法则)
    公式: h/3 * [f(a) + 4*f(x1) + 2*f(x2) + 4*f(x3) + ... + f(b)]
    要求 n 为偶数
    """
    if n % 2 != 0:
        n += 1
    h = (b - a) / n
    x = np.linspace(a, b, n + 1)
    y = f(x)
    result = h / 3 * (y[0] + 4*np.sum(y[1:-1:2]) + 2*np.sum(y[2:-1:2]) + y[-1])
    return result, x, y

# ===================== 场景1: 交流电路有功功率 =====================
print("=" * 60)
print("场景1: 交流电路有功功率计算")
print("=" * 60)
print("已知: u(t)=220*sqrt(2)*sin(wt), i(t)=10*sqrt(2)*sin(wt-pi/3)")
print("求: 一个周期内的平均功率 P = (1/T)*int(u*i*dt)")
print()

omega = 100 * np.pi
T = 2 * np.pi / omega

def voltage(t):
    return 220 * np.sqrt(2) * np.sin(omega * t)

def current(t):
    return 10 * np.sqrt(2) * np.sin(omega * t - np.pi/3)

def power(t):
    return voltage(t) * current(t)

P_exact = 220 * 10 * np.cos(np.pi/3)
print("理论值: P = U*I*cos(phi) = %.2f W" % P_exact)
print()

for n in [10, 50, 100, 500]:
    P_trap, _, _ = trapezoidal(power, 0, T, n)
    P_sim, _, _ = simpsons(power, 0, T, n)
    err_trap = abs(P_trap - P_exact) / P_exact * 100
    err_sim = abs(P_sim - P_exact) / P_exact * 100
    print("  n=%4d:  梯形=%.4f W  (误差:%.6f%%)  辛普森=%.4f W  (误差:%.8f%%)" % (n, P_trap, err_trap, P_sim, err_sim))

print()

# ===================== 场景2: 变力做功 =====================
print("=" * 60)
print("场景2: 变力做功 - 弹簧-阻尼系统")
print("=" * 60)
print("已知: F(x) = k*x + c*v = 500x + 50v(x), v(x)=2x")
print("求: 从 x=0 到 x=1m 过程中变力做的功 W = int(F(x)dx)")
print()

k, c = 500, 50
def force(x):
    return k * x + c * 2 * x

W_exact = 300.0
print("理论值: W = 300.00 J")
print()

for n in [10, 50, 100, 500, 1000]:
    W_trap, _, _ = trapezoidal(force, 0, 1, n)
    W_sim, _, _ = simpsons(force, 0, 1, n)
    err_trap = abs(W_trap - W_exact) / W_exact * 100
    err_sim = abs(W_sim - W_exact) / W_exact * 100
    print("  n=%5d:  梯形=%.6f J  (误差:%.6f%%)  辛普森=%.6f J  (误差:%.8f%%)" % (n, W_trap, err_trap, W_sim, err_sim))

print()

# ===================== 场景3: 非正弦电压RMS =====================
print("=" * 60)
print("场景3: 非正弦电压有效值(RMS)计算")
print("=" * 60)
print("已知: u(t) = 220*sin(wt) + 50*sin(3wt+pi/4)")
print("求: 一个周期内的有效值 U_rms = sqrt[(1/T)*int(u^2(t)dt)]")
print()

def u_non_sin(t):
    return 220 * np.sin(omega * t) + 50 * np.sin(3 * omega * t + np.pi/4)

def u_squared(t):
    return u_non_sin(t) ** 2

U_rms_exact = np.sqrt((220**2 + 50**2) / 2)
print("理论值: U_rms = %.4f V" % U_rms_exact)
print()

for n in [10, 50, 100, 500, 1000]:
    I_trap, _, _ = trapezoidal(u_squared, 0, T, n)
    I_sim, _, _ = simpsons(u_squared, 0, T, n)
    U_trap = np.sqrt(I_trap / T)
    U_sim = np.sqrt(I_sim / T)
    err_trap = abs(U_trap - U_rms_exact) / U_rms_exact * 100
    err_sim = abs(U_sim - U_rms_exact) / U_rms_exact * 100
    print("  n=%5d:  梯形=%.4f V  (误差:%.6f%%)  辛普森=%.4f V  (误差:%.8f%%)" % (n, U_trap, err_trap, U_sim, err_sim))

print()

# ===================== 绘制对比图表 =====================
print("正在生成对比图表...")

fig, axes = plt.subplots(2, 2, figsize=(14, 10))

# Plot 1: Scenario 1 convergence
ns = np.arange(10, 510, 10)
trap_e1, sim_e1 = [], []
for n in ns:
    P_t, _, _ = trapezoidal(power, 0, T, n)
    P_s, _, _ = simpsons(power, 0, T, n)
    trap_e1.append(abs(P_t - P_exact) / P_exact * 100)
    sim_e1.append(abs(P_s - P_exact) / P_exact * 100)

axes[0, 0].semilogy(ns, trap_e1, "o-", label="Trapezoidal", linewidth=2, markersize=4)
axes[0, 0].semilogy(ns, sim_e1, "s-", label="Simpsons 1/3", linewidth=2, markersize=4)
axes[0, 0].set_xlabel("Number of Intervals n", fontsize=10)
axes[0, 0].set_ylabel("Relative Error (%)", fontsize=10)
axes[0, 0].set_title("Scenario 1: AC Circuit Active Power", fontsize=11, fontweight="bold")
axes[0, 0].legend()
axes[0, 0].grid(True, alpha=0.3)

# Plot 2: Scenario 2 convergence
ns2 = np.arange(10, 1010, 20)
trap_e2, sim_e2 = [], []
for n in ns2:
    W_t, _, _ = trapezoidal(force, 0, 1, n)
    W_s, _, _ = simpsons(force, 0, 1, n)
    trap_e2.append(abs(W_t - W_exact) / W_exact * 100)
    sim_e2.append(abs(W_s - W_exact) / W_exact * 100)

axes[0, 1].semilogy(ns2, trap_e2, "o-", label="Trapezoidal", linewidth=2, markersize=4)
axes[0, 1].semilogy(ns2, sim_e2, "s-", label="Simpsons 1/3", linewidth=2, markersize=4)
axes[0, 1].set_xlabel("Number of Intervals n", fontsize=10)
axes[0, 1].set_ylabel("Relative Error (%)", fontsize=10)
axes[0, 1].set_title("Scenario 2: Variable Force Work", fontsize=11, fontweight="bold")
axes[0, 1].legend()
axes[0, 1].grid(True, alpha=0.3)

# Plot 3: Scenario 3 convergence
ns3 = np.arange(10, 1010, 20)
trap_e3, sim_e3 = [], []
for n in ns3:
    I_t, _, _ = trapezoidal(u_squared, 0, T, n)
    I_s, _, _ = simpsons(u_squared, 0, T, n)
    U_t = np.sqrt(I_t / T)
    U_s = np.sqrt(I_s / T)
    trap_e3.append(abs(U_t - U_rms_exact) / U_rms_exact * 100)
    sim_e3.append(abs(U_s - U_rms_exact) / U_rms_exact * 100)

axes[1, 0].semilogy(ns3, trap_e3, "o-", label="Trapezoidal", linewidth=2, markersize=4)
axes[1, 0].semilogy(ns3, sim_e3, "s-", label="Simpsons 1/3", linewidth=2, markersize=4)
axes[1, 0].set_xlabel("Number of Intervals n", fontsize=10)
axes[1, 0].set_ylabel("Relative Error (%)", fontsize=10)
axes[1, 0].set_title("Scenario 3: RMS Voltage", fontsize=11, fontweight="bold")
axes[1, 0].legend()
axes[1, 0].grid(True, alpha=0.3)

# Plot 4: Original waveform
t_plot = np.linspace(0, T, 500)
axes[1, 1].plot(t_plot * 1000, u_non_sin(t_plot), "b-", linewidth=1.5, label="u(t) Non-sinusoidal")
axes[1, 1].fill_between(t_plot * 1000, 0, u_non_sin(t_plot), alpha=0.15)
axes[1, 1].set_xlabel("Time t (ms)", fontsize=10)
axes[1, 1].set_ylabel("Voltage (V)", fontsize=10)
axes[1, 1].set_title("Scenario 3: Non-sinusoidal Voltage Waveform", fontsize=11, fontweight="bold")
axes[1, 1].legend()
axes[1, 1].grid(True, alpha=0.3)

plt.tight_layout()
out_path = r"E:\Business woark\Ai business brain\numerical_integration_demo.png"
plt.savefig(out_path, dpi=150, bbox_inches="tight")
plt.close()
print("图表已保存: " + out_path)

# ===================== 总结 =====================
print()
print("=" * 60)
print("总结对比")
print("=" * 60)
print()
print("方法          精度阶数    适用场景")
print("梯形法则       O(h^2)      简单快速,线性数据,传感器采样")
print("辛普森公式     O(h^4)      光滑函数,高精度要求,周期性波形")
print()
print("工程建议:")
print("  - 实时控制系统(采样率有限) -> 梯形法则足够")
print("  - 离线仿真/信号分析 -> 辛普森公式精度更高")
print("  - 分段线性传感器数据 -> 梯形法则(天然匹配)")
print("  - 周期性连续波形 -> 辛普森公式(利用平滑性)")
print()
print("演示完成!")
