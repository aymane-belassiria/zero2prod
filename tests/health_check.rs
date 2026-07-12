//! test for health check endpoint 
#[tokio::test]
async fn health_heck_works(){
    spwan_app();
    let client = reqwest::Client::new();
    let response = client.get("http://localhost:8000/health_check")
                         .send()
                         .await
                         .expect("Failed to execute request");
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}

fn spwan_app() {
    let server = zero2prod::run().expect("fAILED TO BIND ADDRESS");
    let _ = tokio::spawn(server);
}