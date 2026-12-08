use bigdecimal::BigDecimal;
use std::str::FromStr;
use sysagua_crypto::{
    CryptoPaymentProvider, Network, solana::SolanaProvider, stellar::StellarProvider,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn dec(v: &str) -> BigDecimal {
    BigDecimal::from_str(v).unwrap()
}

async fn one_shot_http(status: &str, body: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    tokio::spawn(async move {
        if let Ok((mut s, _)) = listener.accept().await {
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf).await;
            let _ = s.write_all(response.as_bytes()).await;
        }
    });
    format!("http://{}", addr)
}

#[tokio::test]
async fn stellar_create_intent() {
    let p = StellarProvider::new(
        "https://horizon-testnet.stellar.org".into(),
        "GTESTTREASURY".into(),
        "testnet".into(),
    )
    .unwrap();
    let intent = p
        .create_intent(dec("10.50"), "USDC", "order-1")
        .await
        .unwrap();
    assert_eq!(intent.network, Network::Stellar);
    assert_eq!(intent.destination_address, "GTESTTREASURY");
    assert_eq!(intent.asset, "USDC");
    assert_eq!(intent.status, "pending");
}

#[tokio::test]
async fn solana_create_intent() {
    let p = SolanaProvider::new(
        "https://api.devnet.solana.com".into(),
        "SoTestTreasury11111111111111111111111111111".into(),
        "devnet".into(),
    )
    .unwrap();
    let intent = p.create_intent(dec("1"), "SOL", "order-2").await.unwrap();
    assert_eq!(intent.network, Network::Solana);
    assert_eq!(
        intent.destination_address,
        "SoTestTreasury11111111111111111111111111111"
    );
}

#[tokio::test]
async fn stellar_verify_settlement_confirmed() {
    let body = r#"{"successful":true,"hash":"abc123","created_at":"2026-01-01T00:00:00Z"}"#;
    let url = one_shot_http("200 OK", body).await;
    let p = StellarProvider::new(url, "GTESTTREASURY".into(), "testnet".into()).unwrap();
    let intent = p.create_intent(dec("5"), "XLM", "ref").await.unwrap();
    let s = p.verify_settlement(&intent, "abc123").await.unwrap();
    assert!(s.confirmed);
    assert_eq!(s.tx_hash, "abc123");
}

#[tokio::test]
async fn solana_verify_settlement_confirmed() {
    let body = r#"{"jsonrpc":"2.0","result":{"value":[{"err":null,"confirmationStatus":"finalized"}]},"id":1}"#;
    let url = one_shot_http("200 OK", body).await;
    let p = SolanaProvider::new(
        url,
        "SoTestTreasury11111111111111111111111111111".into(),
        "devnet".into(),
    )
    .unwrap();
    let intent = p.create_intent(dec("2"), "USDC", "ref").await.unwrap();
    let s = p.verify_settlement(&intent, "sig123").await.unwrap();
    assert!(s.confirmed);
    assert_eq!(s.tx_hash, "sig123");
}
