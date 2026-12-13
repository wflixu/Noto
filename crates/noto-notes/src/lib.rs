//! 笔记库的链接索引：扫描 `.md` 里的 `[[双向链接]]`，按笔记反查有哪些笔记引用了它。
//!
//! 这是笔记业务的第一块数据层，和编辑器、渲染都无关：只读磁盘上的 Markdown 文本，
//! 不解析完整的 Markdown，也不需要库处于打开状态。链接的写法按 Obsidian：
//!
//! - `[[笔记]]`、`[[笔记|别名]]`、`[[笔记#标题]]`、`[[笔记#^块]]`
//! - `![[笔记]]` 是嵌入，也算一次引用（`Backlink::embed` 为真）
//! - 目标按文件名匹配，不区分大小写，可以带相对路径（`[[sub/笔记]]`）
//!
//! 扫描时沿用文件树/搜索的排除规则（[`noto_search::excluded`]），所以 `.obsidian/`、
//! `.trash/` 里的内容不会被当成笔记。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// 一条链接出现的位置：哪篇笔记的哪一行引用了谁。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backlink {
    /// 引用方笔记的绝对路径。
    pub path: PathBuf,
    /// 引用方笔记相对库根的路径，`/` 分隔。
    pub rel: String,
    /// 链接从第几行开始（从 0 起）。
    pub line: usize,
    /// 那一行的原文，去掉首尾空白，最长 [`MAX_SNIPPET`] 个字符。
    pub text: String,
    /// `[[` 和 `]]` 之间的原文，不含显示用的别名。
    pub raw: String,
    /// 目标笔记名（已去掉别名、标题和 `.md`）。
    pub target: String,
    /// 是否写成嵌入 `![[…]]`。
    pub embed: bool,
}

/// 摘要最多保留的字符数。
pub const MAX_SNIPPET: usize = 200;

/// 一个库的链接索引。
#[derive(Debug, Default)]
pub struct LinkIndex {
    links: Vec<Backlink>,
    /// 归一化的目标名 → `links` 中的下标。
    by_target: HashMap<String, Vec<usize>>,
}

impl LinkIndex {
    /// 扫描库根 `root` 下的全部 `.md`，建立索引。读不了的文件按没有链接处理。
    pub fn build(root: &Path) -> Self {
        let mut files = Vec::new();
        collect_markdown(root, root, &mut files);
        files.sort();

        let mut links = Vec::new();
        for path in files {
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            scan_text(&path, &rel, &text, &mut links);
        }

        let mut by_target: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, link) in links.iter().enumerate() {
            by_target.entry(link.target.clone()).or_default().push(index);
        }
        Self { links, by_target }
    }

    /// 全部链接出现，按路径与行号排序。
    pub fn occurrences(&self) -> &[Backlink] {
        &self.links
    }

    /// 引用了 `note` 的所有位置，按引用方路径和行号排序；不含笔记引用自己。
    pub fn backlinks(&self, note: &Path) -> Vec<&Backlink> {
        let Some((stem, rel)) = note_keys(note) else {
            return Vec::new();
        };
        let mut found: Vec<&Backlink> = self
            .links
            .iter()
            .filter(|link| link.path != note && matches_note(&link.target, &stem, &rel))
            .collect();
        found.sort_by(|a, b| (&a.rel, a.line).cmp(&(&b.rel, b.line)));
        found
    }

    /// 引用了 `note` 的笔记篇数（同一篇笔记里的多次引用只算一篇）。
    pub fn backlink_notes(&self, note: &Path) -> usize {
        let mut seen: Vec<&str> = Vec::new();
        for link in self.backlinks(note) {
            if !seen.contains(&link.rel.as_str()) {
                seen.push(&link.rel);
            }
        }
        seen.len()
    }

    /// 目标为 `target`（已归一化或原文均可）的所有出现。
    pub fn occurrences_of(&self, target: &str) -> Vec<&Backlink> {
        let key = normalize_target(target);
        self.by_target
            .get(&key)
            .map(|indices| indices.iter().map(|&i| &self.links[i]).collect())
            .unwrap_or_default()
    }
}

