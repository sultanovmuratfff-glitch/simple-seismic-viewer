use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    En = 0,
    Isv = 1,
    ZhCn = 2,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::En, Language::Isv, Language::ZhCn];

    pub const fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Isv => "isv",
            Language::ZhCn => "zh-CN",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Language::En),
            "isv" | "isv-cyrl" => Some(Language::Isv),
            "zh" | "zh-cn" | "zh_cn" | "zh-hans" => Some(Language::ZhCn),
            _ => None,
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Isv => "Меджусловјанскы",
            Language::ZhCn => "简体中文",
        }
    }

    pub const fn short_code(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::Isv => "ISV",
            Language::ZhCn => "中文",
        }
    }

    pub const fn docs_suffix(self) -> &'static str {
        match self {
            Language::En => "",
            Language::Isv => "cu/",
            Language::ZhCn => "zh/",
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => Language::Isv,
            2 => Language::ZhCn,
            _ => Language::En,
        }
    }
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(Language::En as u8);

pub fn current_language() -> Language {
    Language::from_u8(CURRENT_LANG.load(Ordering::Relaxed))
}

pub fn set_language(lang: Language) {
    CURRENT_LANG.store(lang as u8, Ordering::Relaxed);
}

/// Translate a static English UI string into the currently active language.
/// Returns `en` directly with zero overhead when `Language::En` is active.
pub fn tr(en: &'static str) -> &'static str {
    let lang = current_language();
    if lang == Language::En {
        return en;
    }
    let Some((isv, zh)) = lookup(en) else {
        return en;
    };
    match lang {
        Language::En => en,
        Language::Isv => isv,
        Language::ZhCn => zh,
    }
}

/// Convenience helper for selecting directly between explicit translations.
pub fn pick<'a>(en: &'a str, isv: &'a str, zh: &'a str) -> &'a str {
    match current_language() {
        Language::En => en,
        Language::Isv => isv,
        Language::ZhCn => zh,
    }
}

