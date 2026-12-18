
use crate::json::{esc, Json};
#[derive(Clone, Debug)]
pub struct Item { pub name: String, pub score: f64, pub verdict: String, pub detail: String, pub metric: f64 }
#[derive(Clone, Debug)]
pub struct Result { pub best: String, pub primary: String, pub secondary: String,
    pub items: Vec<Item>, pub warnings: Vec<String> }
impl Result {
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.items.iter().map(|i| format!(
            "{{\"name\":\"{}\",\"score\":{},\"verdict\":\"{}\",\"detail\":\"{}\",\"metric\":{}}}",
            esc(&i.name), num(i.score), esc(&i.verdict), esc(&i.detail), num(i.metric))).collect();
        let warnings: Vec<String> = self.warnings.iter().map(|w| format!("\"{}\"", esc(w))).collect();
        format!("{{\"best\":\"{}\",\"primary\":\"{}\",\"secondary\":\"{}\",\"items\":[{}],\"warnings\":[{}]}}",
            esc(&self.best), esc(&self.primary), esc(&self.secondary), items.join(","), warnings.join(","))
    }
}
pub fn num(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 { format!("{}", x as i64) } else { format!("{:.2}", x) }
}
pub fn clamp(x: f64) -> f64 { x.max(0.0).min(100.0) }
pub fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }
pub fn sorted_warnings(mut w: Vec<String>) -> Vec<String> { w.sort(); w.dedup(); w }

/// EV home charging: energy, hours per wallbox, tariffs, night window.
pub fn analyze(p: &Json) -> Result {
    let battery = p.f("battery_kwh", 58.0);
    let start = p.f("soc_start", 32.0);
    let target = p.f("soc_target", 80.0);
    let eff = p.f("efficiency", 0.9).max(0.5);
    let off = p.f("offpeak_price", 0.18);
    let peak = p.f("peak_price", 0.42);
    let departure = p.f("departure_hour", 7.0);
    let energy = battery * (target - start).max(0.0) / 100.0 / eff;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    if target > 90.0 { warnings.push("target_high".to_string()); }
    // smallest charger that fits the 23:00-06:00 off-peak window (7 h)
    let mut best = "—".to_string();
    let mut best_kw = f64::MAX;
    let mut fastest = "—".to_string();
    let mut fastest_kw = 0.0;
    for c in p.arr("chargers") {
        let kw = c.f("kw", 0.0).max(0.1);
        let hours = energy / kw;
        let cost_off = energy * off;
        let mut plug = departure - hours;
        while plug < 0.0 { plug += 24.0; }
        let hh = plug.floor() as i64;
        let mm = ((plug - hh as f64) * 60.0).round() as i64;
        let verdict = if kw >= 11.0 { "fast" } else if hours <= 7.0 { "ok" } else { "slow" };
        if hours > 10.0 { warnings.push("long_charge".to_string()); }
        if hours <= 7.0 && kw < best_kw { best_kw = kw; best = c.s("name"); }
        if kw > fastest_kw { fastest_kw = kw; fastest = c.s("name"); }
        let score = round1(clamp(100.0 - hours * 7.0 - cost_off * 0.8));
        items.push(Item { name: c.s("name"), score, verdict: verdict.to_string(),
            metric: round1(hours),
            detail: format!("{:.1} h · cost {:.2} off-peak · plug in by {:02}:{:02}", hours, cost_off, hh % 24, mm % 60) });
    }
    if best == "—" { best = fastest; }
    let saving = energy * (peak - off);
    Result { best, primary: format!("{:.1} kWh", energy),
        secondary: format!("{:.2}", saving), items, warnings: sorted_warnings(warnings) }
}
