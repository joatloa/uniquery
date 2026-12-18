pub mod mysql;
pub mod postgres;
pub mod sqlite;

pub trait SqlDialect {
    fn identifier_quote(&self) -> &'static str;
    fn parameter_placeholder(&self, index: usize) -> String;

    fn auto_increment(&self) -> &'static str;
    fn default_insert_value(&self) -> &'static str;
}
