use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Store {
    #[env("STORE_CRITICAL_STOCK_THRESHOLD", default = 10)]
    pub critical_stock_threshold: i64,

    #[env("STORE_TIMEZONE", default = "Asia/Jakarta")]
    pub timezone: String,
}
