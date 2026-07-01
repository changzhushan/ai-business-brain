# ============================================================
# 定积分在工程中的实际应用 —— 数值积分方法演示
# 方法: 梯形法 (Trapezoidal Rule) / 辛普森公式 (Simpson''s Rule)
# 环境: Python 3.10+, numpy, scipy, matplotlib
# ============================================================

import numpy as np
import matplotlib.pyplot as plt
from scipy import integrate
import warnings
warnings.filterwarnings('ignore')

# ==================== 全局设置 ====================
plt.rcParams['font.sans-serif'] = ['SimHei', 'DejaVu Sans']
plt.rcParams['axes.unicode_minus'] = False
np.set_printoptions(precision=6, suppress=True)

def trapezoidal(f, a, b, n):
    """梯形法数值积分: integral_a^b f(x)dx approx h/2 * [f(a)+f(b)] + h*sum(f(xi))"""
    h = (b - a) / n
    x = np.linspace(a, b, n + 1)
    y = f(x)
    result = h * (y[0] / 2 + np.sum(y[1:-1]) + y[-1] / 2)
    return result, x, y

def simpsons(f, a, b, n):
    """辛普森公式数值积分 (n必须为偶数):
       integral approx h/3 * [f(a) + f(b) + 4*sum(f_odd) + 2*sum(f_even)]"""
    if n % 2 != 0:
        n += 1
    h = (b - a) / n
    x = np.linspace(a, b, n + 1)
    y = f(x)
    result = h / 3 * (y[0] + y[-1] + 
                      4 * np.sum(y[1:-1:2]) +
                      2 * np.sum(y[2:-2:2]))
    return result, x, y

def print_section(title):
    width = 68
    print()
    print('=' * width)
    print(f'  {title}')
    print('=' * width)

def print_result(method_name, analytical, numerical, n_points):
    abs_err = abs(numerical - analytical)
    rel_err = abs_err / abs(analytical) * 100 if analytical != 0 else float('inf')
    print(f'  Method: {method_name} (n={n_points} intervals)')
    print(f'  Analytical: {analytical:.8f}')
    print(f'  Numerical:  {numerical:.8f}')
    print(f'  Abs Error:  {abs_err:.2e}')
    print(f'  Rel Error:  {rel_err:.6f}%')
    print()

