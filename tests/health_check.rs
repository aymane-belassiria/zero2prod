//! test for health check endpoint 
use std::net::TcpListener;

use sqlx::{PgPool, PgConnection, Connection, Executor};
use zero2prod::configuration::{self, DatabaseSettings};
use uuid::Uuid;

pub struct TestApp{
    pub address: String,
    pub db_pool: PgPool
}

#[tokio::test]
async fn health_check_works(){
    let test_app = spawn_app().await;
    let client = reqwest::Client::new();
    let response = client.get(&format!("{}/health_check", test_app.address))
                         .send()
                         .await
                         .expect("Failed to execute request");
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}

async fn spawn_app() -> TestApp{
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();
    let address = format!("http://127.0.0.1:{}", port);
    let mut configuration = configuration::get_configuration().expect("Failed to load configuration");
    configuration.database.database_name = Uuid::new_v4().to_string();
    let connection_pool = configure_database(&configuration.database).await;
    let server = zero2prod::startup::run(listener, connection_pool.clone()).expect("fAILED TO BIND ADDRESS");
    let _ = tokio::spawn(server);
    TestApp{
        address,
        db_pool: connection_pool,
    }
}

pub async fn configure_database(config: &DatabaseSettings) -> PgPool{
    let mut connection = PgConnection::connect(
        &config.connection_string_without_db()
    ).await.expect("Failed to connect to the db");
    connection.execute(
        format!(r#"CREATE DATABASE "{}";"#, config.database_name).as_str()
    ).await.expect("Failed to create database");
    let connection_pool = PgPool::connect(&config.connection_string())
                                                                    .await
                                                                    .expect("Failed to connect to database");
    sqlx::migrate!("./migrations").run(&connection_pool).await.expect("Failed to migrate database");
    connection_pool
}

#[tokio::test]
async fn subscribe_return_a_200_for_valid_form_data(){
    let test_app = spawn_app().await;
    let client = reqwest::Client::new();
    let body = "name=aymane%20belassiria&email=aymane@test.com";
    let response = client.post(&format!("{}/subscriptions", &test_app.address))
                            .header("Content-Type", "application/x-www-form-urlencoded")
                            .body(body)
                            .send()
                            .await
                            .expect("Failed to execute request");
    assert_eq!(200, response.status());
    let saved = sqlx::query!("SELECT email, name FROM subscriptions",)
        .fetch_one(&test_app.db_pool)
        .await
        .expect("Failed to fetch saved subscription");
    println!("result: {:?}", saved);
    assert_eq!(saved.email, "aymane@test.com");
    assert_eq!(saved.name, "aymane belassiria");
}

#[tokio::test]
async fn subscribe_return_a_400_for_invalid_form_data(){
    let test_app = spawn_app().await;
    let client = reqwest::Client::new();
    let test_cases = vec![
        ("name=aymane%20belassiria", "missing email"),
        ("email=aymane@test.com", "missing name"),
        ("", "missing both name and email")
    ];
    for (invalid_body, error_message) in test_cases {
        let response = client.post(&format!("{}/subscriptions", &test_app.address))
                                             .header("Content-Type", "application/x-www-form-urlencoded")
                                             .body(invalid_body)
                                             .send()
                                             .await
                                             .expect("Failed to execute request");
        assert_eq!(400, response.status(), "The api failed with following error message {}", error_message);
    }
}