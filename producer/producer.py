import csv
import json
import time
from kafka import KafkaProducer

producer = KafkaProducer(
    bootstrap_servers="localhost:9092",
    value_serializer=lambda v: json.dumps(v).encode("utf-8")
)

with open("trades_data.csv") as f:
    reader = csv.DictReader(f)
    for row in reader:
        producer.send("trade-data", row)
        print("Sent:", row)
        time.sleep(0.2)  # optional: simulate streaming

producer.flush()
print("All messages sent.")

