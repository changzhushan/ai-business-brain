# -*- coding: utf-8 -*-
"""完整期权定价工具箱"""
import numpy as np
from scipy.stats import norm

class OptionPricingEngine:
    def __init__(self, S0=100, K=100, T=1.0, r=0.05, sigma=0.20, dividend=0.0):
        self.S0=S0; self.K=K; self.T=T; self.r=r; self.sigma=sigma; self.q=dividend

    def bsm_price(self, optype="call"):
        d1=(np.log(self.S0/self.K)+(self.r-self.q+0.5*self.sigma**2)*self.T)/(self.sigma*np.sqrt(self.T))
        d2=d1-self.sigma*np.sqrt(self.T)
        if optype=="call":
            return self.S0*np.exp(-self.q*self.T)*norm.cdf(d1)-self.K*np.exp(-self.r*self.T)*norm.cdf(d2)
        else:
            return self.K*np.exp(-self.r*self.T)*norm.cdf(-d2)-self.S0*np.exp(-self.q*self.T)*norm.cdf(-d1)

    def bsm_greeks(self, optype="call"):
        d1=(np.log(self.S0/self.K)+(self.r-self.q+0.5*self.sigma**2)*self.T)/(self.sigma*np.sqrt(self.T))
        d2=d1-self.sigma*np.sqrt(self.T)
        nd1=norm.pdf(d1)
        eqT=np.exp(-self.q*self.T)
        erT=np.exp(-self.r*self.T)
        if optype=="call":
            delta=eqT*norm.cdf(d1)
            theta=(-self.S0*eqT*nd1*self.sigma/(2*np.sqrt(self.T))-self.r*self.K*erT*norm.cdf(d2)+self.q*self.S0*eqT*norm.cdf(d1))
            rho=self.K*self.T*erT*norm.cdf(d2)
        else:
            delta=-eqT*norm.cdf(-d1)
            theta=(-self.S0*eqT*nd1*self.sigma/(2*np.sqrt(self.T))+self.r*self.K*erT*norm.cdf(-d2)+self.q*self.S0*eqT*norm.cdf(-d1))
            rho=-self.K*self.T*erT*norm.cdf(-d2)
        gamma=eqT*nd1/(self.S0*self.sigma*np.sqrt(self.T))
        vega=self.S0*eqT*nd1*np.sqrt(self.T)/100
        return {"delta":delta,"gamma":gamma,"theta":theta,"vega":vega,"rho":rho}

    def binomial_tree(self, optype="call", n_steps=100):
        dt=self.T/n_steps
        u=np.exp(self.sigma*np.sqrt(dt))
        d=1.0/u
        p=(np.exp((self.r-self.q)*dt)-d)/(u-d)
        # 只保留最后两层计算价格，避免大矩阵内存问题
        V = np.zeros(n_steps+1)
        for i in range(n_steps+1):
            Si = self.S0 * u**(n_steps-2*i)
            if optype=="call": V[i]=max(Si-self.K,0)
            else: V[i]=max(self.K-Si,0)
        for j in range(n_steps-1,-1,-1):
            V_new = np.zeros(j+1)
            for i in range(j+1):
                V_new[i] = np.exp(-self.r*dt)*(p*V[i]+(1-p)*V[i+1])
            V = V_new
        return {"price":V[0],"n_steps":n_steps}

    def finite_difference(self, optype="call", n_S=100, n_t=100, S_max=None):
        if S_max is None: S_max=self.K*4.0
        dS=S_max/n_S; dt=self.T/n_t
        S_grid=np.linspace(0,S_max,n_S+1)
        V=np.zeros(n_S+1)
        if optype=="call": V[:]=np.maximum(S_grid-self.K,0)
        else: V[:]=np.maximum(self.K-S_grid,0)
        for step in range(n_t):
            V_old = V.copy()
            V_new = np.zeros(n_S+1)
            for i in range(1,n_S):
                S=S_grid[i]
                dVdS=(V_old[i+1]-V_old[i-1])/(2*dS)
                d2VdS2=(V_old[i+1]-2*V_old[i]+V_old[i-1])/(dS**2)
                dVdt = -self.r*V_old[i] + self.r*S*dVdS + 0.5*self.sigma**2*S**2*d2VdS2
                V_new[i] = V_old[i] - dt*dVdt
            if optype=="call":
                V_new[0] = 0
                V_new[n_S] = S_max - self.K*np.exp(-self.r*(self.T-(step+1)*dt))
            else:
                V_new[0] = self.K*np.exp(-self.r*(self.T-(step+1)*dt))
                V_new[n_S] = self.K*np.exp(-self.r*(self.T-(step+1)*dt))
            V = V_new
        idx = int(self.S0/dS)
        return {"price":float(V[max(0,min(idx,n_S))]),"n_S":n_S,"n_t":n_t}

    def implied_volatility(self, market_price, optype="call", tol=1e-8, max_iter=100):
        sigma=0.3
        for i in range(max_iter):
            eng=OptionPricingEngine(self.S0,self.K,self.T,self.r,sigma,self.q)
            mp=eng.bsm_price(optype); gr=eng.bsm_greeks(optype)
            vega=gr["vega"]*100; diff=mp-market_price
            if abs(diff)<tol: return sigma,i+1
            if abs(vega)<1e-12: break
            sigma-=diff/vega; sigma=max(sigma,0.001)
        return sigma,max_iter

    def summary(self, optype="call"):
        bp=self.bsm_price(optype)
        gr=self.bsm_greeks(optype)
        b100=self.binomial_tree(optype,100)["price"]
        b500=self.binomial_tree(optype,500)["price"]
        fd=self.finite_difference(optype)["price"]
        print("="*60)
        print(f"  期权定价综合报告 ({optype.upper()})")
        print("="*60)
        print(f"  标的: S0={self.S0}, K={self.K}, T={self.T}年, r={self.r}, sigma={self.sigma}")
        print(f"  BSM解析解:  ${bp:.4f}")
        print(f"  二叉树(100步): ${b100:.4f}")
        print(f"  二叉树(500步): ${b500:.4f}")
        print(f"  有限差分:     ${fd:.4f}")
        print(f"  Greeks:")
        for k,v in gr.items(): print(f"    {k}: {v:.4f}")
        print("="*60)
        return {"bsm":bp,"bin100":b100,"bin500":b500,"fd":fd,"greeks":gr}

if __name__=="__main__":
    engine=OptionPricingEngine(S0=100,K=100,T=1.0,r=0.05,sigma=0.20)
    engine.summary("call")
    print()
    engine.summary("put")

    market_price = engine.bsm_price("call")
    iv,iters = engine.implied_volatility(market_price, "call")
    print(f"\n隐含波动率验证 (市场价格=${market_price:.4f}): {iv:.4%}, 迭代 {iters} 次")