/// 递归收集 `current` 下的 Markdown 文件，跳过被排除的条目和隐藏目录。
fn collect_markdown(root: &Path, current: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
        if noto_search::excluded(&path, is_dir) {
            continue;
        }
        if is_dir {
            collect_markdown(root, &path, out);
        } else if is_markdown(&path) {
            out.push(path);
        }
    }
}

/// 按扩展名判断是不是 Markdown 笔记。
fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        })
}

/// 扫描一份文本里的全部 `[[…]]`，追加到 `out`。
fn scan_text(path: &Path, rel: &str, text: &str, out: &mut Vec<Backlink>) {
    for (line_index, line) in text.lines().enumerate() {
        for (raw, embed) in links_in_line(line) {
            let Some(target) = link_target(&raw) else {
                continue;
            };
            out.push(Backlink {
                path: path.to_path_buf(),
                rel: rel.to_owned(),
                line: line_index,
                text: snippet(line),
                raw,
                target,
                embed,
            });
        }
    }
}

/// 返回一行里的全部 `[[…]]`：括号之间的原文，以及它前面紧挨着 `!`（嵌入）。
fn links_in_line(line: &str) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    let mut rest = line;
    let mut offset = 0;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            break;
        };
        let raw = after[..end].trim().to_owned();
        if !raw.is_empty() {
            let before = &line[..offset + start];
            let embed = before.ends_with('!');
            found.push((raw, embed));
        }
        let consumed = start + 2 + end + 2;
        offset += consumed;
        rest = &rest[consumed..];
    }
    found
}

/// `[[…]]` 里的原文 → 目标笔记名：去掉别名、标题和 `.md`，统一分隔符。
fn link_target(raw: &str) -> Option<String> {
    let without_alias = raw.split('|').next().unwrap_or_default();
    let without_heading = without_alias
        .split('#')
        .next()
        .unwrap_or_default()
        .trim();
    if without_heading.is_empty() {
        return None;
    }
    Some(normalize_target(without_heading))
}

/// 目标名归一化：反斜杠转 `/`、去掉 `./` 和 `.md`、转小写。
fn normalize_target(target: &str) -> String {
    let mut text = target.trim().replace('\\', "/");
    while let Some(rest) = text.strip_prefix("./") {
        text = rest.to_owned();
    }
    // `get` 而不是直接切片：`.md` 的起点可能落在多字节字符中间（中文笔记名）。
    if let Some(end) = text.len().checked_sub(3)
        && text.get(end..).is_some_and(|tail| tail.eq_ignore_ascii_case(".md"))
    {
        text.truncate(end);
    }
    text.to_lowercase()
}

/// 一篇笔记的（文件名, 相对路径）用于匹配链接目标，均已归一化。
fn note_keys(note: &Path) -> Option<(String, String)> {
    let stem = note.file_stem()?.to_str()?.to_lowercase();
    let mut parts: Vec<&str> = Vec::new();
    for component in note.components() {
        if let std::path::Component::Normal(name) = component {
            parts.push(name.to_str()?);
        }
    }
    let mut rel = parts.join("/");
    if let Some(stripped) = rel.strip_suffix(".md").or_else(|| rel.strip_suffix(".MD")) {
        rel = stripped.to_owned();
    }
    Some((stem, rel.to_lowercase()))
}

/// 目标 `target` 是否指向（文件名, 相对路径）为 `stem`/`rel` 的笔记。
fn matches_note(target: &str, stem: &str, rel: &str) -> bool {
    target == stem || target == rel || rel.ends_with(&format!("/{target}"))
}

/// 一行原文的摘要：去掉首尾空白，按字符截断。
fn snippet(line: &str) -> String {
    let trimmed = line.trim();
    match trimmed.char_indices().nth(MAX_SNIPPET) {
        Some((at, _)) => trimmed[..at].to_owned(),
        None => trimmed.to_owned(),
    }
}

#[cfg(test)]
mod tests;

/// 库里的全部 Markdown 笔记（绝对路径，按路径排序）。
pub fn note_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_markdown(root, root, &mut files);
    files.sort();
    files
}