fn lookup(en: &str) -> Option<(&'static str, &'static str)> {
    Some(match en {
        // --- Top Menu & Native macOS Menu ---
        "Simple Seismic Viewer" => ("Simple Seismic Viewer", "Simple Seismic Viewer"),
        "About Simple Seismic Viewer" => ("О Simple Seismic Viewer", "关于 Simple Seismic Viewer"),
        "Quit Simple Seismic Viewer" => ("Выјти из Simple Seismic Viewer", "退出 Simple Seismic Viewer"),
        "File" => ("Фајл", "文件"),
        "Open Local Folder..." => ("Отворити локалну папку...", "打开本地文件夹..."),
        "Open Local Folder... (Ctrl+O)" => ("Отворити локалну папку... (Ctrl+O)", "打开本地文件夹... (Ctrl+O)"),
        "Connect to Remote..." => ("Подкључити удаљено...", "连接远程存储..."),
        "Connect to Remote... (Ctrl+Shift+O)" => ("Подкључити удаљено... (Ctrl+Shift+O)", "连接远程存储... (Ctrl+Shift+O)"),
        "Close Remote Connection" => ("Затворити удаљену везу", "关闭远程连接"),
        "View" => ("Вид", "视图"),
        "Language" => ("Језык", "语言"),
        "Interface Language" => ("Језык интерфејса", "界面语言"),
        "Operations" => ("Операције", "操作"),
        "Toggle Project Objects" => ("Показати/скрыти објекты пројекта", "切换项目对象面板"),
        "Toggle Project Objects (Cmd+\\ / Shift+F11)" => ("Објекты пројекта (Cmd+\\ / Shift+F11)", "切换项目对象 (Cmd+\\ / Shift+F11)"),
        "Reset Saved Settings..." => ("Повратити схрањене настројкы...", "重置已保存的设置..."),
        "Reset Saved Layout..." => ("Повратити схрањены макет...", "重置已保存的布局..."),
        "Reset Saved Layout?" => ("Повратити схрањены макет?", "重置已保存的布局？"),
        "Reset all saved workspaces, window layouts, and display settings to defaults?" => (
            "Повратити всє схрањене рабоче пространства, макеты окон и настројкы показа на стандартне?",
            "确定将所有已保存的工作区、窗口布局和显示设置重置为默认值吗？",
        ),
        "Tools" => ("Инструменты", "工具"),
        "4D Animation..." => ("4D Анимација...", "4D 动画..."),
        "Difference / Norm..." => ("Разница / Норма...", "差值 / 范数..."),
        "Cache & Storage..." => ("Кеш и хранилишче...", "缓存与存储..."),
        "Help" => ("Помоч", "帮助"),
        "Documentation" => ("Документација", "文档"),
        "Cross-platform 2D/3D/4D seismic data viewer (SEG-Y, Zarr, MDIO)." => (
            "Междуплатформенны преглєдач 2D/3D/4D сєјсмичных даных (SEG-Y, Zarr, MDIO).",
            "跨平台 2D/3D/4D 地震数据浏览器（支持 SEG-Y、Zarr、MDIO）。",
        ),

        // --- Colormaps & View Operations ---
        "Colormap: Red-White-Blue" => ("Палитра: Червено-Бєло-Сиња", "色标：红-白-蓝"),
        "Colormap: Blue-White-Red" => ("Палитра: Сињо-Бєло-Червена", "色标：蓝-白-红"),
        "Colormap: Grayscale" => ("Палитра: Сєра шкала", "色标：灰度"),
        "Colormap: Seismic Classic" => ("Палитра: Сєјсмична класична", "色标：经典地震"),
        "Colormap: Turbo" => ("Палитра: Turbo", "色标：Turbo"),
        "Colormap: Jet" => ("Палитра: Jet", "色标：Jet"),
        "Colormap: Viridis" => ("Палитра: Viridis", "色标：Viridis"),
        "Colormap: Inferno" => ("Палитра: Inferno", "色标：Inferno"),
        "Colormap: Plasma" => ("Палитра: Plasma", "色标：Plasma"),
        "Red-White-Blue" => ("Червено-Бєло-Сиња", "红-白-蓝"),
        "Blue-White-Red" => ("Сињо-Бєло-Червена", "蓝-白-红"),
        "Grayscale" => ("Сєра шкала", "灰度"),
        "Seismic Classic" => ("Сєјсмична класична", "经典地震"),
        "Toggle Header Plot" => ("График заглавја", "切换道头曲线"),
        "Toggle Wiggle (W)" => ("Вигл-трасы (W)", "切换波形显示 (W)"),
        "Toggle Color" => ("Барвны показ", "切换色彩显示"),
        "Toggle Z-Lines" => ("Линије Z", "切换 Z 轴网格线"),
        "Toggle Reversed Polarity" => ("Обратна поларность", "切换反极性"),
        "Toggle 3D Cube Box" => ("Рамка 3D куба", "切换 3D 立方体边框"),
        "Toggle 3D Cutaway" => ("3D высєчка", "切换 3D 剖切模式"),
        "Toggle 3D Cut Plane" => ("3D сєкуча плошча", "切换 3D 切面"),

        // --- Enum Labels (dsp, segy, derived, cloud, segy_detect) ---
        "Sym %" => ("Сим. %", "对称 %"),
        "Asym %" => ("Асим. %", "非对称 %"),
        "Manual" => ("Ручно", "手动"),
        "Alpha" => ("Алфа", "透明度混合"),
        "Wiggle / Color" => ("Вигл / Барва", "波形 / 色彩"),
        "Swipe Curtain" => ("Завєса", "卷帘对比"),
        "Checkerboard" => ("Шаховница", "棋盘格"),
        "Interleaved" => ("Чередовање", "交替显示"),
        "Auto" => ("Авто", "自动"),
        "Big-endian" => ("Big-endian", "大端序 (Big-endian)"),
        "Little-endian" => ("Little-endian", "小端序 (Little-endian)"),
        "Inline" => ("Инлајн", "主测线"),
        "Crossline" => ("Крослајн", "联络线"),
        "Z Slice" => ("Z-срєз", "Z 切片"),
        "Arbitrary Cut" => ("Произвољны срєз", "任意剖面"),
        "Offset (m)" => ("Вынос (m)", "偏移距 (m)"),
        "CDP X" => ("CDP X", "CDP X"),
        "Elevation (m)" => ("Высота (m)", "高程 (m)"),
        "Inline / Xline" => ("Инлајн / Крослајн", "主测线 / 联络线"),
        "Trace Seq" => ("Број трасы", "道序号"),
        "Raw (A - B)" => ("Разница (A - B)", "原始差值 (A - B)"),
        "Abs |A - B|" => ("Модуљ |A - B|", "绝对差值 |A - B|"),
        "Per-Trace L1" => ("Потрасна L1", "逐道 L1 范数"),
        "Per-Trace L2" => ("Потрасна L2", "逐道 L2 范数"),
        "Per-Trace RMS" => ("Потрасна RMS", "逐道 RMS"),
        "SEG-Y rev2 marker" => ("маркер SEG-Y rev2", "SEG-Y rev2 标记"),
        "auto-detected" => ("авто-открыто", "自动检测"),
        "default" => ("стандартно", "默认"),

        // --- Sidebar, Workspaces & Toolbar ---
        "Project Objects" => ("Објекты пројекта", "项目对象"),
        "Window Objects" => ("Објекты окна", "窗口对象"),
        "Open Folder" => ("Отворити папку", "打开文件夹"),
        "Browse Folders..." => ("Преглєдати папкы...", "浏览文件夹..."),
        "Browse Current Folder" => ("Преглєдати текучу папку", "浏览当前文件夹"),
        "Connect to Remote / Switch Connection (Cmd+Shift+O)" => (
            "Подкључити удаљено / смєнити везу (Cmd+Shift+O)",
            "连接远程存储 / 切换连接 (Cmd+Shift+O)",
        ),
        "Open Cache & Storage / Network I/O settings" => (
            "Отворити настројкы кеша, хранилишча и мрєжи",
            "打开缓存、存储与网络 I/O 设置",
        ),
        "No folder opened" => ("Папка не отворена", "未打开文件夹"),
        "Open a local or remote folder, or drop a folder onto the window." => (
            "Отворите локалну или удаљену папку, или превлєките папку у окно.",
            "打开本地或远程文件夹，或将文件夹拖放到窗口中。",
        ),
        "Open a local or remote folder to inspect headers and structure." => (
            "Отворите локалну или удаљену папку, да бы преглєдати заглавја и структуру.",
            "打开本地或远程文件夹以查看道头和数据结构。",
        ),
        "Filter files..." => ("Фильтр фајлов...", "筛选文件..."),
        "No files match filter." => ("Нєма фајлов за фильтром.", "没有匹配的文件。"),
        "No dataset loaded" => ("Набор даных не загружен", "未加载数据集"),
        "Drag dataset from Project Objects" => (
            "Превлєките набор даных из «Објекты пројекта»",
            "从“项目对象”拖放数据集到此处",
        ),
        "Drag 4D animation onto any viewport window" => (
            "Превлєките 4D анимацију у љубо окно просмотра",
            "将 4D 动画拖放到任意视口窗口",
        ),
        "Click to inspect Headers/Structure, or drag onto any window" => (
            "Кликните за преглєд заглавјев/структуры или превлєките у окно",
            "点击查看道头/结构，或拖放到任意窗口",
        ),
        "Delete this 4D animation (keeps SEG-Y files)" => (
            "Удалити туту 4D анимацију (фајлы SEG-Y остајут)",
            "删除此 4D 动画（保留 SEG-Y 文件）",
        ),
        "Layout:" => ("Макет:", "布局："),
        "Rows (N)" => ("Рєды (N)", "行数 (N)"),
        "Columns (M)" => ("Столбцы (M)", "列数 (M)"),
        "Fit" => ("Вмєстити", "自适应"),
        "Reset all window sizes to fit workspace" => (
            "Выровнати размєры всєх окон по пространству",
            "重置所有窗口大小以适配工作区",
        ),
        "Win:" => ("Окно:", "窗口："),
        "W:" => ("Ш:", "宽："),
        "H:" => ("В:", "高："),
        "Active window column width (unbounded)" => (
            "Ширина столбца активнога окна",
            "当前窗口列宽（无限制）",
        ),
        "Active window row height (unbounded)" => (
            "Высота рєда активнога окна",
            "当前窗口行高（无限制）",
        ),
        "SEG-Y EBCDIC, Binary & Trace Headers (Cmd+4)" => (
            "Заглавја SEG-Y: EBCDIC, бинарно и трасы (Cmd+4)",
            "SEG-Y EBCDIC、二进制头与道头 (Cmd+4)",
        ),
        "MDIO Structure, Attributes, Codecs & Coordinates (Cmd+4)" => (
            "Структура MDIO, атрибуты, кодекы и координаты (Cmd+4)",
            "MDIO 结构、属性、编解码与坐标 (Cmd+4)",
        ),
        "Zarr Schema, Structure, Codecs & Coordinates (Cmd+4)" => (
            "Схема Zarr, структура, кодекы и координаты (Cmd+4)",
            "Zarr 架构、结构、编解码与坐标 (Cmd+4)",
        ),
        "Derived Volume Structure & Trace Values (Cmd+4)" => (
            "Структура изведенога објема и значења трас (Cmd+4)",
            "派生数据体结构与道采样值 (Cmd+4)",
        ),

        // --- Viewport Controls ---
        "Toggle Window Objects" => ("Показати/скрыти објекты окна", "切换窗口对象面板"),
        "Toggle 2D / 3D rendering in this window" => (
            "Перекључити 2D / 3D показ у тому окну",
            "切换此窗口的 2D / 3D 渲染",
        ),
        "Toggle 2D distance/time ruler (R)" => (
            "Линејка разстојања/врємене 2D (R)",
            "切换 2D 距离/时间标尺 (R)",
        ),
        "View operations (1:1, Colorbar, Z-Lines, Header Plot)" => (
            "Операције вида (1:1, Шкала барв, Линије Z, График заглавја)",
            "视图操作（1:1、色标、Z 轴线、道头曲线）",
        ),
        "Close window" => ("Затворити окно", "关闭窗口"),
        "Show / Hide in this window" => ("Показати / скрыти у тому окну", "在此窗口中显示 / 隐藏"),
        "Display & Scale" => ("Показ и масштаб", "显示与缩放"),
        "Gain" => ("Усиљење", "增益"),
        "Clip" => ("Ограничење", "限幅"),
        "Auto %" => ("Авто %", "自动 %"),
        "Min" => ("Мин", "最小"),
        "Max" => ("Макс", "最大"),
        "Color" => ("Барва", "色彩"),
        "Wiggle" => ("Вигл", "波形"),
        "Colorbar" => ("Шкала барв", "色标"),
        "Z-Lines" => ("Линије Z", "Z 轴线"),
        "Header Plot" => ("График заглавја", "道头曲线"),
        "Reversed polarity" => ("Обратна поларность", "反极性"),
        "Preserve 1:1 aspect ratio" => ("Схранити пропорције 1:1", "保持 1:1 纵横比"),
        "Reset 2D stretch & pan" => ("Повратити 2D масштаб и сдвиг", "重置 2D 缩放与平移"),
        "Horizontal stretch (width)" => ("Горизонтално разтєжење (ширина)", "水平拉伸（宽度）"),
        "Vertical stretch (length)" => ("Вертикално разтєжење (высота)", "垂直拉伸（长度）"),
        "Zoom X:" => ("Масштаб X:", "X 缩放："),
        "Zoom Y:" => ("Масштаб Y:", "Y 缩放："),
        "Slice step increment" => ("Шаг срєза", "切片步长"),
        "3D Cube & Cut Plane" => ("3D куб и сєкуча плошча", "3D 立方体与切面"),
        "Cube Box" => ("Рамка куба", "立方体边框"),
        "Cutaway" => ("Высєчка", "剖切模式"),
        "Cut Plane" => ("Сєкуча плошча", "切面"),
        "Layer Blend" => ("Смєшивање слојев", "图层混合"),
        "Mode" => ("Режим", "模式"),
        "Mode:" => ("Режим:", "模式："),
        "Invert" => ("Инверт.", "反转"),
        "Inv" => ("Инв", "反"),
        "Swap" => ("Смєнити", "交换"),
        "Swap A/B" => ("Смєнити A/B", "交换 A/B"),
        "Swap Layer A and Layer B" => ("Смєнити слој A и слој B", "交换图层 A 和图层 B"),
        "A: Color | B: Wiggle" => ("A: Барва | B: Вигл", "A：色彩 | B：波形"),
        "Toggle vertical/horizontal curtain split" => (
            "Перекључити вертикалну/горизонталну завєсу",
            "切换垂直/水平卷帘方向",
        ),
        "Header Filters" => ("Фильтры заглавјев", "道头筛选"),
        "Header Filters (Active)" => ("Фильтры заглавјев (активне)", "道头筛选（已启用）"),
        "Header Filters..." => ("Фильтры заглавјев...", "道头筛选..."),
        "Filter traces by Offset, FFID, ShotPoint, or custom SEG-Y headers" => (
            "Фильтровати трасы за выносом, FFID, пунктом взрыва или иным заглавјем SEG-Y",
            "按偏移距、FFID、炮点或自定义 SEG-Y 道头筛选地震道",
        ),
        "Geometry not recognized — open Headers / Structure to check header bytes" => (
            "Геометрија не распознана — отворите «Заглавја / Структура» да бы провєрити бајты",
            "未识别观测系统 — 请打开“道头 / 结构”检查字节偏移",
        ),

        // --- 4D Animation ---
        "Live" => ("Уживо", "实时"),
        "Live Watch: auto-jump to newly detected iterations in folder" => (
            "Набљудење уживо: авто-переход к новым итерацијам у папкє",
            "实时监控：自动跳转到文件夹中新检测到的迭代",
        ),
        "Loop" => ("Цикл", "循环"),
        "Reverse" => ("Обратно", "反向"),
        "FPS" => ("Кадр/с", "帧率"),
        "Freeze colorbar min/max across all 4D iterations" => (
            "Замрозити шкалу барв (мин/макс) за всє 4D итерације",
            "在所有 4D 迭代间锁定色标范围",
        ),
        "Percentile clip (suppresses FWI/RTM singularities)" => (
            "Процентилно ограничење (подављаје пикы FWI/RTM)",
            "百分位限幅（抑制 FWI/RTM 奇异值）",
        ),
        "Animation Name:" => ("Назва анимације:", "动画名称："),
        "Add All" => ("Додати всє", "全部添加"),
        "Add Sorted (A-Z)" => ("Додати сорт. (A-Z)", "按名称排序添加"),
        "Sort A-Z" => ("Сорт. A-Z", "A-Z 排序"),
        "Append matching open files in current list order" => (
            "Додати отворене фајлы у текучем порядку",
            "按当前列表顺序追加匹配的已打开文件",
        ),
        "Append matching open files sorted naturally" => (
            "Додати отворене фајлы у природном порядку",
            "按自然排序追加匹配的已打开文件",
        ),
        "Sort selected frames naturally" => (
            "Отсортировати избране кадры природно",
            "按自然顺序排序已选帧",
        ),
        "Click + on open files to assemble frames in order." => (
            "Кликните + на отвореных фајлах, да бы собрати кадры по порядку.",
            "点击已打开文件旁的 + 号按顺序添加帧。",
        ),
        "Add at least 2 frames" => ("Додајте барем 2 кадра", "请至少添加 2 帧"),
        "No open SEG-Y files. Open or drop SEG-Y files first." => (
            "Нєма отвореных фајлов SEG-Y. Сперва отворите или превлєките фајлы.",
            "没有已打开的 SEG-Y 文件。请先打开或拖放 SEG-Y 文件。",
        ),

        // --- 1D Trace, Spectrum & DSP ---
        "Amplitude Spectrum (dB vs Hz)" => ("Спектр амплитуд (dB vs Hz)", "振幅谱 (dB vs Hz)"),
        "Spectrum:" => ("Спектр:", "频谱："),
        "FFT (Amp & Phase)" => ("FFT (Ампл. и фаза)", "FFT（振幅与相位）"),
        "DSP & Resampling" => ("DSP и передискретизација", "DSP 与重采样"),
        "Enable AGC" => ("Вкључити AGC", "启用 AGC"),
        "RMS AGC" => ("RMS AGC", "RMS AGC"),
        "Gaussian AGC" => ("Гаусова AGC", "高斯 AGC"),
        "Bandpass" => ("Полосны фильтр", "带通滤波"),
        "Bandpass Filter (Ormsby Hz)" => ("Полосны фильтр (Ормсби, Hz)", "带通滤波器（Ormsby Hz）"),
        "Ormsby bandpass corners (Hz): f1 Low-cut, f2 Low-pass, f3 High-pass, f4 High-cut" => (
            "Граничне частоты Ормсби (Hz): f1 срєз низов, f2 нижња полоса, f3 верхња полоса, f4 срєз верхов",
            "Ormsby 带通拐点频率 (Hz)：f1 低截、f2 低通、f3 高通、f4 高截",
        ),
        "Target dt (ms):" => ("Цєљны dt (ms):", "目标采样间隔 dt (ms)："),
        "Resample & Apply" => ("Передискр. и примєнити", "重采样并应用"),
        "Reset Spec" => ("Повратити спектр", "重置频谱"),
        "Close trace values" => ("Затворити значења трасы", "关闭道采样值"),
        "Amplitude" => ("Амплитуда", "振幅"),
        "Sample" => ("Отсчет", "采样"),

        // --- Headers, Geometry & Filters (views.rs) ---
        "EBCDIC Textual Header" => ("Текстово заглавје EBCDIC", "EBCDIC 文本头"),
        "Binary Header (400 bytes)" => ("Бинарно заглавје (400 бајтов)", "二进制文件头（400 字节）"),
        "Geometry & Byte Order" => ("Геометрија и порядок бајтов", "观测系统与字节序"),
        "Byte order:" => ("Порядок бајтов:", "字节序："),
        "SEG-Y files are usually Big-endian, but Seismic Unix and some PC exports use Little-endian. Auto detects byte order from the file header." => (
            "Фајлы SEG-Y обычно користајут Big-endian, но Seismic Unix и нєкоторе експорты на PC — Little-endian. «Авто» опредељаје порядок бајтов из заглавја фајла.",
            "SEG-Y 文件通常为大端序，但 Seismic Unix 和部分 PC 导出文件使用小端序。“自动”会根据文件头自动检测字节序。",
        ),
        "Advanced (CDP X/Y, scalar, integer size)" => (
            "Додатково (CDP X/Y, скаљар, тип цєлых)",
            "高级设置（CDP X/Y、比例因子、整数位宽）",
        ),
        "1-based SEG-Y trace header byte offset (1..=239)" => (
            "Смєшчење бајта у заглавју трасы SEG-Y (1..=239)",
            "从 1 开始的 SEG-Y 道头字节偏移（1..=239）",
        ),
        "Use for all SEG-Y files in this folder" => (
            "Примєнити ко всєм фајлам SEG-Y у тој папкє",
            "应用于当前文件夹中的所有 SEG-Y 文件",
        ),
        "Apply these header byte and byte-order settings as the default for all SEG-Y files in the current folder" => (
            "Задати тыје настројкы бајтов и порядка бајтов како стандартне за всє фајлы SEG-Y у текучој папкє",
            "将这些字节偏移和字节序设为当前文件夹所有 SEG-Y 文件的默认设置",
        ),
        "Scan sampled traces to find which header bytes form a 3D inline/crossline grid" => (
            "Сканировати выборку трас, да бы најти бајты 3D сєткы инлајн/крослајн",
            "扫描抽样道以查找构成 3D 主测线/联络线网格的道头字节",
        ),
        "Reset header bytes to the SEG-Y Rev 1 / Rev 2 standard (Inline 189, Crossline 193)" => (
            "Повратити бајты заглавја к стандарту SEG-Y Rev 1 / Rev 2 (Инлајн 189, Крослајн 193)",
            "将道头字节重置为 SEG-Y Rev 1 / Rev 2 标准（Inline 189，Crossline 193）",
        ),
        "Remove custom settings for this file and reopen with defaults" => (
            "Удалити личне настројкы за тој фајл и отворити со стандартными",
            "移除此文件的自定义设置并使用默认设置重新打开",
        ),
        "Use these" => ("Примєнити тыје", "使用这些设置"),
        "Apply Header Changes" => ("Примєнити измєнења заглавја", "应用道头更改"),
        "Save SEG-Y..." => ("Схранити SEG-Y...", "保存 SEG-Y..."),
        "Job ID:" => ("ID задања:", "作业 ID："),
        "Line Number:" => ("Број линије:", "测线号："),
        "Sample Interval (µs):" => ("Интервал отсчетов (µs):", "采样间隔 (µs)："),
        "Samples / Trace:" => ("Отсчетов / траса:", "每道采样点数："),
        "Data Sample Format:" => ("Формат отсчетов:", "采样数据格式："),
        "Measurement System (1=m, 2=ft):" => ("Система мєр (1=m, 2=ft):", "度量单位（1=米，2=英尺）："),
        "Trace Header Filters" => ("Фильтры заглавјев трас", "道头筛选器"),
        "Header filtering is only supported for SEG-Y datasets." => (
            "Фильтрација заглавјев поддрживаје се лихо за наборы SEG-Y.",
            "道头筛选仅支持 SEG-Y 数据集。",
        ),
        "Scan trace headers across file to discover varying offsets / shotpoints / folds" => (
            "Сканировати заглавја трас у фајлу ради поиска выносов / пунктов взрыва / кратности",
            "扫描全文件道头以发现变化的偏移距 / 炮点 / 覆盖次数",
        ),
        "X Axis:" => ("Ось X:", "X 轴："),
        "Y Axis:" => ("Ось Y:", "Y 轴："),
        "Duplicates per (X, Y) bin:" => ("Дубликаты у (X, Y) бину:", "每个 (X, Y) 面元中的重复道："),
        "Keep as is" => ("Оставити како је", "保持原样"),
        "+ Add Filter" => ("+ Додати фильтр", "+ 添加筛选条件"),
        "Apply Filter" => ("Примєнити фильтр", "应用筛选"),
        "Remove filter rule" => ("Удалити правило фильтра", "删除筛选规则"),
        "Custom byte offset..." => ("Своје смєшчење бајта...", "自定义字节偏移..."),
        "Previous unique value" => ("Предыдуче уникално значење", "上一个唯一值"),
        "Next unique value" => ("Слєдуче уникално значење", "下一个唯一值"),
        "Previous page" => ("Предыдуча страница", "上一页"),
        "Next page" => ("Слєдуча страница", "下一页"),
        "Jump to trace #" => ("Перејти к трасє #", "跳转到道号 #"),
        "Out-of-core paged view — click a row to load & inspect trace samples" => (
            "Страничны преглєд без загрузки у RAM — кликните рєд, да бы преглєдати отсчеты трасы",
            "核外分页视图 — 点击任意行加载并查看该道采样值",
        ),
        "Properties & Coordinates" => ("Својства и координаты", "属性与坐标"),
        "Metadata Attributes / Schema JSON (read-only)" => (
            "Атрибуты метаданых / Схема JSON (лихо чтење)",
            "元数据属性 / JSON 架构（只读）",
        ),
        "Path / Node" => ("Путь / Узел", "路径 / 节点"),
        "Description" => ("Описание", "描述"),
        "Traces" => ("Трасы", "地震道"),
        "Geometry" => ("Геометрија", "观测系统"),
        "Volume" => ("Објем", "数据体"),
        "Index" => ("Индекс", "索引"),
        "Backend" => ("Бекенд", "后端"),
        "Range" => ("Дијапазон", "范围"),

        // --- Difference / Norm Dialog ---
        "Tools — Difference / Per-Trace Norm" => ("Инструменты — Разница / Норма по трасам", "工具 — 差值 / 逐道范数"),
        "Load at least 2 datasets to compute a difference or norm." => (
            "Загрузите барем 2 набора даных за вычислење разницы или нормы.",
            "请至少加载 2 个数据集以计算差值或范数。",
        ),
        "Object A:" => ("Објект A:", "对象 A："),
        "Object B:" => ("Објект B:", "对象 B："),
        "Name:" => ("Назва:", "名称："),
        "Select two different datasets for Object A and Object B." => (
            "Изберите два разне набора даных за Објект A и Објект B.",
            "请为对象 A 和对象 B 选择两个不同的数据集。",
        ),

        // --- Cache & Storage / Settings Dialog ---
        "Tools — Cache & Storage" => ("Инструменты — Кеш и хранилишче", "工具 — 缓存与存储"),
        "Cache & Storage / Settings" => ("Кеш, хранилишче и настројкы", "缓存、存储与设置"),
        "Two-Tier LRU Cache" => ("Двууровневы LRU-кеш", "两级 LRU 缓存"),
        "Clear RAM" => ("Очистити RAM", "清空内存缓存"),
        "Clear Disk" => ("Очистити диск", "清空磁盘缓存"),
        "Network & Remote I/O" => ("Мрєжа и удаљены I/O", "网络与远程 I/O"),
        "Cancel In-Flight" => ("Отмєнити текуче", "取消进行中的请求"),
        "Cancel All I/O" => ("Отмєнити весть I/O", "取消全部 I/O"),
        "Cancel Jobs" => ("Отмєнити задања", "取消任务"),
        "Cancel in-flight slice & remote I/O" => (
            "Отмєнити текучу загрузку срєзов и удаљены I/O",
            "取消正在进行的切片与远程 I/O",
        ),
        "Reset Net Stats" => ("Обнулити статистику", "重置网络统计"),
        "Local I/O Backend (for newly opened files)" => (
            "Локалны I/O бекенд (за ново-отворене фајлы)",
            "本地 I/O 后端（用于新打开的文件）",
        ),
        "Loaded Volumes & Geometry Index" => ("Загружене објемы и индекс геометрије", "已加载数据体与几何索引"),
        "Build .idx" => ("Построити .idx", "构建 .idx"),

        // --- Remote Connection Palette ---
        "ACTIVE CONNECTION" => ("АКТИВНА ВЕЗА", "当前连接"),
        "SAVED CONNECTIONS" => ("СХРАЊЕНЕ ВЕЗЫ", "已保存的连接"),
        "SSH CONFIG HOSTS" => ("ХОСТЫ SSH CONFIG", "SSH 配置主机"),
        "ADD NEW CONNECTION" => ("ДОДАТИ НОВУ ВЕЗУ", "添加新连接"),
        "+ Add New SSH / SFTP Host..." => ("+ Додати новы хост SSH / SFTP...", "+ 添加新的 SSH / SFTP 主机..."),
        "+ Add New S3 / S3-Compatible..." => ("+ Додати новы S3 / S3-совмєстимы...", "+ 添加新的 S3 / S3 兼容存储..."),
        "+ Add New Google Cloud Storage (GCS)..." => ("+ Додати новы Google Cloud Storage (GCS)...", "+ 添加新的 Google Cloud Storage (GCS)..."),
        "+ Add New HTTP(S) Storage..." => ("+ Додати ново хранилишче HTTP(S)...", "+ 添加新的 HTTP(S) 存储..."),
        "Search saved connections, SSH hosts, or paste ssh user@host / sftp:// / s3:// / gs:// / https://" => (
            "Искати схрањене везы, SSH-хосты или вклєити ssh user@host / sftp:// / s3:// / gs:// / https://",
            "搜索已保存的连接、SSH 主机，或粘贴 ssh user@host / sftp:// / s3:// / gs:// / https://",
        ),
        "No matching saved connections." => ("Нєма схрањеных вез за запросом.", "没有匹配的已保存连接。"),
        "No SSH hosts parsed (set SSH config path above or add manually below)." => (
            "Хосты SSH не најдены (укажите путь к SSH config выше или додајте ручно ниже).",
            "未解析到 SSH 主机（请在上方设置 SSH 配置路径或在下方手动添加）。",
        ),
        "Connect / Open Folder" => ("Подкључити / Отворити папку", "连接 / 打开文件夹"),
        "Configure Connection..." => ("Настроити везу...", "配置连接..."),
        "Configure" => ("Настроити", "配置"),
        "Listing remote directory..." => ("Чтење удаљенога каталога...", "正在列出远程目录..."),
        "No subdirectories or supported datasets found here." => (
            "Ту не најдено подпапок или поддрживаных наборов даных.",
            "此处未找到子目录或受支持的数据集。",
        ),
        "Profile Name:" => ("Назва профиља:", "配置名称："),
        "Type:" => ("Тип:", "类型："),
        "Host:" => ("Хост:", "主机："),
        "Port:" => ("Порт:", "端口："),
        "User:" => ("Користник:", "用户名："),
        "Remote Path:" => ("Удаљены путь:", "远程路径："),
        "ProxyJump:" => ("ProxyJump:", "跳板机 (ProxyJump)："),
        "Identity File:" => ("Фајл кључа:", "私钥文件："),
        "SSH Config (-F):" => ("SSH Config (-F):", "SSH 配置 (-F)："),
        "SSH Command:" => ("Команда SSH:", "SSH 命令："),
        "Parse" => ("Разобрати", "解析"),
        "Folder URI:" => ("URI папкы:", "文件夹 URI："),
        "Folder URL:" => ("URL папкы:", "文件夹 URL："),
        "Endpoint URL:" => ("URL конечне точкы:", "终端节点 URL："),
        "Region:" => ("Регион:", "区域："),
        "Access Key ID:" => ("Access Key ID:", "Access Key ID："),
        "Secret Key:" => ("Секретны кључ:", "Secret Key："),
        "Service Account JSON:" => ("JSON сервиснога акаунта:", "服务账号 JSON："),
        "Allow HTTP" => ("Дозволити HTTP", "允许 HTTP"),
        "Virtual-hosted S3" => ("Virtual-hosted S3", "虚拟主机风格 S3"),
        "Save Profile" => ("Схранити профиљ", "保存配置"),
        "Save profile" => ("Схранити профиљ", "保存配置"),
        "Confirm Remove" => ("Подтвердити удаљење", "确认删除"),
        "Optional (defaults to SSH config User)" => ("Необєзат. (стандартно User из SSH config)", "可选（默认使用 SSH 配置中的用户）"),
        "Optional bastion host" => ("Необєзат. бастион-хост", "可选跳板机"),
        "Optional private key path" => ("Необєзат. путь к приватному кључу", "可选私钥路径"),
        "Optional custom SSH config" => ("Необєзат. свој SSH config", "可选自定义 SSH 配置"),
        "Optional Service Account JSON path" => ("Необєзат. путь к JSON сервиснога акаунта", "可选服务账号 JSON 路径"),
        "Optional (e.g. https://storage.yandexcloud.net or http://127.0.0.1:9000)" => (
            "Необєзат. (напр. https://storage.yandexcloud.net или http://127.0.0.1:9000)",
            "可选（如 https://storage.yandexcloud.net 或 http://127.0.0.1:9000）",
        ),
        "Optional custom/emulator host (e.g. http://127.0.0.1:4443)" => (
            "Необєзат. свој хост / емуљатор (напр. http://127.0.0.1:4443)",
            "可选自定义/模拟器地址（如 http://127.0.0.1:4443）",
        ),
        "SSH alias from ~/.ssh/config or hostname" => (
            "Алиас из ~/.ssh/config или имє хоста",
            "~/.ssh/config 中的别名或主机名",
        ),

        // --- Config Integrity Dialog ---
        "Config Integrity Warning" => ("Предупрєждење о цєлости конфигурације", "配置完整性警告"),
        "Workspace config check failed" => ("Провєрка конфигурације рабочего пространства не удала се", "工作区配置检查失败"),
        "OK (Use Fresh Workspace)" => ("OK (Нове рабоче пространство)", "确定（使用新工作区）"),

        // --- Common Buttons & Controls ---
        "Apply" => ("Примєнити", "应用"),
        "Auto-detect" => ("Авто-поиск", "自动检测"),
        "Back" => ("Назад", "返回"),
        "< Back" => ("< Назад", "< 返回"),
        "Browse" => ("Обзор", "浏览"),
        "Cancel" => ("Отмєнити", "取消"),
        "Clear" => ("Очистити", "清除"),
        "Clear All" => ("Очистити всє", "全部清除"),
        "Close" => ("Затворити", "关闭"),
        "Connect" => ("Подкључити", "连接"),
        "Create" => ("Створити", "创建"),
        "Delete" => ("Удалити", "删除"),
        "Details..." => ("Подробности...", "详情..."),
        "Edit" => ("Уредити", "编辑"),
        "Go" => ("Перејти", "前往"),
        "Open" => ("Отворити", "打开"),
        "Pick" => ("Выбрати", "选择"),
        "Pick..." => ("Выбрати...", "选择..."),
        "Refresh" => ("Обновити", "刷新"),
        "Reload" => ("Перечитати", "重新加载"),
        "Remove" => ("Удалити", "移除"),
        "Reset" => ("Повратити", "重置"),
        "Save" => ("Схранити", "保存"),
        "Search..." => ("Искати...", "搜索..."),
        "Stop" => ("Стоп", "停止"),
        "Up" => ("Вверх", "上级"),
        "Xline" => ("Крослајн", "联络线"),
        "Anonymous / Public" => ("Анонимно / Публично", "匿名 / 公开访问"),
        "Skip Signature" => ("Без подписи", "跳过签名"),
        "Open in Workspace" => ("Отворити у пространству", "在工作区中打开"),
        "Save & Connect" => ("Схранити и подкључити", "保存并连接"),
        "Test Connection" => ("Тест везы", "测试连接"),
        "Disconnect" => ("Откључити", "断开连接"),
        "Default" => ("Стандартно", "默认"),
        "Reset to Default" => ("Повратити к стандарту", "恢复默认"),
        "Reset File" => ("Повратити фајл", "重置文件"),
        "Scan Headers" => ("Сканировати заглавја", "扫描道头"),
        "Update" => ("Обновити", "更新"),
        "Create 4D Animation" => ("Створити 4D анимацију", "创建 4D 动画"),
        "Edit 4D Animation" => ("Уредити 4D анимацију", "编辑 4D 动画"),
        "Save Changes" => ("Схранити измєнења", "保存更改"),
        "Compute & Add" => ("Вычислити и додати", "计算并添加"),
        "No active filters" => ("Нєма активных фильтров", "无活动筛选条件"),
        "Ready" => ("Готово", "就绪"),

        // --- Additional UI strings (Viewport, 1D Trace, Sidebar, Dialogs, Remote, Views, Storage) ---
        "Empty" => ("Пусто", "空"),
        "None" => ("Нєма", "无"),
        "Remote" => ("Удаљено", "远程"),
        "Headers" => ("Заглавја", "道头"),
        "Toggle Sidebar" => ("Показати/скрыти бочну панељ", "切换侧边栏"),
        "Settings" => ("Настројкы", "设置"),
        "Ruler" => ("Линејка", "标尺"),
        "True Aspect (1:1)" => ("Точне пропорције (1:1)", "真实比例 (1:1)"),
        "Show Colorbar" => ("Показати шкалу барв", "显示色标"),
        "Show Z-Lines" => ("Показати линије Z", "显示 Z 轴线"),
        "Show Header Plot" => ("Показати график заглавја", "显示道头曲线"),
        "Next slice" => ("Слєдучи срєз", "下一张切片"),
        "Previous slice" => ("Предыдучи срєз", "上一张切片"),
        "Link this window's slice & zoom with other linked windows" => (
            "Свєзати срєз и масштаб того окна с другими свєзаными окнами",
            "将此窗口的切片和缩放与其他联动窗口同步",
        ),
        "Opacity" => ("Прозрачность", "不透明度"),
        "Split" => ("Раздел", "分割位置"),
        "Vert" => ("Верт.", "垂直"),
        "Horiz" => ("Гориз.", "水平"),
        "Grid" => ("Сєтка", "网格"),
        "Remove from window" => ("Уклонити из окна", "从窗口移除"),
        "Move layer earlier (A)" => ("Перемєстити слој выше (A)", "上移图层 (A)"),
        "Move layer later (B)" => ("Перемєстити слој ниже (B)", "下移图层 (B)"),
        "Rev" => ("Обр.", "反极性"),
        "Dip°" => ("Наклон°", "倾角°"),
        "Off" => ("Сдвиг", "偏移"),
        "Previous iteration" => ("Предыдуча итерација", "上一次迭代"),
        "Next iteration" => ("Слєдуча итерација", "下一次迭代"),
        "Clip Locked" => ("Шкала замрожена", "色标已锁定"),
        "Lock Clip" => ("Замрозити шкалу", "锁定色标"),
        "Loading slice out-of-core..." => ("Загрузка срєза с диска...", "正在核外加载切片..."),
        "Refining..." => ("Уточнење...", "正在细化..."),
        "Loading..." => ("Загрузка...", "正在加载..."),
        "Drag a dataset from Project Objects\nor drop a project folder onto the window" => (
            "Превлєките набор даных из «Објекты пројекта»\nили бросите папку пројекта у окно",
            "从“项目对象”拖放数据集\n或将项目文件夹拖放到窗口中",
        ),
        "Phase Spectrum (deg vs Hz)" => ("Фазовы спектр (deg vs Hz)", "相位谱 (deg vs Hz)"),
        "Remote Explorer — Connect to Remote" => ("Удаљены преглєдач — Подкључење", "远程资源管理器 — 连接远程存储"),
        "Configure SSH / SFTP Connection" => ("Настроити везу SSH / SFTP", "配置 SSH / SFTP 连接"),
        "Configure S3 / S3-Compatible Connection" => ("Настроити везу S3 / S3-совмєстиму", "配置 S3 / S3 兼容连接"),
        "Configure Google Cloud Storage (GCS)" => ("Настроити Google Cloud Storage (GCS)", "配置 Google Cloud Storage (GCS)"),
        "Configure HTTP(S) Storage" => ("Настроити хранилишче HTTP(S)", "配置 HTTP(S) 存储"),
        "Select Remote Folder (SSH / SFTP)" => ("Выбрати удаљену папку (SSH / SFTP)", "选择远程文件夹 (SSH / SFTP)"),
        "Select Remote Folder (S3)" => ("Выбрати удаљену папку (S3)", "选择远程文件夹 (S3)"),
        "Select Remote Folder (GCS)" => ("Выбрати удаљену папку (GCS)", "选择远程文件夹 (GCS)"),
        "Select Remote Folder (HTTP)" => ("Выбрати удаљену папку (HTTP)", "选择远程文件夹 (HTTP)"),
        "Anonymous (skip signing)" => ("Анонимно (без подписи)", "匿名访问（跳过签名）"),
        "Re-scan opened local or remote folder for new datasets" => (
            "Повторно сканировати отворену папку на нове наборы даных",
            "重新扫描已打开的本地或远程文件夹以发现新数据集",
        ),
        "Open 4D animation in active window" => ("Отворити 4D анимацију у активном окну", "在当前窗口打开 4D 动画"),
        "Edit 4D animation" => ("Уредити 4D анимацију", "编辑 4D 动画"),
        "Create Temporary Diff Object" => ("Створити врєменны објект разницы", "创建临时差值对象"),
        "RAM Budget" => ("Лимит RAM", "内存缓存上限"),
        "Disk Budget" => ("Лимит диска", "磁盘缓存上限"),
        "New 4D Animation" => ("Нова 4D Анимација", "新建 4D 动画"),
        "Append as next frame" => ("Додати како слєдучи кадр", "追加为下一帧"),
        "Move frame up" => ("Поднјати кадр вверх", "上移帧"),
        "Move frame down" => ("Спустити кадр вниз", "下移帧"),
        "Remove frame from animation" => ("Уклонити кадр из анимације", "从动画移除帧"),
        "Open Local Folder or click Remote (Cmd+Shift+O), or drop a folder" => (
            "Отворите локалну папку, кликните «Удаљено» (Cmd+Shift+O) или превлєките папку",
            "打开本地文件夹、点击“远程”(Cmd+Shift+O)，或拖放文件夹到此处",
        ),
        "Reset all workspace settings to defaults." => (
            "Всє настројкы рабочего пространства поврачене к стандарту.",
            "已将所有工作区设置重置为默认值。",
        ),
        "Closed remote connection." => ("Удаљена веза затворена.", "已关闭远程连接。"),
        "Cancelled remote folder scan." => ("Сканировање удаљеној папкы отмєнено.", "已取消远程文件夹扫描。"),

        // --- Views (Headers, Geometry, Filters, DSP) ---
        "No trace geometry loaded." => ("Геометрија трас не загружена.", "未加载地震道观测系统。"),
        "Window (ms)" => ("Окно (ms)", "时窗 (ms)"),
        "Rescan Headers" => ("Пересканировати заглавја", "重新扫描道头"),
        "Scan All Headers" => ("Сканировати всє заглавја", "扫描全部道头"),
        "Auto (detect)" => ("Авто (опредељење)", "自动（检测）"),
        "Inline byte:" => ("Бајт инлајна:", "主测线字节："),
        "Crossline byte:" => ("Бајт крослајна:", "联络线字节："),
        "Byte position (1–240) in the 240-byte trace header where the inline number is stored. Standard: 189." => (
            "Позиција бајта (1–240) у 240-бајтном заглавју трасы за број инлајна. Стандарт: 189.",
            "240 字节道头中存储主测线号 (Inline) 的字节位置（1–240）。标准位置：189。",
        ),
        "Byte position (1–240) in the 240-byte trace header where the crossline number is stored. Standard: 193." => (
            "Позиција бајта (1–240) у 240-бајтном заглавју трасы за број крослајна. Стандарт: 193.",
            "240 字节道头中存储联络线号 (Crossline) 的字节位置（1–240）。标准位置：193。",
        ),
        "Detect automatically" => ("Определити автоматически", "自动检测"),
        "No 3D grid found automatically — enter byte positions manually or check byte order." => (
            "3D-сєтка не најдена автоматически — введите позиције бајтов ручно или провєрите порядок бајтов.",
            "未能自动检测到 3D 网格 — 请手动输入字节位置或检查字节序。",
        ),
        "Standard (189 / 193)" => ("Стандарт (189 / 193)", "标准 (189 / 193)"),
        "Inline:" => ("Инлајн:", "主测线："),
        "Inline byte location and integer width (int32 or int16)." => (
            "Позиција бајта инлајна и ширина цєлога (int32 или int16).",
            "主测线字节位置与整数位宽（int32 或 int16）。",
        ),
        "Crossline:" => ("Крослајн:", "联络线："),
        "Crossline byte location and integer width (int32 or int16)." => (
            "Позиција бајта крослајна и ширина цєлога (int32 или int16).",
            "联络线字节位置与整数位宽（int32 或 int16）。",
        ),
        "CDP X:" => ("CDP X:", "CDP X："),
        "CDP X coordinate byte location (standard: 181, int32)." => (
            "Позиција бајта координаты CDP X (стандарт: 181, int32).",
            "CDP X 坐标字节位置（标准：181，int32）。",
        ),
        "CDP Y:" => ("CDP Y:", "CDP Y："),
        "CDP Y coordinate byte location (standard: 185, int32)." => (
            "Позиција бајта координаты CDP Y (стандарт: 185, int32).",
            "CDP Y 坐标字节位置（标准：185，int32）。",
        ),
        "Coord scalar:" => ("Скаљар координат:", "坐标比例因子："),
        "Coordinate scalar byte location (standard: 71, int16)." => (
            "Позиција бајта скаљара координат (стандарт: 71, int16).",
            "坐标比例因子字节位置（标准：71，int16）。",
        ),
        "Apply & Reopen" => ("Примєнити и переотворити", "应用并重新打开"),
        "Reset to auto / standard" => ("Повратити к авто / стандарту", "恢复自动 / 标准设置"),
        "Trace" => ("Траса", "道"),
        "Seq" => ("Број", "序号"),
        "Offset" => ("Вынос", "偏移距"),
        "Elev" => ("Высота", "高程"),

        // --- Storage & Backend Labels ---
        "Auto (mmap)" => ("Авто (mmap)", "自动 (mmap)"),
        "Chunked pread (Lustre/NFS)" => ("Блочны pread (Lustre/NFS)", "分块 pread (Lustre/NFS)"),
        "Regular O(1)" => ("Регуљарна O(1)", "规则网格 O(1)"),
        "Irregular (2D fallback)" => ("Нерегуљарна (2D режим)", "不规则网格（2D 回退）"),
        "Derived" => ("Изведены", "派生数据体"),
        "First trace" => ("Перва траса", "首道"),
        "Mean stack" => ("Срєдње сумировање", "均值叠加"),
        "Dimensions" => ("Размєры", "维度"),
        "Sample Step (dt)" => ("Шаг отсчета (dt)", "采样间隔 (dt)"),
        "Start Time (t0)" => ("Начаљно врєме (t0)", "起始时间 (t0)"),
        "Amplitude Range" => ("Дијапазон амплитуд", "振幅范围"),
        "Disk" => ("Диск", "磁盘"),
        "Net" => ("Мрєжа", "网络"),
        "Hit" => ("Попадања", "命中率"),
        _ => return None,
    })
}

