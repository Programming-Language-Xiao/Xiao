//! Unicode 16.0.0 的 NFC 和完全默认大小写折叠。表头记录四个排序区的项数。

use super::path::MAX_COMPONENT;

/// 四个排序区共用的 Unicode 16.0.0 数据。
const DATA: &[u8] = include_bytes!("unicode16.bin");
/// 非零 canonical combining class 记录区。
const CLASSES: Table = Table::new(16, 5, 0);
/// 完全展开的规范分解映射区。
const DECOMPOSE: Table = Table::new(CLASSES.end(), 20, 1);
/// 状态 C 与 F 的完全默认大小写折叠区。
const FOLD: Table = Table::new(DECOMPOSE.end(), 16, 2);
/// 通过 Full_Composition_Exclusion 筛选的合成配对区。
const COMPOSE: Table = Table::new(FOLD.end(), 12, 3);

/// Hangul 预组音节的首个码点。
const S_BASE: u32 = 0xac00;
/// Hangul 首音字母的首个码点。
const L_BASE: u32 = 0x1100;
/// Hangul 中音字母的首个码点。
const V_BASE: u32 = 0x1161;
/// Hangul 终音索引的起点，索引零表示无终音。
const T_BASE: u32 = 0x11a7;
/// Hangul 首音的种类数。
const L_COUNT: u32 = 19;
/// Hangul 中音的种类数。
const V_COUNT: u32 = 21;
/// 每组 Hangul 可用的终音索引数。
const T_COUNT: u32 = 28;
/// 每个 Hangul 首音对应的音节数。
const N_COUNT: u32 = V_COUNT * T_COUNT;
/// 参与算法分解的 Hangul 音节数。
const S_COUNT: u32 = L_COUNT * N_COUNT;

/// 按小端读取固定格式的 Unicode 表字段。
const fn word(offset: usize) -> u32 {
    u32::from_le_bytes([
        DATA[offset],
        DATA[offset + 1],
        DATA[offset + 2],
        DATA[offset + 3],
    ])
}

/// 按固定记录宽度访问排序区。
struct Table {
    start: usize,
    width: usize,
    count: usize,
}

impl Table {
    /// 从产物表头读取记录数，固定区内每项宽度。
    const fn new(start: usize, width: usize, index: usize) -> Self {
        Self {
            start,
            width,
            count: word(index * 4) as usize,
        }
    }

    /// 返回当前排序区的排他末尾位置。
    const fn end(&self) -> usize {
        self.start + self.count * self.width
    }

    /// 在固定表中用比较器定位完全匹配的记录。
    fn find(&self, mut compare: impl FnMut(usize) -> std::cmp::Ordering) -> Option<usize> {
        use std::cmp::Ordering::*;
        let mut low = 0;
        let mut high = self.count;
        while low < high {
            let mid = low + (high - low) / 2;
            let offset = self.start + mid * self.width;
            match compare(offset) {
                Less => low = mid + 1,
                Greater => high = mid,
                Equal => return Some(offset),
            }
        }
        None
    }

    /// 按记录首字段的码点查找。
    fn scalar(&self, cp: u32) -> Option<usize> {
        self.find(|offset| word(offset).cmp(&cp))
    }
}

/// 按固定映射或 Hangul 规则交付完全分解的标量序列。
fn decompose(cp: u32, mut append: impl FnMut(u32)) {
    if (S_BASE..S_BASE + S_COUNT).contains(&cp) {
        let index = cp - S_BASE;
        append(L_BASE + index / N_COUNT);
        append(V_BASE + index % N_COUNT / T_COUNT);
        if index % T_COUNT != 0 {
            append(T_BASE + index % T_COUNT);
        }
    } else if let Some(offset) = DECOMPOSE.scalar(cp) {
        for field in 1..=4 {
            let part = word(offset + field * 4);
            if part == 0 {
                break;
            }
            append(part);
        }
    } else {
        append(cp);
    }
}

/// 合成符合规范的配对，包括算法表示的 Hangul。
fn compose(left: u32, right: u32) -> Option<u32> {
    if (L_BASE..L_BASE + L_COUNT).contains(&left) && (V_BASE..V_BASE + V_COUNT).contains(&right) {
        return Some(S_BASE + (left - L_BASE) * N_COUNT + (right - V_BASE) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&left)
        && (left - S_BASE) % T_COUNT == 0
        && (T_BASE + 1..T_BASE + T_COUNT).contains(&right)
    {
        return Some(left + right - T_BASE);
    }
    let offset = COMPOSE.find(|offset| (word(offset), word(offset + 4)).cmp(&(left, right)))?;
    Some(word(offset + 8))
}

#[derive(Clone, Copy, Default)]
/// 暂存已分解码点、稳定排序次序和重排类别。
struct Scalar {
    cp: u32,
    index: u16,
    class: u8,
}

/// 单分量可分解标量数和 UTF-8 最大膨胀由生成器对固定数据表逐项验证。
pub(super) fn nfc(text: &str, folded: bool, out: &mut [u8]) -> usize {
    if text.is_ascii() {
        out[..text.len()].copy_from_slice(text.as_bytes());
        if folded {
            out[..text.len()].make_ascii_lowercase();
        }
        return text.len();
    }
    let mut scalars = [Scalar::default(); 3 * MAX_COMPONENT];
    let mut count = 0;
    let mut append = |cp| {
        let class = CLASSES.scalar(cp).map_or(0, |offset| DATA[offset + 4]);
        scalars[count] = Scalar {
            cp,
            index: count as u16,
            class,
        };
        count += 1;
    };
    for scalar in text.chars() {
        if folded && let Some(offset) = FOLD.scalar(scalar as u32) {
            for field in 1..=3 {
                let cp = word(offset + field * 4);
                if cp == 0 {
                    break;
                }
                decompose(cp, &mut append);
            }
        } else {
            decompose(scalar as u32, &mut append);
        }
    }
    // 每个 starter 之间按合并类稳定排序。原索引保留同类输入顺序。
    let mut start = 0;
    for index in 0..count {
        if scalars[index].class == 0 {
            scalars[start..index].sort_unstable_by_key(|s| (s.class, s.index));
            start = index + 1;
        }
    }
    scalars[start..count].sort_unstable_by_key(|s| (s.class, s.index));

    let mut starter: Option<usize> = None;
    let mut class = 0;
    let mut retained = 0;
    for index in 0..count {
        let current = scalars[index];
        if let Some(first) = starter
            && (class == 0 || class < current.class)
            && let Some(cp) = compose(scalars[first].cp, current.cp)
        {
            scalars[first].cp = cp;
            continue;
        }
        if current.class == 0 {
            starter = Some(retained);
        }
        class = current.class;
        scalars[retained] = current;
        retained += 1;
    }
    let mut used = 0;
    for scalar in &scalars[..retained] {
        used += char::from_u32(scalar.cp)
            .expect("Unicode 标量")
            .encode_utf8(&mut out[used..])
            .len();
    }
    used
}
