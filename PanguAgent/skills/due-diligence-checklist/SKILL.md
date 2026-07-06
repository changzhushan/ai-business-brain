---
name: due-diligence-checklist
description: Comprehensive due diligence framework covering financial, legal, technical, commercial, and operational workstreams. Structured for VC/PE diligence, M&A sell-side preparation, and startup fundraising readiness.
origin: custom
---

# Due Diligence Checklist

Prepare for and navigate investor due diligence across all workstreams. This skill covers what investors will ask, what documents to prepare, how to build a data room, and how to handle red flags when they surface.

## When to Activate

- entering formal investor diligence (post-term sheet or warm lead)
- preparing a data room for a fundraise
- cleaning up internal docs before a diligence process starts
- running self-diligence to find and fix issues before investors do
- supporting a buyer or investor doing diligence on your company

## Architecture

Due diligence typically spans 4–8 weeks, divided into workstreams:

| Workstream | Owner | Documents |
|-----------|-------|-----------|
| **Commercial** | CEO / CRO | Customer contracts, pipeline, market analysis |
| **Financial** | CFO / Finance | P&L, balance sheet, ARR, unit economics |
| **Legal & Cap Table** | Counsel | Incorporation, IP, contracts, employment |
| **Technical / Product** | CTO | Architecture, code quality, roadmap, security |
| **Team & Culture** | CEO / People | Org chart, retention, comp benchmarking |
| **Data & Compliance** | CTO / Legal | Data privacy, SOC2, GDPR, security policies |

## Pre-Diligence: Getting Ready

### Data Room Structure

Create a clean, navigable data room (virtual, password-protected):

```
01_Commercial/
  01_Customer_Contracts/
  02_Pipeline/
  03_Market_Analysis/
  04_Competitive_Landscape/
02_Financial/
  01_Financial_Statements/
  02_ARR_Metrics/
  03_Unit_Economics/
  04_Budget_and_Forecast/
  05_Tax/
03_Legal/
  01_Incorp_Docs/
  02_IP/
  03_Employment/
  04_Board_Minutes/
04_Technical/
  01_Architecture/
  02_Infrastructure/
  03_Security/
  04_Roadmap/
05_Team/
  01_Org_Chart/
  02_Compensation/
  03_Retention/
```

**File naming convention:** `YYYY-MM-DD_Topic_Description.pdf`

### Timeline

| Phase | Duration | Key Activities |
|-------|----------|----------------|
| T-2 weeks | Build data room | Gather and organize all documents |
| T-1 week | Self-audit | Go through checklist yourself, fix issues |
| T+0 | Data room opens | Share with lead investor |
| Weeks 1–2 | Commercial + Financial review | Customer calls, financial deep dive |
| Weeks 2–4 | Legal + Technical review | Code audit, IP assignment check |
| Week 4+ | Management presentations | Founders present to investment committee |
| Week 5–6 | Reference calls | Customer + industry references |
| Close | SPA signing | Definitive agreements |

---

## 1. Commercial Diligence

### Customer Metrics

- [ ] Top 10 customers by revenue (concentration risk: > 30% from one customer is a red flag)
- [ ] Customer logos, contract values, renewal dates
- [ ] Contract terms: annual vs monthly, auto-renewal or not, termination clauses
- [ ] Net Revenue Retention (NRR) — target > 100% for SaaS
- [ ] Gross Revenue Retention (GRR) — target > 85%
- [ ] Churn rate (logo + revenue) per cohort
- [ ] Sales cycle length by segment
- [ ] Top 5 lost deals and the reason

### Sales & Marketing

- [ ] Sales motion: self-serve, inside sales, field sales, channel
- [ ] CAC by channel, blended CAC
- [ ] CAC payback period (target < 12 months)
- [ ] LTV / CAC ratio (target > 3x)
- [ ] Marketing spend efficiency — funnel metrics (MQL → SQL → Opp → Won)
- [ ] Pipeline coverage ratio (pipeline / target)
- [ ] Partner / channel revenue share agreements
- [ ] Customer references list (pre-prepared, 5–10 contacts)

