import { useEffect, useState } from "react";
import RsiChart from "../components/RsiChart";

export default function Home() {
  const [rsiData, setRsiData] = useState<any[]>([]);

  useEffect(() => {
    const ws = new WebSocket("ws://localhost:3000/api/rsi"); // your API route
    ws.onmessage = (event) => {
      const data = JSON.parse(event.data);
      setRsiData((prev) => [...prev, data]);
    };
    return () => ws.close();
  }, []);

  return (
    <div className="p-4">
      <h1 className="text-xl font-bold">Live Token RSI Dashboard</h1>
      <RsiChart data={rsiData} />
    </div>
  );
}

