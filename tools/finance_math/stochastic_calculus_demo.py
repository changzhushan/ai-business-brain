# -*- coding: utf-8 -*-
"""随机微积分直观解释"""
import numpy as np

class StochasticCalculusDemo:
    def __init__(self):
        self.results = {}

    def brownian_motion(self, n_steps=1000, T=1.0, seed=42):
        np.random.seed(seed)
        dt = T / n_steps
        dW = np.random.normal(0, np.sqrt(dt), n_steps)
        W = np.concatenate([[0], np.cumsum(dW)])
        t = np.linspace(0, T, n_steps + 1)
        qv = np.sum(dW**2)
        tv = np.sum(np.abs(dW))/np.sqrt(dt)
        self.results["brownian"] = {"time":t,"W":W,"dt":dt,"final":W[-1],"max":float(np.max(W)),"min":float(np.min(W)),"qv":qv,"tv":tv}
        return self.results["brownian"]

    def geometric_brownian_motion(self, S0=100, mu=0.08, sigma=0.20, n_steps=1000, T=1.0):
        np.random.seed(42)
        dt = T / n_steps
        dW = np.random.normal(0, np.sqrt(dt), n_steps)
        W = np.concatenate([[0], np.cumsum(dW)])
        t = np.linspace(0, T, n_steps + 1)
        S = S0 * np.exp((mu - 0.5*sigma**2)*t + sigma*W)
        S_wrong = S0 * np.exp(mu*t + sigma*W)
        self.results["gbm"] = {"time":t,"S":S,"W":W,"S0":S0,"mu":mu,"sigma":sigma,"S_final":float(S[-1]),"S_wrong":float(S_wrong[-1]),"ito_corr":-0.5*sigma**2*T}
        return self.results["gbm"]

    def itos_lemma_demo(self, n_paths=10000, T=1.0, n_steps=100):
        np.random.seed(42)
        dt = T/n_steps
        S0 = 100; mu = 0.08; sigma = 0.20
        actual_means = []
        theory_means = []
        for _ in range(n_paths):
            dW = np.random.normal(0, np.sqrt(dt), n_steps)
            S = S0
            for i in range(n_steps):
                dS = mu*S*dt + sigma*S*dW[i]
                S = S + dS
            actual_means.append(np.log(S/S0))
            W_T = np.sum(dW)
            theory_means.append((mu-0.5*sigma**2)*T + sigma*W_T)
        aa = np.array(actual_means)
        ta = np.array(theory_means)
        self.results["itos"] = {"actual_mean":float(np.mean(aa)),"actual_std":float(np.std(aa)),"theory_mean":float(np.mean(ta)),"theory_std":float(np.std(ta)),"expected_mean":(mu-0.5*sigma**2)*T,"expected_std":sigma*np.sqrt(T),"n_paths":n_paths}
        return self.results["itos"]

    def print_full_explanation(self):
        print("="*70)
        print("  随机微积分直观解释")
        print("="*70)
        print("")
        print("【1】布朗运动 (Wiener 过程) W(t)")
        print("  - W(0)=0, 连续但处处不可导")
        print("  - 增量独立: W(t+s)-W(t) ~ N(0, s)")
        print("  - 二次变差: sum(dW^2) -> T (有限)")
        print("  - 总变差: sum(|dW|) -> 无穷 (发散)")
        print("  => 这就是无限震荡的含义")
        print("")
        print("【2】几何布朗运动 (GBM): dS = mu*S*dt + sigma*S*dW")
        print("  - 资产价格的标准模型")
        print("  - S(t) = S0 * exp((mu - sigma^2/2)*t + sigma*W(t))")
        print("  - exp 保证 S > 0")
        print("  - 对数收益率 ~ N((mu-sigma^2/2)*t, sigma^2*t)")
        print("")
        print("【3】伊藤引理 (Itos Lemma)")
        print("  普通微积分: df = f(S)*dS")
        print("  随机微积分: df = f(S)*dS + 0.5*f(2)(S)*(dS)^2")
        print("  核心差异: (dS)^2 ~ sigma^2*S^2*dt != 0")
        print("  这就是伊藤修正项 -sigma^2/2 的来源")
        print("")
        print("【4】为什么金融用 Ito 不用 Stratonovich?")
        print("  - Ito: 非 anticipate (只看过去), 是鞅 => 无套利")
        print("  - Stratonovich: 用中点, 需要预见未来 => 金融不适用")
        print("")
        print("【5】Ito 引理在 BSM 中的角色")
        print("  1. 对 V(S,t) 应用 Ito 引理得到 dV")
        print("  2. 构造组合 Pi = V - Delta*S, 取 Delta=dV/dS 消除 dW")
        print("  3. 无风险组合收益率 = r*Pi*dt => BSM PDE")
        print("  4. 求解 PDE => BS 公式")
        print("")
        if "brownian" in self.results:
            b = self.results["brownian"]
            print("【数值示例】布朗运动 (n=%d步)" % len(b["time"]))
            print("  最终位置: %.4f" % b["final"])
            print("  最大值: %.4f" % b["max"])
            print("  最小值: %.4f" % b["min"])
            print("  二次变差: %.4f (理论=1.0)" % b["qv"])
            print("  总变差(缩放): %.4f (趋向无穷)" % b["tv"])
            print("")
        if "gbm" in self.results:
            g = self.results["gbm"]
            print("【数值示例】GBM (S0=%.0f, mu=%.2f, sigma=%.2f)" % (g["S0"],g["mu"],g["sigma"]))
            print("  模拟终点: %.2f" % g["S_final"])
            print("  忽略修正的错误值: %.2f" % g["S_wrong"])
            print("  偏差: %.2f%%" % ((g["S_wrong"]-g["S_final"])/g["S_final"]*100))
            print("  伊藤修正项: %.4f" % g["ito_corr"])
            print("")
        if "itos" in self.results:
            it = self.results["itos"]
            print("【伊藤引理验证】(n=%d条路径)" % it["n_paths"])
            print("  实际均值: %.6f" % it["actual_mean"])
            print("  理论均值: %.6f" % it["expected_mean"])
            print("  实际标准差: %.6f" % it["actual_std"])
            print("  理论标准差: %.6f" % it["expected_std"])
        print("")
        print("="*70)

if __name__=="__main__":
    demo = StochasticCalculusDemo()
    print("生成布朗运动路径...")
    demo.brownian_motion()
    print("生成几何布朗运动路径...")
    demo.geometric_brownian_motion()
    print("验证伊藤引理...")
    demo.itos_lemma_demo()
    print("")
    print("伊藤修正项解释:")
    print("  泰勒展开: df(S+dS) = f(S)+f(S)dS+0.5*f(2)(S)(dS)^2")
    print("  普通微积分中, (dS)^2 是高阶小量可忽略")
    print("  但随机微积分中, dS~sigma*S*dW, 所以 (dS)^2~sigma^2*S^2*dW^2=sigma^2*S^2*dt")
    print("  这意味着 (dS)^2 与 dt 同阶, 不能忽略!")
    print("  对于 f(S)=ln(S): d(ln S) = (mu-sigma^2/2)dt + sigma*dW")
    print("")
    print("Ito 积分 vs Stratonovich 积分:")
    print("  Ito: 使用左端点评估被积函数 (非 anticipate, 适合金融)")
    print("  Stratonovich: 使用中点评估 (保持链式法则, 适合物理)")
    print("  关系: Ito = Stratonovich - 0.5 * <f,g> (协变差修正)")
    print("")
    demo.print_full_explanation()
