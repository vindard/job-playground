pub fn pg_con_from_env() -> String {
    let pg_user = std::env::var("POSTGRES_USER").unwrap_or_else(|_| "postgres".to_string());
    let pg_password =
        std::env::var("POSTGRES_PASSWORD").unwrap_or_else(|_| "password".to_string());
    let pg_host = std::env::var("POSTGRES_HOST").unwrap_or_else(|_| "localhost".to_string());
    let pg_port = std::env::var("POSTGRES_PORT").unwrap_or_else(|_| "5432".to_string());
    let pg_db = std::env::var("POSTGRES_DB").unwrap_or_else(|_| "jobs_playground".to_string());

    format!("postgresql://{pg_user}:{pg_password}@{pg_host}:{pg_port}/{pg_db}")
}
