use rdkafka::{
    consumer::{Consumer, StreamConsumer},
    producer::{FutureProducer, FutureRecord},
    ClientConfig,
};
use serde_json::Value;
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    // Kafka consumer
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .set("group.id", "rsi-group")
        .create()
        .unwrap();

    consumer.subscribe(&["trade-data"]).unwrap();

    // Kafka producer
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .create()
        .unwrap();

    let mut prices: HashMap<String, Vec<f64>> = HashMap::new();

    while let Ok(msg) = consumer.recv().await {
        if let Some(Ok(text)) = msg.payload_view::<str>() {
            let trade: Value = serde_json::from_str(text).unwrap();
            let token = trade["token_address"].as_str().unwrap().to_string();
            let price = trade["price_in_sol"].as_str().unwrap().parse::<f64>().unwrap();

            let entry = prices.entry(token.clone()).or_default();
            entry.push(price);
            if entry.len() > 14 {
                let rsi = compute_rsi(entry);
                let payload = serde_json::json!({ "token": token, "rsi": rsi });
                producer.send(
                    FutureRecord::to("rsi-data").payload(&payload.to_string()),
                    0,
                ).await.unwrap();
                println!("Published RSI for {}: {}", token, rsi);
            }
        }
    }
}

// RSI calculation (14-period)
fn compute_rsi(prices: &Vec<f64>) -> f64 {
    if prices.len() < 15 { return 50.0; } // default
    let deltas: Vec<f64> = prices.windows(2).map(|w| w[1]-w[0]).collect();
    let (gains, losses): (Vec<_>, Vec<_>) = deltas.iter().partition(|&&x| x > 0.0);
    let avg_gain = gains.iter().sum::<f64>() / 14.0;
    let avg_loss = losses.iter().map(|x| x.abs()).sum::<f64>() / 14.0;
    let rs = if avg_loss == 0.0 { 100.0 } else { avg_gain / avg_loss };
    100.0 - (100.0 / (1.0 + rs))
}