/// 从库里挑一篇笔记做“漫游”，返回它的路径。
///
/// 排除当前笔记和空文件；按最后修改时间加权——越久没动过越容易被抽到，这正是
/// “翻旧账”想要的分布。`seed` 决定抽中哪一篇，同一个 seed 结果相同，便于测试。
pub fn pick_note(root: &Path, current: Option<&Path>, seed: u64) -> Option<PathBuf> {
    let mut candidates: Vec<(PathBuf, u64)> = Vec::new();
    let mut total = 0u64;
    for path in note_files(root) {
        if current.is_some_and(|now| now == path) {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.len() == 0 {
            continue;
        }
        // 权重 = 1 + 距今天数，最多按 10 年算，避免极老的笔记独占。
        let weight = 1 + age_days(&meta).min(3650);
        total += weight;
        candidates.push((path, weight));
    }
    if candidates.is_empty() {
        return None;
    }
    let mut pick = splitmix64(seed) % total;
    for (path, weight) in candidates {
        if pick < weight {
            return Some(path);
        }
        pick -= weight;
    }
    None
}

/// 文件最后一次修改距今多少天（读不到时间时按 0 算）。
fn age_days(meta: &fs::Metadata) -> u64 {
    let Ok(modified) = meta.modified() else {
        return 0;
    };
    let Ok(age) = std::time::SystemTime::now().duration_since(modified) else {
        return 0;
    };
    age.as_secs() / 86_400
}

/// splitmix64：给定种子得到一个分布均匀的数。
fn splitmix64(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 今天的日期（本机时区）：(年, 月, 日)。
pub fn today_local() -> (i32, u32, u32) {
    use chrono::Datelike;
    let today = chrono::Local::now().date_naive();
    (today.year(), today.month(), today.day())
}

/// 每日笔记的相对路径：`<folder>/YYYY-MM-DD.md`，`folder` 为空时放在库根。
pub fn daily_relative_path(folder: &str, (year, month, day): (i32, u32, u32)) -> String {
    let name = format!("{year:04}-{month:02}-{day:02}.md");
    let folder = folder.trim_matches('/');
    if folder.is_empty() {
        name
    } else {
        format!("{folder}/{name}")
    }
}

/// 确保今天的每日笔记存在：不存在时创建目录和文件，写入标题行；返回它的绝对路径。
pub fn ensure_daily_note(root: &Path, folder: &str, date: (i32, u32, u32)) -> std::io::Result<PathBuf> {
    let rel = daily_relative_path(folder, date);
    let path = root.join(&rel);
    if path.exists() {
        return Ok(path);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let (year, month, day) = date;
    fs::write(&path, format!("# {year:04}-{month:02}-{day:02}\n\n"))?;
    Ok(path)
}


/// 打开记录：笔记相对路径 → 最后一次打开的时间（Unix 秒）。
///
/// 存在 `<vault>/.noto/opened.json`。文件读写失败一律当作“没有记录”，不影响笔记本身。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct OpenLog {
    opened: std::collections::BTreeMap<String, u64>,
}

impl OpenLog {
    /// 打开记录在库里的位置。
    pub fn path(root: &Path) -> PathBuf {
        root.join(".noto").join("opened.json")
    }

    /// 读库里的打开记录；文件不存在或损坏时返回空记录。
    pub fn load(root: &Path) -> Self {
        let Ok(text) = fs::read_to_string(Self::path(root)) else {
            return Self::default();
        };
        let opened: std::collections::BTreeMap<String, u64> =
            serde_json::from_str(&text).unwrap_or_default();
        Self { opened }
    }

    /// 把记录写回库里，目录不存在时创建。
    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        let path = Self::path(root);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(&self.opened)?;
        fs::write(path, text)
    }

    /// 记下 `rel`（相对库根、`/` 分隔）在 `now` 这一刻被打开。
    pub fn touch(&mut self, rel: &str, now: u64) {
        self.opened.insert(rel.to_owned(), now);
    }

    /// 返回 `rel` 最后一次被打开的时间；没有记录时 `None`。
    pub fn last_opened(&self, rel: &str) -> Option<u64> {
        self.opened.get(rel).copied()
    }

    /// 记录里有几篇笔记。
    pub fn len(&self) -> usize {
        self.opened.len()
    }

    /// 是否没有任何记录。
    pub fn is_empty(&self) -> bool {
        self.opened.is_empty()
    }
}

/// 和 [`pick_note`] 相同，但优先看“最后一次打开”而不是“最后修改”：
/// 有打开记录的按记录算，没有记录的按修改时间算（从没打开过的最容易被抽到）。
pub fn pick_note_with_log(
    root: &Path,
    current: Option<&Path>,
    seed: u64,
    log: &OpenLog,
) -> Option<PathBuf> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);

    let mut candidates: Vec<(PathBuf, u64)> = Vec::new();
    let mut total = 0u64;
    for path in note_files(root) {
        if current.is_some_and(|open| open == path) {
            continue;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.len() == 0 {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let last = log.last_opened(&rel).unwrap_or_else(|| modified_secs(&meta));
        let days = if now > last { (now - last) / 86_400 } else { 0 };
        let weight = 1 + days.min(3650);
        total += weight;
        candidates.push((path, weight));
    }
    if candidates.is_empty() {
        return None;
    }
    let mut pick = splitmix64(seed) % total;
    for (path, weight) in candidates {
        if pick < weight {
            return Some(path);
        }
        pick -= weight;
    }
    None
}

/// 文件最后修改时间（Unix 秒），读不到时按“很久以前”算。
fn modified_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|age| age.as_secs())
        .unwrap_or(0)
}

