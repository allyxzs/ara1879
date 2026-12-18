pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
pub use grafico::grafico_svg;
pub use nucleo::{analyze, Result};
pub use web::PAGE;
pub const AGENT: &str = "ara1879";
pub const PORT: u16 = 18790;
pub const ACCENT: &str = "#22d3ee";
pub const METRIC_LABEL: &str = "Charging hours";
pub const DEMO_JSON: &str = r#"{"battery_kwh": 58, "soc_start": 32, "soc_target": 80, "efficiency": 0.9, "offpeak_price": 0.18, "peak_price": 0.42, "departure_hour": 7, "chargers": [{"name": "Portable 2.3 kW", "kw": 2.3}, {"name": "Wallbox 3.7 kW", "kw": 3.7}, {"name": "Wallbox 7.4 kW", "kw": 7.4}, {"name": "Wallbox 11 kW", "kw": 11}]}"#;
pub fn demo_result() -> Result { analyze(&json::parse(DEMO_JSON).expect("demo json")) }
pub fn analyze_str(text: &str) -> std::result::Result<Result, String> {
    Ok(analyze(&json::parse(text)?))
}
pub fn demo_text() -> String {
    let r = demo_result();
    let mut s = format!("ARA 1879 — EV Home Charging Planner (demo, 2026-12-18)\n");
    for i in &r.items {
        s += &format!("- {:<22} score {:>5.1}  {:<9} {}\n", i.name, i.score, i.verdict, i.detail);
    }
    let w = if r.warnings.is_empty() { "none".to_string() } else { r.warnings.join(", ") };
    s += &format!("Best: {} · {} · {} · warnings: {}\n", r.best, r.primary, r.secondary, w);
    s
}