pub fn tr_workspace(n: usize) -> String {
    match current_language() {
        Language::En => format!("Workspace {n}"),
        Language::Isv => format!("Рабоче пространство {n}"),
        Language::ZhCn => format!("工作区 {n}"),
    }
}

pub fn tr_version(ver: &str) -> String {
    match current_language() {
        Language::En => format!("Version {ver}"),
        Language::Isv => format!("Версија {ver}"),
        Language::ZhCn => format!("版本 {ver}"),
    }
}

pub fn tr_page(page: usize, total: usize) -> String {
    match current_language() {
        Language::En => format!("Page {page}/{total}"),
        Language::Isv => format!("Страница {page}/{total}"),
        Language::ZhCn => format!("第 {page}/{total} 页"),
    }
}

pub fn tr_frames(n: usize) -> String {
    match current_language() {
        Language::En => format!("Frames ({n})"),
        Language::Isv => format!("Кадры ({n})"),
        Language::ZhCn => format!("帧 ({n})"),
    }
}

pub fn tr_open_files(shown: usize, total: usize) -> String {
    match current_language() {
        Language::En => format!("Open Files ({shown}/{total})"),
        Language::Isv => format!("Отворене фајлы ({shown}/{total})"),
        Language::ZhCn => format!("已打开文件 ({shown}/{total})"),
    }
}

