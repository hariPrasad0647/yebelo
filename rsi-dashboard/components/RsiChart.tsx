import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ReferenceLine } from "recharts";

export default function RsiChart({ data }: { data: any[] }) {
  return (
    <LineChart width={600} height={300} data={data}>
      <CartesianGrid strokeDasharray="3 3" />
      <XAxis dataKey="time" />
      <YAxis domain={[0, 100]} />
      <Tooltip />
      <ReferenceLine y={30} stroke="blue" />
      <ReferenceLine y={70} stroke="red" />
      <Line type="monotone" dataKey="rsi" stroke="#8884d8" />
    </LineChart>
  );
}