/// 库里出现的标签及次数，按次数从多到少、同次数按字母排序。
///
/// 只认 `#标签`：`#` 后紧跟字母、数字、汉字、`_`、`-`、`/`，且前面不是词字符（避免 URL 片段、
/// 代码里的 `#`）。标题的 `# ` 后面是空格，不会被当成标签。代码块里的 `#` 不做特殊处理——
/// 宁可多算，也不漏掉正文里的标签。
pub fn tags(root: &Path) -> Vec<(String, usize)> {
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for path in note_files(root) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines() {
            for tag in tags_in_line(line) {
                *counts.entry(tag).or_default() += 1;
            }
        }
    }
    let mut tags: Vec<(String, usize)> = counts.into_iter().collect();
    tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    tags
}

/// 一行里的全部标签（不含 `#`）。
fn tags_in_line(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut found = Vec::new();
    for (index, &ch) in chars.iter().enumerate() {
        if ch != '#' {
            continue;
        }
        // 前面紧挨着词字符时不算标签（`foo#bar`、网址片段）。
        if index > 0 && is_tag_char(chars[index - 1]) {
            continue;
        }
        let mut end = index + 1;
        while end < chars.len() && is_tag_char(chars[end]) {
            end += 1;
        }
        if end > index + 1 {
            found.push(chars[index + 1..end].iter().collect());
        }
    }
    found
}

/// 标签里允许出现的字符：字母、数字、汉字（或任何非 ASCII 文字）、`_`、`-`、`/`。
fn is_tag_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '-' | '/') || !ch.is_ascii()
}

/// 在库里按文件名找一篇笔记（`[[名字]]` 的解析），重名时取路径最短的那个。
pub fn find_note(root: &Path, name: &str) -> Option<PathBuf> {
    let wanted = name.split('#').next().unwrap_or_default().trim();
    if wanted.is_empty() {
        return None;
    }
    let wanted = wanted.trim_end_matches(".md");
    let mut best: Option<PathBuf> = None;
    for path in note_files(root) {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        if !stem.eq_ignore_ascii_case(wanted) {
            continue;
        }
        if best.as_ref().is_none_or(|b| path.components().count() < b.components().count()) {
            best = Some(path);
        }
    }
    best
}

/// 笔记的标题：第一个一级标题，没有时用文件名。
pub fn note_title(text: &str, path: &Path) -> String {
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("# ") {
            let title = rest.trim();
            if !title.is_empty() {
                return title.to_owned();
            }
        }
    }
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("未命名")
        .to_owned()
}

/// 嵌入显示的摘要：跳过标题行和空行，取前 `lines` 行正文，每行最多 `width` 个字符。
pub fn note_excerpt(text: &str, lines: usize, width: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line == "---" {
            continue;
        }
        let clipped: String = line.chars().take(width).collect();
        let clipped = if line.chars().count() > width {
            format!("{clipped}…")
        } else {
            clipped
        };
        out.push(clipped);
        if out.len() == lines {
            break;
        }
    }
    out.join("\n")
}

