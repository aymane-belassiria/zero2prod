//! src/configuration.rs
#[derive(serde::Deserialize)]
pub struct Settings{
    pub database: DatabaseSettings,
    #[serde(deserialize_with = "serde_aux::field_attributes::deserialize_number_from_string")]
    pub application_port: u16,
}

#[derive(serde::Deserialize, Debug)]
pub struct DatabaseSettings{
    pub username: String,
    pub password: String,
    #[serde(deserialize_with = "serde_aux::field_attributes::deserialize_number_from_string")]
    pub port: u16,
    pub host: String,
    pub database_name: String,
}

pub fn get_configuration() -> Result<Settings, config::ConfigError>{
    // base dir of the binary's working directory, overridable so the same
    // config works from a container where cwd is not the repo root
    let base_path = std::env::var("CONFIG_DIR").unwrap_or_else(|_| ".".into());
    let settings = config::Config::builder()
        .add_source(config::File::from(
            std::path::Path::new(&base_path).join("configuration.yaml"),
        ))
        // APP_DATABASE__HOST=postgres, APP_DATABASE__PORT=5432, ...
        .add_source(
            config::Environment::with_prefix("APP")
                .prefix_separator("_")
                .separator("__"),
        )
        .build()?;
        settings.try_deserialize::<Settings>()
}

impl DatabaseSettings{
    pub fn connection_string(&self)-> String{
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database_name
        )
    }
    pub fn connection_string_without_db(&self) -> String{
        format!(
            "postgres://{}:{}@{}:{}/postgres",
            self.username, self.password, self.host, self.port
        )
    }
}