# ==================== 场景1: 交流电路有功功率 ====================
def scenario1_ac_power():
    """
    工程背景: 交流电路中，有功功率 P = (1/T) * integral_0^T u(t)*i(t) dt
    当电压/电流为非正弦波形时，无法用简单公式，需用数值积分。
    """
    print_section('场景1: 交流电路有功功率计算 (含谐波)')
    
    w = 314          # 角频率 50Hz
    T = 2 * np.pi / w
    
    def u(t):
        return 220 * np.sin(w * t) + 50 * np.sin(3 * w * t + np.pi / 4)
    
    def i(t):
        return 10 * np.sin(w * t - np.pi / 6)
    
    def p(t):
        return u(t) * i(t)
    
    # 解析解: P = (U1*I1/2)*cos(phi)
    analytical_P = (220 * 10 / 2) * np.cos(np.pi / 6)
    
    print(f'  System: w={w} rad/s (50Hz), T={T*1000:.2f} ms')
    print(f'  u(t) = 220sin(wt) + 50sin(3wt+pi/4) V (with 3rd harmonic)')
    print(f'  i(t) = 10sin(wt-pi/6) A')
    print(f'  Analytical Active Power P = {analytical_P:.4f} W')
    print()
    
    for n in [100, 500, 1000, 5000]:
        P_trap, _, _ = trapezoidal(p, 0, T, n)
        P_trap_avg = P_trap / T
        print_result('Trapezoidal', analytical_P, P_trap_avg, n)
    
    for n in [100, 500, 1000, 5000]:
        P_simp, _, _ = simpsons(p, 0, T, n)
        P_simp_avg = P_simp / T
        print_result("Simpson's Rule", analytical_P, P_simp_avg, n)
    
    # 绘图
    fig, axes = plt.subplots(2, 2, figsize=(14, 10))
    
    t_fine = np.linspace(0, T, 2000)
    axes[0, 0].plot(t_fine * 1000, u(t_fine), 'b-', linewidth=1.2, label='u(t)')
    axes[0, 0].plot(t_fine * 1000, i(t_fine), 'r-', linewidth=1.2, label='i(t)')
    axes[0, 0].set_xlabel('Time t (ms)')
    axes[0, 0].set_ylabel('Amplitude')
    axes[0, 0].set_title('Voltage and Current Waveforms (with Harmonics)')
    axes[0, 0].legend()
    axes[0, 0].grid(True, alpha=0.3)
    
    axes[0, 1].plot(t_fine * 1000, p(t_fine), 'g-', linewidth=1.2)
    axes[0, 1].axhline(y=analytical_P, color='r', linestyle='--', 
                        linewidth=1.5, label=f'Active Power P={analytical_P:.1f}W')
    axes[0, 1].fill_between(t_fine * 1000, 0, p(t_fine), alpha=0.2, color='green')
    axes[0, 1].set_xlabel('Time t (ms)')
    axes[0, 1].set_ylabel('Instantaneous Power p(t)')
    axes[0, 1].set_title('Instantaneous Power Waveform')
    axes[0, 1].legend()
    axes[0, 1].grid(True, alpha=0.3)
    
    ns = np.array([10, 20, 50, 100, 200, 500, 1000, 2000, 5000])
    trap_errs = []
    simp_errs = []
    for n in ns:
        P_t, _, _ = trapezoidal(p, 0, T, n)
        P_t_avg = P_t / T
        trap_errs.append(abs(P_t_avg - analytical_P) / analytical_P * 100)
        P_s, _, _ = simpsons(p, 0, T, n)
        P_s_avg = P_s / T
        simp_errs.append(abs(P_s_avg - analytical_P) / analytical_P * 100)
    
    axes[1, 0].loglog(ns, trap_errs, 'bo-', linewidth=1.5, markersize=5, label='Trapezoidal')
    axes[1, 0].loglog(ns, simp_errs, 'rs-', linewidth=1.5, markersize=5, label="Simpson's Rule")
    axes[1, 0].set_xlabel('Number of Intervals n')
    axes[1, 0].set_ylabel('Relative Error (%)')
    axes[1, 0].set_title('Convergence Analysis (Log Scale)')
    axes[1, 0].legend()
    axes[1, 0].grid(True, alpha=0.3, which='both')
    
    t_coarse = np.linspace(0, T, 21)
    p_vals = p(t_coarse)
    axes[1, 1].bar(t_coarse * 1000, p_vals, width=T*1000/21*0.8, 
                   alpha=0.5, color='cyan', edgecolor='navy', linewidth=0.8)
    axes[1, 1].plot(t_fine * 1000, p(t_fine), 'r-', linewidth=1, alpha=0.7)
    axes[1, 1].axhline(y=analytical_P, color='orange', linestyle='--', 
                        linewidth=1.5, label=f'Mean={analytical_P:.1f}W')
    axes[1, 1].set_xlabel('Time t (ms)')
    axes[1, 1].set_ylabel('Power W')
    axes[1, 1].set_title('Trapezoidal Approximation (n=20) vs True Curve')
    axes[1, 1].legend()
    axes[1, 1].grid(True, alpha=0.3)
    
    plt.suptitle('Scenario 1: AC Circuit Active Power (with Harmonics)', 
                 fontsize=13, fontweight='bold', y=1.01)
    plt.tight_layout()
    fig.savefig(r'E:\Business woark\Ai business brain\numerical_integration_project\scenario1_ac_power.png', 
                dpi=150, bbox_inches='tight')
    plt.close(fig)
    print('  Chart saved: scenario1_ac_power.png')