/// 日期加减天数，返回新的 (年, 月, 日)；日期非法时原样返回。
pub fn shift_date(date: (i32, u32, u32), days: i64) -> (i32, u32, u32) {
    use chrono::Datelike;
    let Some(base) = chrono::NaiveDate::from_ymd_opt(date.0, date.1, date.2) else {
        return date;
    };
    match base.checked_add_signed(chrono::Duration::days(days)) {
        Some(next) => (next.year(), next.month(), next.day()),
        None => date,
    }
}

/// 由库里的双向链接生成 Mermaid 的流程图源码（`graph LR`），供预览的图表渲染器画出来。
///
/// 只保留有连线的笔记（孤立笔记不画），节点数超过 `max_nodes` 时按连线多少取前几个。
/// 标签是笔记标题，用双引号括起；标题里的双引号换成单引号。
pub fn mermaid_graph(root: &Path, max_nodes: usize) -> String {
    let index = LinkIndex::build(root);

    // 相对路径 → 标题，作为节点。
    let title_of = |path: &Path| -> String {
        let text = fs::read_to_string(path).unwrap_or_default();
        note_title(&text, path)
    };

    // 边：引用方 → 被引用方；只保留库内真实存在的笔记。
    let mut edges: Vec<(String, String)> = Vec::new();
    for link in index.occurrences() {
        let Some(target) = find_note(root, &link.target) else {
            continue;
        };
        let from = link.path.strip_prefix(root).unwrap_or(&link.path);
        let to = target.strip_prefix(root).unwrap_or(&target);
        let (from, to) = (from.to_string_lossy().into_owned(), to.to_string_lossy().into_owned());
        if from == to || edges.contains(&(from.clone(), to.clone())) {
            continue;
        }
        edges.push((from, to));
    }

    // 按连线数排序，取前 `max_nodes` 篇。
    let mut degree: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for (from, to) in &edges {
        *degree.entry(from.clone()).or_default() += 1;
        *degree.entry(to.clone()).or_default() += 1;
    }
    let mut kept: Vec<String> = degree.keys().cloned().collect();
    kept.sort_by(|a, b| degree[b].cmp(&degree[a]).then_with(|| a.cmp(b)));
    kept.truncate(max_nodes);
    if kept.is_empty() {
        return String::new();
    }

    // 相对路径 → 稳定的节点 id。
    let mut ids: std::collections::BTreeMap<&str, String> = std::collections::BTreeMap::new();
    for (i, path) in kept.iter().enumerate() {
        ids.insert(path.as_str(), format!("n{i}"));
    }

    let mut out = String::from("graph LR\n");
    for path in &kept {
        let title = title_of(&root.join(path)).replace('"', "'");
        out.push_str(&format!("  {}[\"{}\"]\n", ids[path.as_str()], title));
    }
    for (from, to) in &edges {
        if let (Some(a), Some(b)) = (ids.get(from.as_str()), ids.get(to.as_str())) {
            out.push_str(&format!("  {a} --> {b}\n"));
        }
    }
    out
}

/// 月份加减：返回新的 (年, 月)。
pub fn shift_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let total = year * 12 + month as i32 - 1 + delta;
    (total.div_euclid(12), total.rem_euclid(12) as u32 + 1)
}

/// `month` 月 1 号是星期几：0 是周一，6 是周日。
pub fn month_start_weekday(year: i32, month: u32) -> u32 {
    use chrono::Datelike;
    let Some(date) = chrono::NaiveDate::from_ymd_opt(year, month, 1) else {
        return 0;
    };
    date.weekday().num_days_from_monday()
}

/// `month` 月有多少天。
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = shift_month(year, month, 1);
    let Some(first) = chrono::NaiveDate::from_ymd_opt(year, month, 1) else {
        return 30;
    };
    let Some(next) = chrono::NaiveDate::from_ymd_opt(next_year, next_month, 1) else {
        return 30;
    };
    (next - first).num_days() as u32
}
