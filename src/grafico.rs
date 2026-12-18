use crate::{demo_result, ACCENT, METRIC_LABEL};
pub fn grafico_svg() -> String {
    let r = demo_result();
    let mx = r.items.iter().map(|i| i.metric).fold(1.0f64, f64::max);
    let h = 90 + r.items.len() * 46;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\">\n", h);
    s += &format!("<rect width=\"760\" height=\"{}\" fill=\"#0b1020\"/>\n", h);
    s += &format!("<text x=\"28\" y=\"40\" fill=\"#eef2ff\" font-size=\"22\" font-weight=\"700\">ARA 1879 — {}</text>\n", METRIC_LABEL);
    for (k, i) in r.items.iter().enumerate() {
        let y = 64 + k * 46;
        let wdt = (430.0 * i.metric / mx).max(4.0);
        s += &format!("<text x=\"28\" y=\"{}\" fill=\"#aab6d3\" font-size=\"15\">{}</text>\n", y + 20, i.name);
        s += &format!("<rect x=\"240\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"{}\"/>\n", y, wdt, ACCENT);
        s += &format!("<text x=\"{:.1}\" y=\"{}\" fill=\"#eef2ff\" font-size=\"15\">{:.1}</text>\n", 250.0 + wdt, y + 20, i.metric);
    }
    s += "</svg>\n";
    s
}
