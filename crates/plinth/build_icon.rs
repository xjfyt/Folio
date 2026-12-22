//! 生成 Windows 图标和版本资源（`.res`）：链接器直接接受这种格式，不需要资源编译器。

/// 资源类型：单个图标。
const RT_ICON: u16 = 3;
/// 资源类型：图标组，列出同一个图标的各个尺寸。
const RT_GROUP_ICON: u16 = 14;
/// 版本信息，也是资源管理器、任务栏为可执行文件选择显示名称的依据。
const RT_VERSION: u16 = 16;
/// 资源的内存标志：可移动、用时才加载、可丢弃。
const MEMORY_FLAGS: u16 = 0x1030;
/// 资源的语言：与语言无关。
const NEUTRAL_LANGUAGE: u16 = 0;
/// ICO 文件头的长度。
const ICO_HEADER: usize = 6;
/// ICO 目录项的长度。
const ICO_ENTRY: usize = 16;

/// 把 ICO 文件的内容 `ico` 转换成 `.res` 文件的内容；图标组的编号是 `group`。
///
/// 各尺寸的编号从 1 起。文件头不合法或目录项超出文件范围时返回 `None`。
pub fn icon_resources(ico: &[u8], group: u16) -> Option<Vec<u8>> {
    let word = |at: usize| Some(u16::from_le_bytes(ico.get(at..at + 2)?.try_into().ok()?));
    let long = |at: usize| Some(u32::from_le_bytes(ico.get(at..at + 4)?.try_into().ok()?));
    if word(0)? != 0 || word(2)? != 1 {
        return None;
    }
    let count = word(4)?;

    // `.res` 文件以一条类型和名称都是 0 的空记录开头，用来和 16 位格式区分。
    let mut res = Vec::new();
    push_resource(&mut res, 0, 0, 0, 0, &[]);

    let mut directory = vec![0, 0, 1, 0];
    directory.extend(count.to_le_bytes());
    for id in 1..=count {
        let entry = ICO_HEADER + ICO_ENTRY * usize::from(id - 1);
        let size = long(entry + 8)?;
        let offset = long(entry + 12)? as usize;
        let image = ico.get(offset..offset.checked_add(size as usize)?)?;
        push_resource(&mut res, RT_ICON, id, MEMORY_FLAGS, NEUTRAL_LANGUAGE, image);
        // 前 12 字节（尺寸、颜色数、位面、位深、数据长度）两种目录相同，最后的文件偏移换成编号。
        directory.extend(ico.get(entry..entry + 12)?);
        directory.extend(id.to_le_bytes());
    }
    push_resource(
        &mut res,
        RT_GROUP_ICON,
        group,
        MEMORY_FLAGS,
        NEUTRAL_LANGUAGE,
        &directory,
    );
    Some(res)
}

/// 向 `res` 追加一条资源记录；类型和名称都是编号，记录按 4 字节对齐。
fn push_resource(res: &mut Vec<u8>, kind: u16, name: u16, flags: u16, language: u16, data: &[u8]) {
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes());
    res.extend([0xff, 0xff]);
    res.extend(kind.to_le_bytes());
    res.extend([0xff, 0xff]);
    res.extend(name.to_le_bytes());
    // 数据版本。
    res.extend(0u32.to_le_bytes());
    res.extend(flags.to_le_bytes());
    res.extend(language.to_le_bytes());
    // 版本和特征。
    res.extend([0; 8]);
    res.extend(data);
    res.resize(res.len().next_multiple_of(4), 0);
}

/// 保留可执行文件名与安装标识，给 Windows Shell 提供独立的产品名称和文件说明。
/// 数字版本与 `release/common/config.mjs` 中的 MSI 版本一致，文本保留完整版本号。
pub fn append_version_info(res: &mut Vec<u8>, version: &str) -> Option<()> {
    let full = version.split('+').next()?;
    let (core, pre) = full.split_once('-').unwrap_or((full, ""));
    let mut parts = core.split('.');
    let mut component = || parts.next()?.parse::<u16>().ok().map(u32::from);
    let ms = component()? << 16 | component()?;
    let rev = pre
        .rsplit('.')
        .find_map(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let ls = component()? << 16 | u32::from(rev);
    // VS_FIXEDFILEINFO：签名、格式版本、文件和产品版本、标志、NT/Win32 应用程序、无日期。
    let fixed = [
        0xfeef04bd,
        0x10000,
        ms,
        ls,
        ms,
        ls,
        0x3f,
        if pre.is_empty() { 0 } else { 2 },
        0x40004,
        1,
        0,
        0,
        0,
    ];
    let mut info = Vec::new();
    let root = start_block(&mut info, "VS_VERSION_INFO", 52, false);
    info.extend(fixed.into_iter().flat_map(u32::to_le_bytes));
    let strings = start_block(&mut info, "StringFileInfo", 0, true);
    // 所有界面语言都使用同一英文名称，字符串表使用 en-US、Unicode。
    let table = start_block(&mut info, "040904B0", 0, true);
    for (key, value) in [
        ("FileDescription", "Folio"),
        ("ProductName", "Folio"),
        ("OriginalFilename", "plinth.exe"),
        ("InternalName", "plinth"),
        ("FileVersion", version),
        ("ProductVersion", version),
    ] {
        let len = u16::try_from(value.encode_utf16().count() + 1).ok()?;
        let at = start_block(&mut info, key, len, true);
        push_wide(&mut info, value);
        finish_block(&mut info, at)?;
    }
    finish_block(&mut info, table)?;
    finish_block(&mut info, strings)?;
    let vars = start_block(&mut info, "VarFileInfo", 0, true);
    let translation = start_block(&mut info, "Translation", 4, false);
    info.extend(0x0409u16.to_le_bytes());
    info.extend(1200u16.to_le_bytes());
    finish_block(&mut info, translation)?;
    finish_block(&mut info, vars)?;
    finish_block(&mut info, root)?;
    push_resource(res, RT_VERSION, 1, MEMORY_FLAGS, NEUTRAL_LANGUAGE, &info);
    Some(())
}

fn push_wide(out: &mut Vec<u8>, text: &str) {
    out.extend(text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
}

// 版本块按 DWORD 对齐。值长度对文本按 UTF-16 字计，对二进制按字节计。
fn start_block(out: &mut Vec<u8>, key: &str, len: u16, text: bool) -> usize {
    out.resize(out.len().next_multiple_of(4), 0);
    let at = out.len();
    out.extend(0u16.to_le_bytes());
    out.extend(len.to_le_bytes());
    out.extend(u16::from(text).to_le_bytes());
    push_wide(out, key);
    out.resize(out.len().next_multiple_of(4), 0);
    at
}

fn finish_block(out: &mut [u8], at: usize) -> Option<()> {
    let size = u16::try_from(out.len() - at).ok()?;
    out[at..at + 2].copy_from_slice(&size.to_le_bytes());
    Some(())
}
