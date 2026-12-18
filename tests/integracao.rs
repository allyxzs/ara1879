
use ara1879::{analyze_str, demo_result, grafico_svg, PAGE};
#[test]
fn demo_energy_and_best() {
    let r = demo_result();
    assert_eq!(r.items.len(), 4);
    // 58 kWh, 32%->80%, eff 0.9 => 30.9 kWh to buy
    assert_eq!(r.primary, "30.9 kWh");
    // smallest charger fitting 7h window is 7.4 kW (4.2h); 3.7kW needs 8.4h
    assert_eq!(r.best, "Wallbox 7.4 kW");
}
#[test]
fn higher_target_needs_more_energy() {
    let a = analyze_str(r#"{"battery_kwh":58,"soc_start":32,"soc_target":60,"chargers":[{"name":"W","kw":7.4}]}"#).unwrap();
    let b = analyze_str(r#"{"battery_kwh":58,"soc_start":32,"soc_target":95,"chargers":[{"name":"W","kw":7.4}]}"#).unwrap();
    assert!(b.items[0].metric > a.items[0].metric);
    assert!(b.warnings.contains(&"target_high".to_string()));
}
#[test]
fn portable_is_slow_and_warns() {
    let r = demo_result();
    assert_eq!(r.items[0].verdict, "slow");
    assert!(r.warnings.contains(&"long_charge".to_string()));
}
#[test]
fn saving_is_positive() {
    let r = demo_result();
    assert!(r.secondary.parse::<f64>().unwrap() > 0.0);
}
#[test]
fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); }
#[test]
fn empty_payload_safe() { assert_eq!(analyze_str("{}").unwrap().best, "—"); }
fn keys(code: &str) -> Vec<String> {
    let start = PAGE.find(&format!("{}:{{", code)).unwrap() + code.len() + 2;
    let block = &PAGE[start..PAGE[start..].find('}').unwrap() + start];
    let mut out = Vec::new();
    for part in block.split("\",") {
        if let Some((k, _)) = part.split_once(':') { out.push(k.trim().to_string()); }
    }
    out.sort(); out
}
#[test]
fn trilingual_keys_match() {
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("||\"en\""));
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(other), "{} -> {}", f, other);
        }
    }
}