### Market

- [ ] TAM / SAM / SOM with methodology and sources
- [ ] Competitive landscape: direct, indirect, and future threats
- [ ] Market share estimate
- [ ] Regulatory tailwinds or headwinds
- [ ] Key market assumptions and their sensitivity

---

## 2. Financial Diligence

### Core Financials

- [ ] Audited or reviewed financials (last 2–3 years if available)
- [ ] Monthly P&L by department for last 24 months
- [ ] Balance sheet and cash flow statement
- [ ] ARR / MRR build-up (contractions, expansions, new, churned)
- [ ] Cash runway (current burn rate vs cash on hand)
- [ ] Gross margin by product line
- [ ] Revenue recognition policy (ASC 606)

### Unit Economics

- [ ] ARPU / ACV by customer segment
- [ ] Gross margin per segment
- [ ] CAC payback period
- [ ] LTV calculation methodology and assumptions
- [ ] Contribution margin (after variable COGS)
- [ ] Cohort retention curves

### Forecast & Assumptions

- [ ] 12–24 month financial forecast (bottom-up and top-down)
- [ ] Key assumptions with justification
- [ ] Scenario analysis: base, upside, downside
- [ ] Headcount growth plan
- [ ] Capex and infrastructure cost projections

### Spend Analysis

- [ ] Burn rate breakdown by department
- [ ] Infrastructure spend (cloud, hosting, enterprise software)
- [ ] Payroll + benefits (with headcount reconciliation)
- [ ] Marketing spend and ROI by channel
- [ ] Professional services / consultant spend

---

## 3. Legal & Cap Table Diligence

### Corporate Structure

- [ ] Certificate of incorporation and all amendments
- [ ] Bylaws / shareholders agreement
- [ ] Cap table (fully diluted, including all option grants and SAFEs)
- [ ] Board meeting minutes (all material decisions captured)
- [ ] All financing documents (SAFEs, convertible notes, prior round docs)
- [ ] Investor rights agreements
- [ ] List of all jurisdictions where the company is registered to do business
- [ ] Material contracts list (partnerships, reseller agreements, key supplier)

### Intellectual Property