# ==================== 场景2: 变力做功 ====================
def scenario2_work_energy():
    """
    工程背景: 变力做功 W = integral_F dx
    弹簧-阻尼系统中，非线性弹簧力 F(x) = k*x + alpha*x^2 + beta*sin(gamma*x)
    """
    print_section('场景2: 变力做功 - 非线性弹簧系统')
    
    k = 200
    alpha = 50
    beta = 30
    gamma = 5
    
    def F(x):
        return k * x + alpha * x**2 + beta * np.sin(gamma * x)
    
    a, b = 0, 0.5
    
    # 解析解: antiderivative
    def F_anti(x):
        return k * x**2 / 2 + alpha * x**3 / 3 - beta / gamma * np.cos(gamma * x)
    
    analytical_W = F_anti(b) - F_anti(a)
    
    print(f'  Spring params: k={k} N/m, alpha={alpha} N/m^2, beta={beta} N, gamma={gamma} 1/m')
    print(f'  Force: F(x) = {k}x + {alpha}x^2 + {beta}sin({gamma}x)')
    print(f'  Displacement range: [{a}, {b}] m')
    print(f'  Analytical Work W = {analytical_W:.6f} J')
    print()
    
    for n in [50, 200, 500, 2000]:
        W_trap, _, _ = trapezoidal(F, a, b, n)
        print_result('Trapezoidal', analytical_W, W_trap, n)
    
    for n in [50, 200, 500, 2000]:
        W_simp, _, _ = simpsons(F, a, b, n)
        print_result("Simpson's Rule", analytical_W, W_simp, n)
    
    fig, axes = plt.subplots(2, 2, figsize=(14, 10))
    
    x_fine = np.linspace(a, b, 1000)
    F_vals = F(x_fine)
    
    axes[0, 0].plot(x_fine * 100, F_vals, 'b-', linewidth=1.5, label='F(x) = kx + ax^2 + bsin(gx)')
    axes[0, 0].fill_between(x_fine * 100, 0, F_vals, alpha=0.3, color='blue')
    axes[0, 0].set_xlabel('Displacement x (cm)')
    axes[0, 0].set_ylabel('Force F (N)')
    axes[0, 0].set_title('Nonlinear Spring Force-Displacement Curve')
    axes[0, 0].legend()
    axes[0, 0].grid(True, alpha=0.3)
    
    n_demo = 10
    x_demo = np.linspace(a, b, n_demo + 1)
    F_demo = F(x_demo)
    axes[0, 1].bar(x_demo * 100, F_demo, width=4, alpha=0.4, color='cyan', 
                   edgecolor='darkblue', linewidth=0.8, label='Trapezoidal Approx')
    axes[0, 1].plot(x_fine * 100, F_vals, 'r-', linewidth=1.5, label='True Curve')
    axes[0, 1].set_xlabel('Displacement x (cm)')
    axes[0, 1].set_ylabel('Force F (N)')
    axes[0, 1].set_title(f'Work Approximation by Trapezoidal Rule (n={n_demo})')
    axes[0, 1].legend()
    axes[0, 1].grid(True, alpha=0.3)
    
    ns = np.array([10, 20, 50, 100, 200, 500, 1000, 2000, 5000])
    trap_errs = []
    simp_errs = []
    for n in ns:
        W_t, _, _ = trapezoidal(F, a, b, n)
        trap_errs.append(abs(W_t - analytical_W) / abs(analytical_W) * 100)
        W_s, _, _ = simpsons(F, a, b, n)
        simp_errs.append(abs(W_s - analytical_W) / abs(analytical_W) * 100)
    
    axes[1, 0].semilogx(ns, trap_errs, 'bo-', linewidth=1.5, markersize=5, label='Trapezoidal')
    axes[1, 0].semilogx(ns, simp_errs, 'rs-', linewidth=1.5, markersize=5, label="Simpson's Rule")
    axes[1, 0].axhline(y=1e-10, color='gray', linestyle=':')
    axes[1, 0].set_xlabel('Number of Intervals n')
    axes[1, 0].set_ylabel('Relative Error (%)')
    axes[1, 0].set_title('Convergence Analysis')
    axes[1, 0].legend()
    axes[1, 0].grid(True, alpha=0.3, which='both')
    
    def F_linear(x): return k * x
    def F_nonlinear(x): return alpha * x**2
    def F_osc(x): return beta * np.sin(gamma * x)
    
    W_lin, _, _ = trapezoidal(F_linear, a, b, 1000)
    W_nl, _, _ = trapezoidal(F_nonlinear, a, b, 1000)
    W_osc, _, _ = trapezoidal(F_osc, a, b, 1000)
    
    categories = ['Linear\nkx', 'Nonlinear\nax^2', 'Oscillatory\nbsin(gx)', 'Total Work']
    works = [W_lin, W_nl, W_osc, analytical_W]
    colors_bar = ['#2196F3', '#FF9800', '#4CAF50', '#9C27B0']
    
    axes[1, 1].bar(categories, works, color=colors_bar, alpha=0.7, edgecolor='black', linewidth=1)
    axes[1, 1].set_ylabel('Work (J)')
    axes[1, 1].set_title('Contribution Decomposition by Term')
    for i, v in enumerate(works):
        axes[1, 1].text(i, v + 2, f'{v:.2f}', ha='center', fontweight='bold')
    axes[1, 1].grid(True, alpha=0.3, axis='y')
    
    plt.suptitle('Scenario 2: Work by Nonlinear Spring Force', 
                 fontsize=13, fontweight='bold', y=1.01)
    plt.tight_layout()
    fig.savefig(r'E:\Business woark\Ai business brain\numerical_integration_project\scenario2_work_energy.png', 
                dpi=150, bbox_inches='tight')
    plt.close(fig)
    print('  Chart saved: scenario2_work_energy.png')

