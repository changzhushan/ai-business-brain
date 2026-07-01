# -*- coding: utf-8 -*-
"""VaR (Value at Risk) 回测实战"""
import numpy as np
from scipy.stats import norm
from datetime import datetime, timedelta

class VaRBacktester:
    def __init__(self, initial_capital=1000000, confidence=0.95):
        self.initial_capital = initial_capital
        self.confidence = confidence
        self.returns_data = None
        self.backtest_results = None

    def generate_stock_data(self, days=500, mu=0.0004, sigma=0.02, S0=100):
        np.random.seed(2026)
        returns = np.random.normal(mu, sigma, days)
        prices = S0 * np.exp(np.cumsum(returns))
        dates = [datetime(2025,1,2)+timedelta(days=i) for i in range(days)]
        self.returns_data = {"dates":dates,"prices":prices,"returns":returns}
        return self.returns_data

    def load_real_data(self, prices_array):
        self.returns_data = {"prices":np.array(prices_array),"returns":np.diff(np.log(prices_array))}
        return self.returns_data

    def parametric_var(self, pv=1000000, hp=1, mu=0.0004, sigma=0.02):
        z = norm.ppf(self.confidence)
        var_val = pv * (z*sigma - mu) * np.sqrt(hp)
        return {"method":"parametric","var_amount":var_val,"var_pct":var_val/pv*100,"z_score":z,"hp":hp}

    def historical_var(self, pv=1000000, hp=1):
        if self.returns_data is None or "returns" not in self.returns_data:
            raise ValueError("请先调用 generate_stock_data()")
        ret = self.returns_data["returns"]
        if hp > 1:
            roll = [np.sum(ret[i:i+hp]) for i in range(len(ret)-hp+1)]
            ret = np.array(roll)
        vp = -np.percentile(ret,(1-self.confidence)*100)
        wa = -np.min(ret)
        ae = np.mean(ret[ret<-vp]) if np.any(ret<-vp) else vp
        return {"method":"historical","var_amount":pv*vp,"var_pct":vp*100,"hp":hp,"worst_pct":wa*100,"avg_exceed_pct":ae*100}

    def monte_carlo_var(self, pv=1000000, hp=10, n_sim=100000, mu=0.0004, sigma=0.02):
        np.random.seed(2026)
        dr = mu*hp; df = sigma*np.sqrt(hp)
        lr = np.random.normal(dr, df, n_sim)
        pr = np.exp(lr)-1
        vp = -np.percentile(pr,(1-self.confidence)*100)
        return {"method":"monte_carlo","var_amount":pv*vp,"var_pct":vp*100,"n_sim":n_sim,"hp":hp,"mean_ret":np.mean(pr),"std_ret":np.std(pr)}

    def es_cvar(self, pv=1000000):
        if self.returns_data is None or "returns" not in self.returns_data:
            raise ValueError("请先调用 generate_stock_data()")
        ret = self.returns_data["returns"]
        vp = np.percentile(ret,(1-self.confidence)*100)
        tail = ret[ret<=vp]
        es = -np.mean(tail) if len(tail)>0 else -vp
        return {"method":"cvar","es_amount":pv*es,"es_pct":es*100,"n_tail":len(tail),"var_thresh_pct":vp*100}

    def backtest(self, pv=1000000, method="parametric"):
        if self.returns_data is None or "returns" not in self.returns_data:
            raise ValueError("请先调用 generate_stock_data()")
        ret = self.returns_data["returns"]
        n = len(ret)
        if method=="parametric":
            me=np.mean(ret); se=np.std(ret); z=norm.ppf(self.confidence)
            vd = pv*(z*se-me)
        elif method=="historical":
            vd = -np.percentile(ret,(1-self.confidence)*100)*pv
        else:
            raise ValueError("Unknown method: "+method)
        pnl = pv * ret
        br = pnl < -vd
        nb = int(np.sum(br))
        pe = 1 - self.confidence
        ns = n - nb
        if nb>0 and ns>0:
            lr_stat = -nb*np.log(pe)-ns*np.log(1-pe)+n*np.log(nb/n)+ns*np.log(1-nb/n)
        else:
            lr_stat = 0
        dates = self.returns_data.get("dates",[None]*n)
        res_list = []
        for i in range(n):
            res_list.append({"date":dates[i],"return":float(ret[i]),"pnl":float(pnl[i]),"var":float(vd),"breach":bool(br[i])})
        self.backtest_results = {"method":method,"pv":pv,"conf":self.confidence,"n":n,"nb":nb,"br_rate":nb/n,"pe":pe,"lr":float(lr_stat),"passed":lr_stat<3.841,"res":res_list}
        return self.backtest_results

    def print_backtest_report(self):
        if self.backtest_results is None:
            print("请先运行 backtest()"); return
        r = self.backtest_results
        print("="*65)
        print("  VaR 回测报告 (%s 法, %d%% 置信度)" % (r["method"],int(r["conf"]*100)))
        print("="*65)
        print("  组合价值: $%s" % format(r["pv"],",.0f"))
        print("  观测天数: %d" % r["n"])
        print("  突破次数: %d / %d (%.2f%%)" % (r["nb"],r["n"],r["br_rate"]*100))
        print("  LR 统计量: %.4f (临界值 3.841)" % r["lr"])
        st = "通过" if r["passed"] else "未通过"
        print("  检验结果: %s" % st)
        print("="*65)
        recent = r["res"][-10:]
        print("")
        print("  最近 10 个交易日:")
        hdr = "  %-15s %+10s %+12s %+12s %s" % ("Date","Return","PnL","VaR","Trigger")
        print(hdr)
        print("  "+"-"*60)
        for item in recent:
            bm = "YES ***" if item["breach"] else "No"
            ds = str(item["date"]) if item["date"] else "Day N/A"
            if len(ds)>15: ds=ds[:12]+"..."
            line = "  %-15s %+10.4f %+12.2f %+12.2f %s" % (ds,item["return"],item["pnl"],item["var"],bm)
            print(line)
        print("")

if __name__=="__main__":
    bt = VaRBacktester(initial_capital=1000000, confidence=0.95)
    print("生成模拟股票数据...")
    bt.generate_stock_data(days=500, mu=0.0004, sigma=0.02, S0=100)
    print("")
    print("=== 1. 参数法 VaR (1天) ===")
    vp = bt.parametric_var()
    print("  VaR = $%.2f (%.2f%%)" % (vp["var_amount"],vp["var_pct"]))
    print("")
    print("=== 2. 历史模拟法 VaR (1天) ===")
    vh = bt.historical_var()
    print("  VaR = $%.2f (%.2f%%)" % (vh["var_amount"],vh["var_pct"]))
    print("")
    print("=== 3. 蒙特卡洛 VaR (10天) ===")
    vm = bt.monte_carlo_var(hp=10)
    print("  VaR = $%.2f (%.2f%%)" % (vm["var_amount"],vm["var_pct"]))
    print("")
    print("=== 4. CVaR / Expected Shortfall ===")
    ec = bt.es_cvar()
    print("  CVaR = $%.2f (%.2f%%)" % (ec["es_amount"],ec["es_pct"]))
    print("  尾部观测数: %d" % ec["n_tail"])
    print("")
    print("=== 5. 回测 (Kupiec POF Test) ===")
    bt.backtest(method="parametric")
    bt.print_backtest_report()
    print("")
    print("=== 6. 历史模拟法回测 ===")
    bt.backtest(method="historical")
    bt.print_backtest_report()
