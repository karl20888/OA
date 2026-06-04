//! 登录验证码：手写 SVG 字符验证码 + 大小写不敏感比对。
//! 零外部依赖（仅用 workspace 已有的 `rand`）。答案以小写形式产出，
//! token 的签发/校验见 [`crate::JwtTokenProvider::sign_captcha`] / `verify_captcha`。

use rand::Rng;
use sha2::{Digest, Sha256};

/// 验证码字符集：大写字母去掉 I/O/L、数字去掉 0/1，避免孪生易混字符。
const CHARSET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
/// 验证码位数。
const LEN: usize = 4;

/// 生成验证码：返回 `(小写答案, SVG 字符串)`。SVG 上按原大写字符显示。
pub fn generate() -> (String, String) {
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = (0..LEN)
        .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
        .collect();
    let display: String = chars.iter().collect();
    let code = display.to_ascii_lowercase();
    let svg = render_svg(&chars, &mut rng);
    (code, svg)
}

/// 用 secret 作 key 对（已规整为小写的）答案做 SHA-256 keyed 摘要（hex）。
/// 摘要存入 captcha token，明文答案不出现在 token 中；无 secret 无法逆推或离线暴力。
pub fn digest(key: &[u8], answer_lower: &str) -> String {
    let mut h = Sha256::new();
    h.update(key);
    h.update(b":");
    h.update(answer_lower.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// 手写 SVG：浅底 + 干扰线 + 噪点 + 逐字符随机色/旋转/位移。
fn render_svg(chars: &[char], rng: &mut impl Rng) -> String {
    const W: i32 = 120;
    const H: i32 = 40;
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}"><rect width="{W}" height="{H}" fill="#f3f4f6"/>"##
    );
    // 干扰线
    for _ in 0..3 {
        let (x1, y1) = (rng.gen_range(0..W), rng.gen_range(0..H));
        let (x2, y2) = (rng.gen_range(0..W), rng.gen_range(0..H));
        let col = rand_color(rng);
        s.push_str(&format!(
            r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{col}" stroke-width="1" opacity="0.5"/>"#
        ));
    }
    // 噪点
    for _ in 0..18 {
        let (cx, cy) = (rng.gen_range(0..W), rng.gen_range(0..H));
        let col = rand_color(rng);
        s.push_str(&format!(
            r#"<circle cx="{cx}" cy="{cy}" r="1" fill="{col}"/>"#
        ));
    }
    // 字符
    for (i, ch) in chars.iter().enumerate() {
        let x = 16 + i as i32 * 26;
        let y = rng.gen_range(26..33);
        let rot = rng.gen_range(-25..25);
        let col = rand_color(rng);
        s.push_str(&format!(
            r#"<text x="{x}" y="{y}" font-size="26" font-family="monospace" font-weight="bold" fill="{col}" transform="rotate({rot} {x} {y})">{ch}</text>"#
        ));
    }
    s.push_str("</svg>");
    s
}

/// 中低明度随机色，确保在浅底上可读。
fn rand_color(rng: &mut impl Rng) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        rng.gen_range(0..130),
        rng.gen_range(0..130),
        rng.gen_range(0..130)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_returns_4_chars_in_charset_and_svg() {
        let (code, svg) = generate();
        assert_eq!(code.chars().count(), LEN, "验证码应为 {LEN} 位");
        let lower: String = CHARSET
            .iter()
            .map(|b| (*b as char).to_ascii_lowercase())
            .collect();
        assert!(
            code.chars().all(|c| lower.contains(c)),
            "code={code} 含字符集外字符"
        );
        assert!(svg.contains("<svg"), "应为 SVG");
        assert!(svg.contains("</svg>"), "SVG 应闭合");
    }

    #[test]
    fn digest_is_deterministic_and_hides_answer() {
        let key = b"unit-test-secret";
        let d1 = digest(key, "ab3k");
        assert_eq!(d1, digest(key, "ab3k"), "相同 key+答案摘要应一致");
        assert_ne!(d1, digest(key, "ab3l"), "不同答案摘要应不同");
        assert_ne!(d1, digest(b"other-secret", "ab3k"), "不同 key 摘要应不同");
        assert!(!d1.contains("ab3k"), "摘要不应包含明文答案");
        assert_eq!(d1.len(), 64, "sha256 hex 应为 64 字符");
    }
}