# ==================== 场景3: 非正弦电压有效值(RMS) ====================
def scenario3_rms_voltage():
    """
    工程背景: 电压有效值 Urms = sqrt((1/T) * integral_0^T u^2(t) dt)
    电力系统中含谐波时需对平方波形做数值积分。
    """
    print_section('场景3: 电力系统电压有效值(RMS)计算 (含5/7次谐波)')
    
    U1 = 220
    U5 = 44
    U7 = 22
    w = 314
    T = 2 * np.pi / w
    
    def u(t):
        return (U1 * np.sqrt(2) * np.sin(w * t) + 
                U5 * np.sqrt(2) * np.sin(5 * w * t) + 
                U7 * np.sqrt(2) * np.sin(7 * w * t))
    
    analytical_Urms = np.sqrt(U1**2 + U5**2 + U7**2)
    
    def u_squared(t):
        return u(t)**2
    
    print(f'  Voltage: u(t) = ')
    print(f'    220sqrt(2)*sin(wt) + 44sqrt(2)*sin(5wt) + 22sqrt(2)*sin(7wt)')
    print(f'  Analytical Urms = sqrt(220^2 + 44^2 + 22^2) = {analytical_Urms:.6f} V')
    print()
    
    for n in [100, 500, 1000, 5000]:
        integral_val, _, _ = trapezoidal(u_squared, 0, T, n)
        Urms_trap = np.sqrt(integral_val / T)
        print_result('Trapezoidal (RMS)', analytical_Urms, Urms_trap, n)
    
    for n in [100, 500, 1000, 5000]:
        integral_val, _, _ = simpsons(u_squared, 0, T, n)
        Urms_simp = np.sqrt(integral_val / T)
        print_result("Simpson's Rule (RMS)", analytical_Urms, Urms_simp, n)
    
    fig, axes = plt.subplots(2, 2, figsize=(14, 10))
    
    t_fine = np.linspace(0, T, 3000)
    
    axes[0, 0].plot(t_fine * 1000, u(t_fine), 'b-', linewidth=1.2)
    axes[0, 0].axhline(y=analytical_Urms, color='r', linestyle='--', linewidth=1.2, 
                        label=f'Urms = {analytical_Urms:.2f} V')
    axes[0, 0].axhline(y=-analytical_Urms, color='r', linestyle='--', linewidth=1.2)
    axes[0, 0].set_xlabel('Time t (ms)')
    axes[0, 0].set_ylabel('Voltage u(t) (V)')
    axes[0, 0].set_title('Non-sinusoidal Voltage (with 5th/7th Harmonics)')
    axes[0, 0].legend()
    axes[0, 0].grid(True, alpha=0.3)
    
    axes[0, 1].plot(t_fine * 1000, u_squared(t_fine), 'g-', linewidth=1.2)
    axes[0, 1].axhline(y=analytical_Urms**2, color='r', linestyle='--', linewidth=1.2, 
                        label=f'u^2 avg = {analytical_Urms**2:.2f} V^2')
    axes[0, 1].fill_between(t_fine * 1000, 0, u_squared(t_fine), alpha=0.2, color='green')
    axes[0, 1].set_xlabel('Time t (ms)')
    axes[0, 1].set_ylabel('u^2(t) (V^2)')
    axes[0, 1].set_title('Voltage Squared Waveform and Mean Value')
    axes[0, 1].legend()
    axes[0, 1].grid(True, alpha=0.3)
    
    harmonics = ['Fund.\n50Hz', '3rd\n150Hz', '5th\n250Hz', '7th\n350Hz', '9th\n450Hz']
    harmonic_mags = [U1 * np.sqrt(2), 0, U5 * np.sqrt(2), U7 * np.sqrt(2), 0]
    colors_harm = ['#2196F3', '#ccc', '#FF9800', '#4CAF50', '#ccc']
    
    axes[1, 0].bar(harmonics, harmonic_mags, color=colors_harm, alpha=0.7, edgecolor='black')
    axes[1, 0].set_ylabel('Amplitude (V)')
    axes[1, 0].set_title('Voltage Harmonic Spectrum')
    for i, v in enumerate(harmonic_mags):
        if v > 0:
            axes[1, 0].text(i, v + 5, f'{v:.1f}', ha='center', fontweight='bold')
    axes[1, 0].grid(True, alpha=0.3, axis='y')
    
    ns = np.array([10, 20, 50, 100, 200, 500, 1000, 2000, 5000])
    trap_errs = []
    simp_errs = []
    for n in ns:
        int_val, _, _ = trapezoidal(u_squared, 0, T, n)
        Urms_t = np.sqrt(int_val / T)
        trap_errs.append(abs(Urms_t - analytical_Urms) / analytical_Urms * 100)
        int_val, _, _ = simpsons(u_squared, 0, T, n)
        Urms_s = np.sqrt(int_val / T)
        simp_errs.append(abs(Urms_s - analytical_Urms) / analytical_Urms * 100)
    
    axes[1, 1].loglog(ns, trap_errs, 'bo-', linewidth=1.5, markersize=5, label='Trapezoidal')
    axes[1, 1].loglog(ns, simp_errs, 'rs-', linewidth=1.5, markersize=5, label="Simpson's Rule")
    axes[1, 1].set_xlabel('Sample Points n')
    axes[1, 1].set_ylabel('Relative Error (%)')
    axes[1, 1].set_title('RMS Calculation Convergence')
    axes[1, 1].legend()
    axes[1, 1].grid(True, alpha=0.3, which='both')
    
    plt.suptitle('Scenario 3: Non-sinusoidal Voltage RMS - Harmonic Analysis', 
                 fontsize=13, fontweight='bold', y=1.01)
    plt.tight_layout()
    fig.savefig(r'E:\Business woark\Ai business brain\numerical_integration_project\scenario3_rms_voltage.png', 
                dpi=150, bbox_inches='tight')
    plt.close(fig)
    print('  Chart saved: scenario3_rms_voltage.png')

