# -*- coding: utf-8 -*-
"""Black-Scholes-Merton 完整推导过程"""

import numpy as np
from scipy.stats import norm


class BSMDerivation:
    """Black-Scholes-Merton 期权定价模型的完整推导与验证"""

    def __init__(self):
        self.results = {}

    def step1_gbm(self, S0=100, mu=0.08, sigma=0.20, T=1.0, n_paths=5):
        """几何布朗运动: dS = mu*S*dt + sigma*S*dW
        解: S(T) = S0 * exp((mu - sigma^2/2)*T + sigma*W(T))"""
        np.random.seed(42)
        dt = 0.01
        steps = int(T / dt)
        times = np.linspace(0, T, steps + 1)
        paths = []
        for _ in range(n_paths):
            dW = np.random.normal(0, np.sqrt(dt), steps)
            log_ret = (mu - 0.5 * sigma**2) * dt + sigma * dW
            prices = S0 * np.exp(np.cumsum(log_ret))
            paths.append(np.insert(prices, 0, S0))
        self.results["gbm"] = {"S0": S0, "mu": mu, "sigma": sigma, "T": T,
                               "paths": paths, "times": times}
        arr = np.array(paths)
        self.results["gbm"]["simulated_mean"] = arr.mean(axis=0)
        self.results["gbm"]["theoretical_mean"] = S0 * np.exp(mu * times)
        return self.results["gbm"]

    def step2_ito_lemma(self):
        """伊藤引理: d(ln S) = (mu - sigma^2/2)dt + sigma*dW"""
        self.results["ito"] = {
            "statement": (
                "若 dS = mu*S*dt + sigma*S*dW, 对 f(S,t) 有:\n"
                "df = (df/dt + mu*S*df/dS + 0.5*sigma^2*S^2*d2f/dS^2)dt + sigma*S*df/dS*dW\n\n"
                "令 f = ln(S): d(ln S) = (mu - sigma^2/2)dt + sigma*dW\n"
                "积分: ln(S_T/S_0) = (mu - sigma^2/2)*T + sigma*W(T)\n"
                "=> S_T = S_0 * exp((mu - sigma^2/2)*T + sigma*W(T))"
            )
        }
        return self.results["ito"]

    def step3_pde_derivation(self):
        """BSM PDE 推导: 构造无风险组合 -> 无套利定价"""
        self.results["pde"] = {
            "derivation": [
                {"stage": "步骤1", "content": "定义组合: Pi = V - Delta*S"},
                {"stage": "步骤2", "content": "伊藤引理: dV = (dV/dt + mu*S*dV/dS + 0.5*sigma^2*S^2*d2V/dS^2)dt + sigma*S*dV/dS*dW"},
                {"stage": "步骤3", "content": "组合微分: dPi = dV - Delta*dS"},
                {"stage": "步骤4", "content": "Delta 对冲: 取 Delta = dV/dS, 消除 dW 项"},
                {"stage": "步骤5", "content": "无套利: dPi = r*Pi*dt = r*(V - S*dV/dS)*dt"},
                {"stage": "步骤6", "content": "BSM PDE: dV/dt + 0.5*sigma^2*S^2*d2V/dS^2 + r*S*dV/dS - r*V = 0"}
            ],
            "boundary_conditions": {"call": "V(S,T) = max(S - K, 0)", "put": "V(S,T) = max(K - S, 0)"}
        }
        return self.results["pde"]

    def step4_analytical_solution(self):
        """BSM PDE 求解得到解析公式"""
        self.results["solution"] = {
            "call": "C = S0*N(d1) - K*exp(-rT)*N(d2)",
            "put": "P = K*exp(-rT)*N(-d2) - S0*N(-d1)",
            "d1": "d1 = [ln(S0/K) + (r + sigma^2/2)*T] / (sigma*sqrt(T))",
            "d2": "d2 = d1 - sigma*sqrt(T)",
            "parity": "C - P = S0 - K*exp(-rT)"
        }
        return self.results["solution"]

    def step5_greeks(self):
        """希腊字母推导"""
        self.results["greeks"] = {
            "delta": "Delta_call = N(d1)",
            "gamma": "Gamma = n(d1) / (S*sigma*sqrt(T))",
            "theta": "Theta_call = -S*n(d1)*sigma/(2*sqrt(T)) - r*K*exp(-rT)*N(d2)",
            "vega": "Vega = S*n(d1)*sqrt(T)",
            "rho": "Rho_call = K*T*exp(-rT)*N(d2)"
        }
        return self.results["greeks"]

    def numerical_verification(self, S0=100, K=100, T=1.0, r=0.05, sigma=0.20):
        """蒙特卡洛模拟验证 BSM 解析解"""
        np.random.seed(123)
        n_sim = 100000
        Z = np.random.standard_normal(n_sim)
        ST = S0 * np.exp((r - 0.5 * sigma**2) * T + sigma * np.sqrt(T) * Z)
        call_payoffs = np.maximum(ST - K, 0)
        put_payoffs = np.maximum(K - ST, 0)
        call_mc = np.exp(-r * T) * np.mean(call_payoffs)
        put_mc = np.exp(-r * T) * np.mean(put_payoffs)
        d1 = (np.log(S0 / K) + (r + 0.5 * sigma**2) * T) / (sigma * np.sqrt(T))
        d2 = d1 - sigma * np.sqrt(T)
        call_bsm = S0 * norm.cdf(d1) - K * np.exp(-r * T) * norm.cdf(d2)
        put_bsm = K * np.exp(-r * T) * norm.cdf(-d2) - S0 * norm.cdf(-d1)
        n_d1 = norm.pdf(d1)
        call_delta = norm.cdf(d1)
        call_gamma = n_d1 / (S0 * sigma * np.sqrt(T))
        call_theta_daily = (-S0 * n_d1 * sigma / (2 * np.sqrt(T)) - r * K * np.exp(-r * T) * norm.cdf(d2))
        call_vega = S0 * n_d1 * np.sqrt(T) / 100
        self.results["verification"] = {
            "params": {"S0": S0, "K": K, "T": T, "r": r, "sigma": sigma},
            "call": {"bsm": call_bsm, "mc": call_mc, "error": abs(call_bsm - call_mc),
                     "mc_se": np.exp(-r*T) * np.std(call_payoffs) / np.sqrt(n_sim)},
            "put": {"bsm": put_bsm, "mc": put_mc, "error": abs(put_bsm - put_mc)},
            "greeks": {"delta": call_delta, "gamma": call_gamma,
                       "theta_annual": call_theta_daily,
                       "vega": call_vega},
            "n_sim": n_sim
        }
        return self.results["verification"]

    def print_summary(self):
        """打印完整推导摘要"""
        print("=" * 70)
        print("  Black-Scholes-Merton 模型完整推导摘要")
        print("=" * 70)
        print("\n【假设】")
        print("  - 标的资产: dS = mu*S*dt + sigma*S*dW")
        print("  - 无风险利率 r 常数, 无交易成本, 允许卖空")
        print("\n【伊藤引理】")
        print("  d(ln S) = (mu - sigma^2/2)dt + sigma*dW")
        print("  => S_T = S_0 * exp((mu - sigma^2/2)*T + sigma*W(T))")
        print("\n【无风险组合】")
        print("  组合 Pi = V - Delta*S, 取 Delta = dV/dS 消除风险")
        print("  无套利: dPi = r*Pi*dt")
        print("  => BSM PDE: dV/dt + 0.5*sigma^2*S^2*d2V/dS^2 + r*S*dV/dS - r*V = 0")
        print("\n【解析解】")
        print("  看涨: C = S0*N(d1) - K*exp(-rT)*N(d2)")
        print("  看跌: P = K*exp(-rT)*N(-d2) - S0*N(-d1)")
        print("  d1 = [ln(S0/K) + (r + sigma^2/2)*T] / (sigma*sqrt(T))")
        print("  d2 = d1 - sigma*sqrt(T)")
        print("\n【希腊字母】")
        print("  Delta = N(d1),  Gamma = n(d1)/(S*sigma*sqrt(T))")
        print("  Theta = 时间衰减,  Vega = S*n(d1)*sqrt(T)")
        if "verification" in self.results:
            v = self.results["verification"]
            p = v["params"]
            print(f"\n【数值验证】(S0={p['S0']}, K={p['K']}, T={p['T']}, r={p['r']}, sigma={p['sigma']})")
            print(f"  蒙特卡洛次数: {v['n_sim']:,}")
            print(f"  看涨期权: BSM=, MC=, 误差=")
            print(f"  看跌期权: BSM=, MC=, 误差=")
            g = v["greeks"]
            print(f"  Greeks: Delta={g['delta']:.4f}, Gamma={g['gamma']:.4f}, Theta(年)={g['theta_annual']:.4f}, Vega={g['vega']:.4f}")
        print("\n" + "=" * 70)


if __name__ == "__main__":
    bsm = BSMDerivation()
    bsm.step1_gbm()
    bsm.step2_ito_lemma()
    bsm.step3_pde_derivation()
    bsm.step4_analytical_solution()
    bsm.step5_greeks()
    bsm.numerical_verification()
    bsm.print_summary()