pub fn tr_frame_of(cur: usize, total: usize, name: &str) -> String {
    match current_language() {
        Language::En => format!("Frame {cur}/{total} — {name}"),
        Language::Isv => format!("Кадр {cur}/{total} — {name}"),
        Language::ZhCn => format!("帧 {cur}/{total} — {name}"),
    }
}

pub fn tr_trace_values(ti: usize) -> String {
    match current_language() {
        Language::En => format!("Trace #{ti} Values"),
        Language::Isv => format!("Значења трасы #{ti}"),
        Language::ZhCn => format!("第 #{ti} 道采样值"),
    }
}

pub fn tr_structure_hierarchy(kind: &str) -> String {
    match current_language() {
        Language::En => format!("{kind} Structure & Hierarchy"),
        Language::Isv => format!("Структура и хијерархија {kind}"),
        Language::ZhCn => format!("{kind} 结构与层级"),
    }
}

pub fn tr_scanning_opening(jobs: usize) -> String {
    match current_language() {
        Language::En => format!("Scanning & opening ({jobs} job(s))..."),
        Language::Isv => format!("Сканировање и отварање ({jobs} задањ)..."),
        Language::ZhCn => format!("正在扫描并打开（{jobs} 个任务）..."),
    }
}

pub fn tr_traces_active(active: usize, total: usize, max_fold: usize) -> String {
    match current_language() {
        Language::En => format!("Traces: {active} / {total} active  |  Max fold: {max_fold}"),
        Language::Isv => format!("Трасы: {active} / {total} активных  |  Макс. кратность: {max_fold}"),
        Language::ZhCn => format!("地震道：{active} / {total} 有效  |  最大覆盖次数：{max_fold}"),
    }
}