# ==================== 场景4: 结构力学 —— 非均匀分布载荷合力 ====================
def scenario4_beam_load():
    """
    工程背景: 梁上分布载荷 q(x) 的合力 R = integral q(x) dx
    合力作用点 x_c = (1/R) * integral x*q(x) dx
    """
    print_section('场景4: 结构力学 - 非均匀分布载荷合力计算')
    
    L = 10
    
    def q(x):
        q0 = 50
        return q0 * (x / L) * (1 - x / (2 * L))
    
    # 解析解: R = q0*L/3
    analytical_R = 50 * L / 3
    # x_c = 3L/4
    analytical_xc = 3 * L / 4
    
    print(f'  Beam length L = {L} m')
    print(f'  Load distribution: q(x) = 50*(x/{L})*(1-x/{2*L}) N/m (triangular)')
    print(f'  Max load q_max = {q(L):.1f} N/m')
    print(f'  Analytical Resultant R = {analytical_R:.4f} N')
    print(f'  Centroid x_c = {analytical_xc:.4f} m (from left end)')
    print()
    
    for n in [50, 200, 500, 2000]:
        R_trap, _, _ = trapezoidal(q, 0, L, n)
        xqt, _, _ = trapezoidal(lambda x: x * q(x), 0, L, n)
        xc_t = xqt / R_trap if R_trap != 0 else 0
        print(f'  --- Trapezoidal (n={n}) ---')
        print(f'    R = {R_trap:.6f} N, error = {abs(R_trap-analytical_R)/analytical_R*100:.6f}%')
        print(f'    x_c = {xc_t:.6f} m, error = {abs(xc_t-analytical_xc)/analytical_xc*100:.6f}%')
        print()
    
    for n in [50, 200, 500, 2000]:
        R_simp, _, _ = simpsons(q, 0, L, n)
        xqs, _, _ = simpsons(lambda x: x * q(x), 0, L, n)
        xc_s = xqs / R_simp if R_simp != 0 else 0
        print(f'  --- Simpson'"'"'s Rule (n={n}) ---')
        print(f'    R = {R_simp:.6f} N, error = {abs(R_simp-analytical_R)/analytical_R*100:.6f}%')
        print(f'    x_c = {xc_s:.6f} m, error = {abs(xc_s-analytical_xc)/analytical_xc*100:.6f}%')
        print()
    
    fig, axes = plt.subplots(2, 2, figsize=(14, 10))
    
    x_fine = np.linspace(0, L, 1000)
    q_vals = q(x_fine)
    
    axes[0, 0].fill_between(x_fine, 0, q_vals, alpha=0.4, color='orange', label='Load Distribution')
    axes[0, 0].plot(x_fine, q_vals, 'b-', linewidth=1.5, label='q(x) Distributed Load')
    axes[0, 0].axvline(x=analytical_xc, color='r', linestyle='--', linewidth=1.5, 
                        label=f'Resultant at x_c = {analytical_xc:.2f}m')
    axes[0, 0].set_xlabel('Position x (m)')
    axes[0, 0].set_ylabel('Load Intensity q (N/m)')
    axes[0, 0].set_title('Distributed Load Schematic')
    axes[0, 0].legend()
    axes[0, 0].grid(True, alpha=0.3)
    axes[0, 0].set_xlim(0, L)
    
    axes[0, 1].plot([0, L], [0, 0], 'k-', linewidth=4, label='Beam')
    x_arrows = np.linspace(0.5, L-0.5, 15)
    for xa in x_arrows:
        qa = q(xa)
        axes[0, 1].arrow(xa, 0, 0, -qa*0.06, head_width=0.15, head_length=0.3, 
                         fc='orange', ec='darkorange', alpha=0.7, linewidth=0.5)
    axes[0, 1].plot(analytical_xc, -analytical_R*0.06/2, 'rv', markersize=15, 
                    label=f'R = {analytical_R:.1f} N down')
    axes[0, 1].set_xlabel('Position x (m)')
    axes[0, 1].set_ylabel('Force (N)')
    axes[0, 1].set_title('Beam Free Body Diagram')
    axes[0, 1].legend()
    axes[0, 1].grid(True, alpha=0.3)
    axes[0, 1].set_xlim(-0.5, L+0.5)
    
    ns = np.array([10, 20, 50, 100, 200, 500, 1000, 2000, 5000])
    trap_errs_R = []
    simp_errs_R = []
    trap_errs_xc = []
    simp_errs_xc = []
    for n in ns:
        R_t, _, _ = trapezoidal(q, 0, L, n)
        trap_errs_R.append(abs(R_t - analytical_R) / analytical_R * 100)
        R_s, _, _ = simpsons(q, 0, L, n)
        simp_errs_R.append(abs(R_s - analytical_R) / analytical_R * 100)
        xqt, _, _ = trapezoidal(lambda x: x * q(x), 0, L, n)
        xc_t = xqt / R_t if R_t != 0 else 0
        trap_errs_xc.append(abs(xc_t - analytical_xc) / analytical_xc * 100)
        xqs, _, _ = simpsons(lambda x: x * q(x), 0, L, n)
        xc_s = xqs / R_s if R_s != 0 else 0
        simp_errs_xc.append(abs(xc_s - analytical_xc) / analytical_xc * 100)
    
    axes[1, 0].semilogy(ns, trap_errs_R, 'bo-', linewidth=1.5, markersize=5, label='R (Trap)')
    axes[1, 0].semilogy(ns, simp_errs_R, 'rs-', linewidth=1.5, markersize=5, label='R (Simp)')
    axes[1, 0].semilogy(ns, trap_errs_xc, 'b^:', linewidth=1.5, markersize=5, label='xc (Trap)')
    axes[1, 0].semilogy(ns, simp_errs_xc, 'rv:', linewidth=1.5, markersize=5, label='xc (Simp)')
    axes[1, 0].set_xlabel('Number of Intervals n')
    axes[1, 0].set_ylabel('Relative Error (%)')
    axes[1, 0].set_title('Resultant and Centroid Convergence')
    axes[1, 0].legend(fontsize=8)
    axes[1, 0].grid(True, alpha=0.3, which='both')
    
    axes[1, 1].axis('off')
    summary_data = [
        ['Method', 'R (N)', 'R Error (%)', 'xc (m)', 'xc Error (%)'],
        ['Analytical', f'{analytical_R:.4f}', '0', f'{analytical_xc:.4f}', '0'],
        ['Trap n=50', f'{trapezoidal(q,0,L,50)[0]:.4f}', 
         f'{abs(trapezoidal(q,0,L,50)[0]-analytical_R)/analytical_R*100:.4f}',
         '-', '-'],
        ['Simp n=50', f'{simpsons(q,0,L,50)[0]:.4f}',
         f'{abs(simpsons(q,0,L,50)[0]-analytical_R)/analytical_R*100:.4f}',
         '-', '-'],
        ['Trap n=2000', f'{trapezoidal(q,0,L,2000)[0]:.4f}',
         f'{abs(trapezoidal(q,0,L,2000)[0]-analytical_R)/analytical_R*100:.4f}',
         '-', '-'],
        ['Simp n=2000', f'{simpsons(q,0,L,2000)[0]:.4f}',
         f'{abs(simpsons(q,0,L,2000)[0]-analytical_R)/analytical_R*100:.4f}',
         '-', '-'],
    ]
    
    table = axes[1, 1].table(cellText=summary_data, cellLoc='center', loc='center',
                              colWidths=[0.18, 0.18, 0.18, 0.18, 0.18])
    table.auto_set_font_size(False)
    table.set_fontsize(8)
    table.scale(1, 2)
    for i in range(len(summary_data)):
        for j in range(len(summary_data[0])):
            cell = table[(i, j)]
            if i == 0:
                cell.set_facecolor('#4472C4')
                cell.set_text_props(color='white', fontweight='bold')
            elif i % 2 == 1:
                cell.set_facecolor('#E7E6E6')
            else:
                cell.set_facecolor('#F2F2F2')
    axes[1, 1].set_title('Numerical Method Comparison Summary', fontsize=11, fontweight='bold', pad=20)
    
    plt.suptitle('Scenario 4: Structural Mechanics - Distributed Load Resultant', 
                 fontsize=13, fontweight='bold', y=1.01)
    plt.tight_layout()
    fig.savefig(r'E:\Business woark\Ai business brain\numerical_integration_project\scenario4_beam_load.png', 
                dpi=150, bbox_inches='tight')
    plt.close(fig)
    print('  Chart saved: scenario4_beam_load.png')

# ==================== 主程序 ====================
if __name__ == '__main__':
    print()
    print('=' * 68)
    print('       Definite Integrals in Engineering Applications')
    print('     Trapezoidal Rule vs Simpson'"'"'s Rule - Numerical Integration Demo')
    print('=' * 68)
    print()
    print('  Environment: Python + NumPy + Matplotlib')
    print('  Date: 2026-06-28')
    print()
    
    scenario1_ac_power()
    scenario2_work_energy()
    scenario3_rms_voltage()
    scenario4_beam_load()
    
    print('=' * 68)
    print('  All scenarios completed! Charts saved to project directory.')
    print('=' * 68)
    print()
