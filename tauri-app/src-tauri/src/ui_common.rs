//! 纯文本报告中英文等宽对齐工具（无 GUI 框架依赖）。

// ==================== 文本报告中英文等宽对齐工具 ====================

/// 计算字符在等宽字体（如 Consolas/记事本/VS Code）下的显示列宽：
/// 组合附加符号宽 0，中日韩汉字及全角标点宽 2，ASCII 与常用希腊/工程符号宽 1。
pub fn char_display_width(c: char) -> usize {
    let u = c as u32;
    // 组合附加符号（如上横线 U+0304）及变体选择符
    if (0x0300..=0x036F).contains(&u)
        || (0x1AB0..=0x1AFF).contains(&u)
        || (0x1DC0..=0x1DFF).contains(&u)
        || (0x20D0..=0x20FF).contains(&u)
        || (0xFE00..=0xFE0F).contains(&u)
        || (0xFE20..=0xFE2F).contains(&u)
    {
        return 0;
    }
    // 常见宽字符（CJK、全角标点、全角字母数字）
    if (0x1100..=0x115F).contains(&u)
        || (0x2E80..=0x303E).contains(&u)
        || (0x3041..=0x33FF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
        || (0xA000..=0xA4CF).contains(&u)
        || (0xAC00..=0xD7A3).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0xFE10..=0xFE19).contains(&u)
        || (0xFE30..=0xFE6F).contains(&u)
        || (0xFF01..=0xFF60).contains(&u)
        || (0xFFE0..=0xFFE6).contains(&u)
        || u == 0x2014 // 中文破折号 —
    {
        2
    } else {
        1
    }
}

/// 计算字符串在等宽文本报告中的显示列宽
pub fn display_width(s: &str) -> usize {
    s.chars().map(char_display_width).sum()
}

/// 左对齐填充至指定显示列宽（右侧补空格）
pub fn pad_right_w(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_owned()
    } else {
        let mut out = String::with_capacity(s.len() + (width - w));
        out.push_str(s);
        for _ in 0..(width - w) {
            out.push(' ');
        }
        out
    }
}

/// 右对齐填充至指定显示列宽（左侧补空格）
pub fn pad_left_w(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_owned()
    } else {
        let mut out = String::with_capacity(s.len() + (width - w));
        for _ in 0..(width - w) {
            out.push(' ');
        }
        out.push_str(s);
        out
    }
}

/// 居中标题横幅
pub fn fmt_banner(title: &str, total_w: usize) -> String {
    let rule = "=".repeat(total_w);
    let tw = display_width(title);
    let left_pad = total_w.saturating_sub(tw) / 2;
    format!("{rule}\n{}{title}\n{rule}\n\n", " ".repeat(left_pad))
}

/// 表格横线分隔符（前导 2 空格）
pub fn fmt_divider(inner_w: usize) -> String {
    format!("  {}\n", "-".repeat(inner_w))
}

/// 对齐键值行："  {label:<label_w}  {value}\n"
pub fn fmt_kv(label: &str, label_w: usize, value: &str) -> String {
    format!("  {}  {value}\n", pad_right_w(label, label_w))
}

/// 对齐三列表格行（第 1 列左对齐，第 2/3 列右对齐）
pub fn fmt_row3(c1: &str, w1: usize, c2: &str, w2: usize, c3: &str, w3: usize) -> String {
    format!(
        "  {}  {}  {}\n",
        pad_right_w(c1, w1),
        pad_left_w(c2, w2),
        pad_left_w(c3, w3)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_width_and_padding_cjk_mixed() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("齿数 z"), 6); // 2*2 + 2
        assert_eq!(display_width("最小不根切变位 xmin"), 19); // 7*2 + 5
        assert_eq!(display_width("s\u{0304}c"), 2); // combining macron = 0

        let r1 = fmt_row3("齿数 z", 28, "20", 14, "47", 14);
        let r2 = fmt_row3("最小不根切变位 xmin", 28, "+0.0000", 14, "+0.0000", 14);
        let r3 = fmt_row3("分度圆法面齿厚 sn (mm)", 28, "4.7124", 14, "4.7124", 14);
        assert_eq!(display_width(r1.trim_end_matches('\n')), 2 + 28 + 2 + 14 + 2 + 14);
        assert_eq!(display_width(r2.trim_end_matches('\n')), 2 + 28 + 2 + 14 + 2 + 14);
        assert_eq!(display_width(r3.trim_end_matches('\n')), 2 + 28 + 2 + 14 + 2 + 14);

        let k1 = fmt_kv("法面模数 mn:", 24, "3.0000 mm");
        let k2 = fmt_kv("齿顶高变动系数 Δy:", 24, "+0.0000");
        // 两者 value 起始列宽完全相同（2 + 24 + 2 = 28）
        let p1 = k1.find("3.0000").unwrap();
        let p2 = k2.find("+0.0000").unwrap();
        assert_eq!(display_width(&k1[..p1]), 28);
        assert_eq!(display_width(&k2[..p2]), 28);
    }
}