pub fn tr_current_dt(dt_ms: f32, samples: usize) -> String {
    match current_language() {
        Language::En => format!("Current dt: {dt_ms:.2} ms  ({samples} samples)"),
        Language::Isv => format!("Текучи dt: {dt_ms:.2} ms  ({samples} отсчетов)"),
        Language::ZhCn => format!("当前采样间隔 dt：{dt_ms:.2} ms（{samples} 个采样点）"),
    }
}

pub fn tr_1d_trace_title(win_id: usize, vol_name: &str, trc_lbl: i32) -> String {
    match current_language() {
        Language::En => format!("1D Trace — Win #{win_id}: {vol_name} (Trc {trc_lbl})"),
        Language::Isv => format!("1D Траса — Окно #{win_id}: {vol_name} (Тр. {trc_lbl})"),
        Language::ZhCn => format!("1D 地震道 — 窗口 #{win_id}：{vol_name}（道 {trc_lbl}）"),
    }
}

pub fn tr_header_filters_fold(fold: usize) -> String {
    match current_language() {
        Language::En => format!("Header Filters (Fold {fold})"),
        Language::Isv => format!("Фильтры заглавјев (Кратность {fold})"),
        Language::ZhCn => format!("道头筛选（覆盖次数 {fold}）"),
    }
}

