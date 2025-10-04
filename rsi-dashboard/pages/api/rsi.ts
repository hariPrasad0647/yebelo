import { NextApiRequest, NextApiResponse } from "next";
import WebSocket from "ws";

let ws: WebSocket | null = null;

export default function handler(req: NextApiRequest, res: NextApiResponse) {
  if (!ws || ws.readyState !== WebSocket.OPEN) {
    ws = new WebSocket("ws://localhost:8082"); // Replace with your actual backend WebSocket port
  }

  ws.on("message", (data: WebSocket.RawData) => {
    try {
      const parsed = JSON.parse(data.toString());
      console.log("Received RSI data:", parsed);
    } catch (err) {
      console.error("Invalid message format:", err);
    }
  });

  res.status(200).json({ message: "Connected to RSI stream" });
}

