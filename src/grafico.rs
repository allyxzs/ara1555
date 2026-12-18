
use crate::core::Summary;
fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }
fn trunc(s: &str, n: usize) -> String { s.chars().take(n).collect() }
pub fn chart_svg(spec_name: &str, palette: &str, s: &Summary) -> String {
    let h = 90 + s.rows.len() * 44;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"{h}\" viewBox=\"0 0 900 {h}\">\n<rect width=\"900\" height=\"{h}\" fill=\"#0a0e14\"/>\n<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#f2f6fa\">{}</text>\n", xml(spec_name));
    for (i, r) in s.rows.iter().enumerate() {
        let y = 84 + i * 44;
        let w = r.bar.clamp(0.0, 100.0) * 3.8;
        out += &format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#dbe7f0\">{}</text>\n", y + 18, xml(&trunc(&r.title, 30)));
        out += &format!("<rect x=\"330\" y=\"{y}\" width=\"380\" height=\"20\" rx=\"10\" fill=\"#ffffff22\"/>\n");
        out += &format!("<rect x=\"330\" y=\"{y}\" width=\"{w:.0}\" height=\"20\" rx=\"10\" fill=\"{palette}\"/>\n");
        out += &format!("<text x=\"725\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#a8b6c4\">{}</text>\n", y + 18, xml(&trunc(&r.detail, 24)));
    }
    out += "</svg>\n";
    out
}