pub fn tr_header_filters_title(name: &str) -> String {
    match current_language() {
        Language::En => format!("Header Filters — {name}"),
        Language::Isv => format!("Фильтры заглавјев — {name}"),
        Language::ZhCn => format!("道头筛选 — {name}"),
    }
}

pub fn tr_4d_animations_header(count: usize) -> String {
    match current_language() {
        Language::En => format!("4D Animations ({count})"),
        Language::Isv => format!("4D Анимације ({count})"),
        Language::ZhCn => format!("4D 动画 ({count})"),
    }
}

pub fn tr_n_frames(count: usize) -> String {
    match current_language() {
        Language::En => format!("{count} frames"),
        Language::Isv => format!("{count} кадров"),
        Language::ZhCn => format!("{count} 帧"),
    }
}

pub fn tr_edit_4d_title(name: &str) -> String {
    match current_language() {
        Language::En => format!("Edit 4D Animation — {name}"),
        Language::Isv => format!("Уредити 4D анимацију — {name}"),
        Language::ZhCn => format!("编辑 4D 动画 — {name}"),
    }
}

pub fn tr_remove_from_win_confirm(obj_name: &str, wid: usize) -> String {
    match current_language() {
        Language::En => format!("Remove \"{obj_name}\" from Window #{wid}?"),
        Language::Isv => format!("Уклонити «{obj_name}» из окна #{wid}?"),
        Language::ZhCn => format!("确定从窗口 #{wid} 中移除“{obj_name}”吗？"),
    }
}