- [ ] Patent filings (status, jurisdiction, claims)
- [ ] Trademark registrations and applications
- [ ] Copyright registrations
- [ ] IP assignment agreements for all founders and employees
- [ ] Open source software audit (what's used, license compliance)
- [ ] Third-party IP licenses (inbound and outbound)
- [ ] Trade secret protection policies
- [ ] IP ownership chain (especially if contractors were involved)
- [ ] Domain name registrations and ownership

**Red flag:** Missing IP assignment from a founder or early employee is the single most common deal-killer. Fix this before diligence starts.

### Employment

- [ ] Employee option grant schedule
- [ ] Employment agreements (standard template and any deviations)
- [ ] Offer letters for all employees
- [ ] Consultant / contractor agreements
- [ ] Employee handbook and HR policies
- [ ] 409A valuation report
- [ ] ESOP plan document and grant records
- [ ] Non-compete / non-solicit agreements (state-specific enforceability)

### Regulatory

- [ ] Industry-specific licenses or permits
- [ ] Data privacy compliance (GDPR, CCPA, PIPL)
- [ ] Insurance policies (D&O, E&O, cyber liability, general liability)
- [ ] Pending or threatened litigation
- [ ] Government investigations or inquiries
- [ ] Export control classifications (if applicable)

---

## 4. Technical Diligence

### Architecture & Code

- [ ] System architecture diagram (current state)
- [ ] Code repository stats (age, contributors, commit frequency)
- [ ] Tech stack inventory (languages, frameworks, databases, queues)
- [ ] API contracts and documentation
- [ ] Database schema documentation
- [ ] Security audit reports (pen test, vulnerability scan)
- [ ] Dependency and vulnerability management process

### Infrastructure & Operations

- [ ] Cloud infrastructure topology (AWS/GCP/Azure)
- [ ] Monthly infrastructure cost and trend
- [ ] Disaster recovery plan and tested RTO/RPO
- [ ] Incident response playbook
- [ ] Monitoring and alerting setup
- [ ] CI/CD pipeline maturity
- [ ] SLA compliance for the last 12 months

### Product

- [ ] Product roadmap (12–18 month horizon)
- [ ] Feature adoption metrics (DAU/MAU, feature usage heatmaps)
- [ ] NPS or CSAT scores
- [ ] Product development velocity (cycle time, deploy frequency)
- [ ] Beta / early-access program structure
- [ ] User research cadence

### Security

- [ ] SOC 2 Type II report (or equivalent)
- [ ] Penetration test results (last 12 months)
- [ ] Data encryption standards (at rest and in transit)
- [ ] Access control policies (SSO, MFA, least privilege)
- [ ] Vendor security assessment process
- [ ] Incident history and lessons learned
- [ ] Bug bounty program (if applicable)

---

## 5. Team & Culture Diligence

### Leadership

- [ ] Org chart with reporting lines
- [ ] Founder bios and background checks
- [ ] Key person dependency analysis (who would break the company if they left)
- [ ] Succession plan for each C-level
- [ ] Board composition and meeting cadence

### Culture & Retention

- [ ] Employee turnover history (last 24 months, voluntary vs involuntary)
- [ ] eNPS or employee survey results
- [ ] Compensation benchmarking (by role against market)
- [ ] DEI metrics
- [ ] Remote/hybrid policy
- [ ] Employee satisfaction initiatives

### Compensation

- [ ] Salary bands by level
- [ ] Equity grants by role and level
- [ ] Bonus/commission plans (especially for sales)
- [ ] 409A compliance for option pricing
- [ ] Retention risk assessment (who is underwater on their options)

---

## 6. Data & Compliance Diligence

- [ ] Data mapping: what data is collected, stored, shared
- [ ] Data processing agreements with subprocessors
- [ ] Data retention and deletion policies
- [ ] Consent management framework (if applicable)
- [ ] Cross-border data transfer mechanisms (SCCs, BCRs)
- [ ] Subprocessor list and due diligence
- [ ] Privacy policy and terms of service (audited for compliance)
- [ ] Cookie policy (if web-facing)
- [ ] AI/ML model governance (training data provenance, bias testing)

---

## Responding to Red Flags

When a diligence concern surfaces, do NOT:

- **Hide it.** Experienced investors have seen everything. Hidden issues destroy trust.
- **Blame someone else.** "Our previous lawyer..." makes you look like you don't own your company.
- **Make promises you can't keep.** "We'll fix it by next week" when it'll take 3 months.

**Do:**
- Acknowledge the issue and explain what happened
- Show that you've already started fixing it
- Estimate the timeline and cost to resolve
- Offer to let them bring in their own experts to verify

### Common red flags and responses

| Red Flag | How to Handle |
|----------|---------------|
| Missing IP assignment | Get it signed before diligence starts. If the person is gone, get a confirmatory assignment or file for correction. |
| Customer concentration | Show the diversification plan, pipeline of new logos, and time-to-diversify. |
| High burn with unclear path | Provide detailed cost reduction plan or revenue growth milestones. Show specific levers. |
| Incomplete financials | Acknowledge it. Explain what you have. Show improving financial processes. |
| Security incident | Full disclosure: what happened, what was impacted, how you fixed it, what you changed to prevent recurrence. |
| Founder departures | Explain the departure (amicable or not), what changed in the company, and why the remaining team is stronger. |

## Quality Gate

Before opening the data room:
- [ ] Every document exists and is named consistently
- [ ] IP assignment confirmed for all founders and key employees
- [ ] Cap table is fully diluted and clean
- [ ] Financial statements tie to ARR build-up and bank statements
- [ ] Security audit reports are current (< 12 months)
- [ ] Customer references list ready and contacts have been briefed
- [ ] Common red flags identified and prepared responses
- [ ] Counsel has reviewed data room for privilege/privacy
