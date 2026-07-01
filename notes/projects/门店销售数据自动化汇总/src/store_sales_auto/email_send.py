# ============================================================
# 邮件推送模块
# 定时发送日报至管理层
# ============================================================

import smtplib
import logging
from email.mime.multipart import MIMEMultipart
from email.mime.text import MIMEText
from email.mime.base import MIMEBase
from email import encoders
from pathlib import Path
import pandas as pd

logger = logging.getLogger(__name__)


def send_daily_report(config, profit_data, chart_files):
    """
    发送每日销售报告邮件
    
    参数:
        config: 配置字典
        profit_data: 汇总数据 DataFrame
        chart_files: 图表文件路径列表
    """
    email_cfg = config["email"]
    
    if not email_cfg.get("enabled"):
        logger.info("邮件推送未启用")
        return
    
    # 构建邮件
    msg = MIMEMultipart()
    msg["From"] = email_cfg["sender"]
    msg["To"] = ", ".join(email_cfg["receivers"])
    msg["Subject"] = f"门店销售日报 - {pd.Timestamp.now().strftime('%Y-%m-%d')}"
    
    # 邮件正文
    total_sales = profit_data["销售额"].sum()
    total_cost = profit_data["成本"].sum()
    total_profit = total_sales - total_cost
    
    body = f"""
<html>
<body>
<h2>📊 门店销售日报</h2>
<p>生成时间：{pd.Timestamp.now().strftime('%Y-%m-%d %H:%M')}</p>

<h3>核心指标</h3>
<ul>
    <li>总销售额：<strong>¥{total_sales:,.2f}</strong></li>
    <li>总成本：<strong>¥{total_cost:,.2f}</strong></li>
    <li>总毛利：<strong>¥{total_profit:,.2f}</strong></li>
    <li>毛利率：<strong>{total_profit/total_sales*100:.1f}%</strong></li>
</ul>

<h3>各门店表现</h3>
<table border="1" cellpadding="5">
    <tr>
        <th>门店</th>
        <th>销售额</th>
        <th>毛利</th>
        <th>毛利率</th>
    </tr>
"""
    
    store_stats = profit_data.groupby("门店").agg(
        销售额=("销售额", "sum"),
        成本=("成本", "sum"),
    ).assign(
        毛利=lambda x: x["销售额"] - x["成本"],
        毛利率=lambda x: x["毛利"] / x["销售额"]
    )
    
    for store, row in store_stats.iterrows():
        body += f"""
    <tr>
        <td>{store}</td>
        <td>¥{row['销售额']:,.2f}</td>
        <td>¥{row['毛利']:,.2f}</td>
        <td>{row['毛利率']*100:.1f}%</td>
    </tr>
"""
    
    body += """
</table>

<p><em>详细报表和图表请查看附件。</em></p>
</body>
</html>
"""
    
    msg.attach(MIMEText(body, "html", "utf-8"))
    
    # 附加图表
    for chart_file in chart_files:
        path = Path(chart_file)
        if path.exists():
            with open(path, "rb") as f:
                part = MIMEBase("application", "octet-stream")
                part.set_payload(f.read())
            encoders.encode_base64(part)
            part.add_header(
                "Content-Disposition",
                f"attachment; filename={path.name}"
            )
            msg.attach(part)
            logger.info(f"已附加图表: {path.name}")
    
    # 发送邮件
    try:
        if email_cfg.get("smtp_port") == 465:
            # SSL 方式
            server = smtplib.SMTP_SSL(
                email_cfg["smtp_server"],
                email_cfg["smtp_port"]
            )
        else:
            # STARTTLS 方式
            server = smtplib.SMTP(
                email_cfg["smtp_server"],
                email_cfg.get("smtp_port", 587)
            )
            server.starttls()
        
        server.login(email_cfg["sender"], email_cfg["password"])
        server.sendmail(
            email_cfg["sender"],
            email_cfg["receivers"],
            msg.as_string()
        )
        server.quit()
        
        logger.info(f"邮件发送成功 → {', '.join(email_cfg['receivers'])}")
        
    except Exception as e:
        logger.error(f"邮件发送失败: {e}")
        raise