pub fn tr_quick_connect(q: &str) -> String {
    match current_language() {
        Language::En => format!("Quick Connect: {q}"),
        Language::Isv => format!("Быстро подкључење: {q}"),
        Language::ZhCn => format!("快速连接：{q}"),
    }
}

pub fn tr_cache_dir(dir: &std::path::Path) -> String {
    match current_language() {
        Language::En => format!("Cache dir: {}", dir.display()),
        Language::Isv => format!("Папка кеша: {}", dir.display()),
        Language::ZhCn => format!("缓存目录：{}", dir.display()),
    }
}

pub fn tr_ram_lru(used_mb: f32, budget_mb: f32, entries: usize, hit_pct: f32) -> String {
    match current_language() {
        Language::En => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} slices, hit {hit_pct:.1}%)"),
        Language::Isv => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} срєзов, попад. {hit_pct:.1}%)"),
        Language::ZhCn => format!("内存 LRU：{used_mb:.1} / {budget_mb:.0} MB（{entries} 个切片，命中率 {hit_pct:.1}%）"),
    }
}

pub fn tr_disk_lru(used_mb: f32, budget_mb: f32, entries: usize) -> String {
    match current_language() {
        Language::En => format!("Disk LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} entries)"),
        Language::Isv => format!("Диск LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} записеј)"),
        Language::ZhCn => format!("磁盘 LRU：{used_mb:.1} / {budget_mb:.0} MB（{entries} 条目）"),
    }
}

