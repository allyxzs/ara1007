pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

pub const PORTA: u16 = 10070;
pub const AGENTE: &str = "ara1007";
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENTE, PORTA)
}
