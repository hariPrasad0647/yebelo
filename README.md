# 📈 RSI Data Streaming Project

## 🧭 Overview
This project demonstrates a **real-time data streaming pipeline** using **Redpanda, Rust, Python, and Next.js**.  
It reads live or historical trade data, calculates the **Relative Strength Index (RSI)** for multiple tokens,  
and displays dynamic RSI and price charts on a web dashboard.

---

## 🧩 Architecture Overview

+-------------------+ +------------------+ +---------------------+ +----------------+
| CSV Producer | ---> | Redpanda Broker| ---> | Rust RSI Processor | ---> | Next.js UI |
| (Python) | | (Kafka-compatible)| | (Consumes & Publishes)| | (Visualizes RSI)|
+-------------------+ +------------------+ +---------------------+ +----------------+


### Components
1. **Redpanda (Docker)** – Kafka-compatible broker for message streaming.  
2. **Python Producer** – Reads CSV and sends trade messages to Redpanda.  
3. **Rust Processor** – Consumes trade data, computes RSI (14-period), and sends RSI updates.  
4. **Next.js Dashboard** – Displays live price and RSI charts.

---

## ⚙️ Folder Structure

rsi-project/
│
├── docker/
│ └── docker-compose.yml # Redpanda + Console setup
│
├── producer/
│ ├── trades_data.csv # Sample data
│ └── producer.py # Streams data to Redpanda
│
├── rsi_processor/
│ ├── Cargo.toml # Rust dependencies
│ └── src/
│ └── main.rs # RSI calculation logic
│
└── rsi-dashboard/
├── package.json # NextJS dependencies
├── tsconfig.json
├── pages/
│ ├── index.tsx # Main dashboard UI
│ └── api/
│ └── rsi.ts # Backend API (WebSocket)
└── components/
└── RsiChart.tsx # RSI & Price Chart

# Frontend Visualization (Next.js Dashboard)

# Step 1: Go to the rsi-dashboard/ folder.

Install Node dependencies:
>>npm install

# Step 2: Start the development server:

>>npm run dev
Then open http://localhost:3000

You’ll see real-time price and RSI charts updating continuously.

# 🧠 AI Tools Used During Development
# Tool	              Purpose
ChatGPT (OpenAI)	   Generated Docker Compose file, producer/consumer                           boilerplate  and explained RSI math.

GitHub Copilot	       Suggested Rust consumer loop logic.
Claude (Anthropic)	   Assisted in refining RSI formula and error handling.