pub fn tr_net_stats(net_mb: f32, rate_mb: f32, reqs: u64, active: usize) -> String {
    match current_language() {
        Language::En => format!("Downloaded: {net_mb:.2} MB  |  Rate: {rate_mb:.2} MB/s  |  Requests: {reqs} (active: {active})"),
        Language::Isv => format!("Скачано: {net_mb:.2} MB  |  Скорость: {rate_mb:.2} MB/s  |  Запросы: {reqs} (акт.: {active})"),
        Language::ZhCn => format!("已下载：{net_mb:.2} MB  |  速率：{rate_mb:.2} MB/s  |  请求数：{reqs}（进行中：{active}）"),
    }
}

pub fn tr_detect_banner(name: &str, b_il: u16, b_xl: u16, nx: usize, ny: usize) -> String {
    match current_language() {
        Language::En => format!("{name}: Inline/crossline not found in standard bytes (189/193). Found a 3D grid using bytes {b_il} / {b_xl} (est. {nx} × {ny})."),
        Language::Isv => format!("{name}: Инлајн/крослајн не најдены у стандартных бајтах (189/193). Најдена 3D-сєтка у бајтах {b_il} / {b_xl} (прибл. {nx} × {ny})."),
        Language::ZhCn => format!("{name}：在标准字节（189/193）未找到主/联络测线号。在字节 {b_il} / {b_xl} 检测到 3D 网格（约 {nx} × {ny}）。"),
    }
}

pub fn tr_trace_headers_count(n: usize) -> String {
    match current_language() {
        Language::En => format!("Trace Headers ({n} traces)"),
        Language::Isv => format!("Заглавја трас ({n} трас)"),
        Language::ZhCn => format!("道头列表（{n} 道）"),
    }
}

pub fn tr_coord_index_count(n: usize) -> String {
    match current_language() {
        Language::En => format!("Coordinate & Trace Index ({n} traces)"),
        Language::Isv => format!("Индекс координат и трас ({n} трас)"),
        Language::ZhCn => format!("坐标与地震道索引（{n} 道）"),
    }
}

pub fn tr_indexing_pct(pct: f32) -> String {
    match current_language() {
        Language::En => format!("Indexing {pct:.0}%"),
        Language::Isv => format!("Индексација {pct:.0}%"),
        Language::ZhCn => format!("正在索引 {pct:.0}%"),
    }
}

pub fn tr_varying(summary: &str) -> String {
    match current_language() {
        Language::En => format!("Varying: {summary}"),
        Language::Isv => format!("Перемєнне: {summary}"),
        Language::ZhCn => format!("变化字段：{summary}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_code_roundtrip() {
        for lang in Language::ALL {
            assert_eq!(Language::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Language::from_code("zh"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("isv-cyrl"), Some(Language::Isv));
        assert_eq!(Language::from_code("unknown"), None);
    }

    #[test]
    fn translations_return_non_empty_for_all_languages() {
        let keys = [
            "File",
            "View",
            "Tools",
            "Help",
            "Language",
            "Project Objects",
            "Window Objects",
            "Geometry & Byte Order",
            "Cache & Storage...",
            "4D Animation...",
            "Difference / Norm...",
            "Documentation",
        ];
        for lang in Language::ALL {
            set_language(lang);
            for k in keys {
                let v = tr(k);
                assert!(!v.is_empty(), "empty translation for {k} in {lang:?}");
                if lang != Language::En {
                    assert_ne!(v, k, "missing translation for {k} in {lang:?}");
                }
            }
        }
        set_language(Language::En);
    }

    #[test]
    fn embedded_fonts_render_interslavic_and_chinese_glyphs() {
        use eframe::egui;

        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "noto_sans".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/fonts/NotoSans-Regular.ttf"
            ))),
        );
        fonts.font_data.insert(
            "noto_sans_sc".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/fonts/NotoSansSC-Regular.otf"
            ))),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "noto_sans".to_owned());
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .push("noto_sans_sc".to_owned());
        ctx.set_fonts(fonts);

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts(|f| {
                let font_id = egui::FontId::proportional(14.0);
                let isv_galley = f.layout_no_wrap(
                    "Меджусловјанскы: ј љ њ є".to_owned(),
                    font_id.clone(),
                    egui::Color32::BLACK,
                );
                assert!(isv_galley.size().x > 20.0);

                let zh_galley = f.layout_no_wrap(
                    "简体中文：地震数据浏览器".to_owned(),
                    font_id,
                    egui::Color32::BLACK,
                );
                assert!(zh_galley.size().x > 20.0);
            });
        });
    }
}
