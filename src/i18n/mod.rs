mod es;
mod fr;
mod id;
mod isv;
mod ja;
mod pt;
mod ru;
mod zh_cn;

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    En = 0,
    Isv = 1,
    Ru = 2,
    ZhCn = 3,
    Ja = 4,
    Es = 5,
    Pt = 6,
    Fr = 7,
    Id = 8,
}

impl Language {
    pub const ALL: [Language; 9] = [
        Language::En,
        Language::Ru,
        Language::Isv,
        Language::ZhCn,
        Language::Ja,
        Language::Es,
        Language::Pt,
        Language::Fr,
        Language::Id,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Isv => "isv",
            Language::Ru => "ru",
            Language::ZhCn => "zh-CN",
            Language::Ja => "ja",
            Language::Es => "es",
            Language::Pt => "pt-BR",
            Language::Fr => "fr",
            Language::Id => "id",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Language::En),
            "isv" | "isv-cyrl" | "cu" => Some(Language::Isv),
            "ru" | "ru-ru" => Some(Language::Ru),
            "zh" | "zh-cn" | "zh_cn" | "zh-hans" => Some(Language::ZhCn),
            "ja" | "ja-jp" | "jp" => Some(Language::Ja),
            "es" | "es-es" | "es-419" => Some(Language::Es),
            "pt" | "pt-br" | "pt_br" => Some(Language::Pt),
            "fr" | "fr-fr" => Some(Language::Fr),
            "id" | "id-id" => Some(Language::Id),
            _ => None,
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Isv => "Меджусловјанскы",
            Language::Ru => "Русский",
            Language::ZhCn => "简体中文",
            Language::Ja => "日本語",
            Language::Es => "Español",
            Language::Pt => "Português (BR)",
            Language::Fr => "Français",
            Language::Id => "Bahasa Indonesia",
        }
    }

    pub const fn short_code(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::Isv => "ISV",
            Language::Ru => "RU",
            Language::ZhCn => "中文",
            Language::Ja => "日本語",
            Language::Es => "ES",
            Language::Pt => "PT",
            Language::Fr => "FR",
            Language::Id => "ID",
        }
    }

    pub const fn docs_suffix(self) -> &'static str {
        match self {
            Language::En => "",
            Language::Isv => "cu/",
            Language::Ru => "ru/",
            Language::ZhCn => "zh/",
            Language::Ja => "ja/",
            Language::Es => "es/",
            Language::Pt => "pt/",
            Language::Fr => "fr/",
            Language::Id => "id/",
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => Language::Isv,
            2 => Language::Ru,
            3 => Language::ZhCn,
            4 => Language::Ja,
            5 => Language::Es,
            6 => Language::Pt,
            7 => Language::Fr,
            8 => Language::Id,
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
    let translated = match lang {
        Language::En => return en,
        Language::Isv => isv::lookup(en),
        Language::Ru => ru::lookup(en),
        Language::ZhCn => zh_cn::lookup(en),
        Language::Ja => ja::lookup(en),
        Language::Es => es::lookup(en),
        Language::Pt => pt::lookup(en),
        Language::Fr => fr::lookup(en),
        Language::Id => id::lookup(en),
    };
    translated.unwrap_or(en)
}

pub fn tr_workspace(n: usize) -> String {
    match current_language() {
        Language::En => format!("Workspace {n}"),
        Language::Isv => format!("Рабоче пространство {n}"),
        Language::Ru => format!("Рабочая область {n}"),
        Language::ZhCn => format!("工作区 {n}"),
        Language::Ja => format!("ワークスペース {n}"),
        Language::Es => format!("Espacio de trabajo {n}"),
        Language::Pt => format!("Espaço de trabalho {n}"),
        Language::Fr => format!("Espace de travail {n}"),
        Language::Id => format!("Ruang kerja {n}"),
    }
}

pub fn tr_version(ver: &str) -> String {
    match current_language() {
        Language::En => format!("Version {ver}"),
        Language::Isv => format!("Версија {ver}"),
        Language::Ru => format!("Версия {ver}"),
        Language::ZhCn => format!("版本 {ver}"),
        Language::Ja => format!("バージョン {ver}"),
        Language::Es => format!("Versión {ver}"),
        Language::Pt => format!("Versão {ver}"),
        Language::Fr => format!("Version {ver}"),
        Language::Id => format!("Versi {ver}"),
    }
}

pub fn tr_page(page: usize, total: usize) -> String {
    match current_language() {
        Language::En => format!("Page {page}/{total}"),
        Language::Isv => format!("Страница {page}/{total}"),
        Language::Ru => format!("Стр. {page}/{total}"),
        Language::ZhCn => format!("第 {page}/{total} 页"),
        Language::Ja => format!("ページ {page}/{total}"),
        Language::Es => format!("Página {page}/{total}"),
        Language::Pt => format!("Página {page}/{total}"),
        Language::Fr => format!("Page {page}/{total}"),
        Language::Id => format!("Halaman {page}/{total}"),
    }
}

pub fn tr_frames(n: usize) -> String {
    match current_language() {
        Language::En => format!("Frames ({n})"),
        Language::Isv => format!("Кадры ({n})"),
        Language::Ru => format!("Кадры ({n})"),
        Language::ZhCn => format!("帧 ({n})"),
        Language::Ja => format!("フレーム ({n})"),
        Language::Es => format!("Cuadros ({n})"),
        Language::Pt => format!("Quadros ({n})"),
        Language::Fr => format!("Images ({n})"),
        Language::Id => format!("Frame ({n})"),
    }
}

pub fn tr_open_files(shown: usize, total: usize) -> String {
    match current_language() {
        Language::En => format!("Open Files ({shown}/{total})"),
        Language::Isv => format!("Отворене фајлы ({shown}/{total})"),
        Language::Ru => format!("Открытые файлы ({shown}/{total})"),
        Language::ZhCn => format!("已打开文件 ({shown}/{total})"),
        Language::Ja => format!("開いているファイル ({shown}/{total})"),
        Language::Es => format!("Archivos abiertos ({shown}/{total})"),
        Language::Pt => format!("Arquivos abertos ({shown}/{total})"),
        Language::Fr => format!("Fichiers ouverts ({shown}/{total})"),
        Language::Id => format!("File terbuka ({shown}/{total})"),
    }
}

pub fn tr_frame_of(cur: usize, total: usize, name: &str) -> String {
    match current_language() {
        Language::En => format!("Frame {cur}/{total} — {name}"),
        Language::Isv => format!("Кадр {cur}/{total} — {name}"),
        Language::Ru => format!("Кадр {cur}/{total} — {name}"),
        Language::ZhCn => format!("帧 {cur}/{total} — {name}"),
        Language::Ja => format!("フレーム {cur}/{total} — {name}"),
        Language::Es => format!("Cuadro {cur}/{total} — {name}"),
        Language::Pt => format!("Quadro {cur}/{total} — {name}"),
        Language::Fr => format!("Image {cur}/{total} — {name}"),
        Language::Id => format!("Frame {cur}/{total} — {name}"),
    }
}

pub fn tr_trace_values(ti: usize) -> String {
    match current_language() {
        Language::En => format!("Trace #{ti} Values"),
        Language::Isv => format!("Значења трасы #{ti}"),
        Language::Ru => format!("Значения трассы #{ti}"),
        Language::ZhCn => format!("第 #{ti} 道采样值"),
        Language::Ja => format!("トレース #{ti} の値"),
        Language::Es => format!("Valores de traza #{ti}"),
        Language::Pt => format!("Valores do traço #{ti}"),
        Language::Fr => format!("Valeurs de trace #{ti}"),
        Language::Id => format!("Nilai Trace #{ti}"),
    }
}

pub fn tr_structure_hierarchy(kind: &str) -> String {
    match current_language() {
        Language::En => format!("{kind} Structure & Hierarchy"),
        Language::Isv => format!("Структура и хијерархија {kind}"),
        Language::Ru => format!("Структура и иерархия {kind}"),
        Language::ZhCn => format!("{kind} 结构与层级"),
        Language::Ja => format!("{kind} の構造と階層"),
        Language::Es => format!("Estructura y jerarquía {kind}"),
        Language::Pt => format!("Estrutura e hierarquia {kind}"),
        Language::Fr => format!("Structure et hiérarchie {kind}"),
        Language::Id => format!("Struktur & Hierarki {kind}"),
    }
}

pub fn tr_scanning_opening(jobs: usize) -> String {
    match current_language() {
        Language::En => format!("Scanning & opening ({jobs} job(s))..."),
        Language::Isv => format!("Сканировање и отварање ({jobs} задањ)..."),
        Language::Ru => format!("Сканирование и открытие ({jobs} задач)..."),
        Language::ZhCn => format!("正在扫描并打开（{jobs} 个任务）..."),
        Language::Ja => format!("スキャンして開いています ({jobs} 件)..."),
        Language::Es => format!("Escaneando y abriendo ({jobs} tarea(s))..."),
        Language::Pt => format!("Verificando e abrindo ({jobs} tarefa(s))..."),
        Language::Fr => format!("Analyse et ouverture ({jobs} tâche(s))..."),
        Language::Id => format!("Memindai & membuka ({jobs} tugas)..."),
    }
}

pub fn tr_traces_active(active: usize, total: usize, max_fold: usize) -> String {
    match current_language() {
        Language::En => format!("Traces: {active} / {total} active  |  Max fold: {max_fold}"),
        Language::Isv => format!("Трасы: {active} / {total} активных  |  Макс. кратность: {max_fold}"),
        Language::Ru => format!("Трассы: {active} / {total} активных  |  Макс. кратность: {max_fold}"),
        Language::ZhCn => format!("地震道：{active} / {total} 有效  |  最大覆盖次数：{max_fold}"),
        Language::Ja => format!("トレース：{active} / {total} 有効  |  最大重合数：{max_fold}"),
        Language::Es => format!("Trazas: {active} / {total} activas  |  Pliegue máx.: {max_fold}"),
        Language::Pt => format!("Traços: {active} / {total} ativos  |  Cobertura máx.: {max_fold}"),
        Language::Fr => format!("Traces : {active} / {total} actives  |  Couverture max : {max_fold}"),
        Language::Id => format!("Trace: {active} / {total} aktif  |  Fold maks.: {max_fold}"),
    }
}

pub fn tr_current_dt(dt_ms: f32, samples: usize) -> String {
    match current_language() {
        Language::En => format!("Current dt: {dt_ms:.2} ms  ({samples} samples)"),
        Language::Isv => format!("Текучи dt: {dt_ms:.2} ms  ({samples} отсчетов)"),
        Language::Ru => format!("Текущий dt: {dt_ms:.2} мс  ({samples} отсчётов)"),
        Language::ZhCn => format!("当前采样间隔 dt：{dt_ms:.2} ms（{samples} 个采样点）"),
        Language::Ja => format!("現在の dt: {dt_ms:.2} ms（{samples} サンプル）"),
        Language::Es => format!("dt actual: {dt_ms:.2} ms  ({samples} muestras)"),
        Language::Pt => format!("dt atual: {dt_ms:.2} ms  ({samples} amostras)"),
        Language::Fr => format!("dt actuel : {dt_ms:.2} ms  ({samples} échantillons)"),
        Language::Id => format!("dt saat ini: {dt_ms:.2} ms  ({samples} sampel)"),
    }
}

pub fn tr_1d_trace_title(win_id: usize, vol_name: &str, trc_lbl: i32) -> String {
    match current_language() {
        Language::En => format!("1D Trace — Win #{win_id}: {vol_name} (Trc {trc_lbl})"),
        Language::Isv => format!("1D Траса — Окно #{win_id}: {vol_name} (Тр. {trc_lbl})"),
        Language::Ru => format!("1D Трасса — Окно #{win_id}: {vol_name} (Тр. {trc_lbl})"),
        Language::ZhCn => format!("1D 地震道 — 窗口 #{win_id}：{vol_name}（道 {trc_lbl}）"),
        Language::Ja => format!("1D トレース — ウィンドウ #{win_id}: {vol_name}（トレース {trc_lbl}）"),
        Language::Es => format!("Traza 1D — Ventana #{win_id}: {vol_name} (Trz {trc_lbl})"),
        Language::Pt => format!("Traço 1D — Janela #{win_id}: {vol_name} (Trç {trc_lbl})"),
        Language::Fr => format!("Trace 1D — Fenêtre #{win_id} : {vol_name} (Tr. {trc_lbl})"),
        Language::Id => format!("Trace 1D — Jendela #{win_id}: {vol_name} (Trc {trc_lbl})"),
    }
}

pub fn tr_header_filters_fold(fold: usize) -> String {
    match current_language() {
        Language::En => format!("Header Filters (Fold {fold})"),
        Language::Isv => format!("Фильтры заглавјев (Кратность {fold})"),
        Language::Ru => format!("Фильтры заголовков (Кратность {fold})"),
        Language::ZhCn => format!("道头筛选（覆盖次数 {fold}）"),
        Language::Ja => format!("ヘッダーフィルタ（重合数 {fold}）"),
        Language::Es => format!("Filtros de encabezado (Pliegue {fold})"),
        Language::Pt => format!("Filtros de cabeçalho (Cobertura {fold})"),
        Language::Fr => format!("Filtres d'en-tête (Couverture {fold})"),
        Language::Id => format!("Filter Header (Fold {fold})"),
    }
}

pub fn tr_header_filters_title(name: &str) -> String {
    match current_language() {
        Language::En => format!("Header Filters — {name}"),
        Language::Isv => format!("Фильтры заглавјев — {name}"),
        Language::Ru => format!("Фильтры заголовков — {name}"),
        Language::ZhCn => format!("道头筛选 — {name}"),
        Language::Ja => format!("ヘッダーフィルタ — {name}"),
        Language::Es => format!("Filtros de encabezado — {name}"),
        Language::Pt => format!("Filtros de cabeçalho — {name}"),
        Language::Fr => format!("Filtres d'en-tête — {name}"),
        Language::Id => format!("Filter Header — {name}"),
    }
}

pub fn tr_4d_animations_header(count: usize) -> String {
    match current_language() {
        Language::En => format!("4D Animations ({count})"),
        Language::Isv => format!("4D Анимације ({count})"),
        Language::Ru => format!("4D Анимации ({count})"),
        Language::ZhCn => format!("4D 动画 ({count})"),
        Language::Ja => format!("4D アニメーション ({count})"),
        Language::Es => format!("Animaciones 4D ({count})"),
        Language::Pt => format!("Animações 4D ({count})"),
        Language::Fr => format!("Animations 4D ({count})"),
        Language::Id => format!("Animasi 4D ({count})"),
    }
}

pub fn tr_n_frames(count: usize) -> String {
    match current_language() {
        Language::En => format!("{count} frames"),
        Language::Isv => format!("{count} кадров"),
        Language::Ru => format!("{count} кадров"),
        Language::ZhCn => format!("{count} 帧"),
        Language::Ja => format!("{count} フレーム"),
        Language::Es => format!("{count} cuadros"),
        Language::Pt => format!("{count} quadros"),
        Language::Fr => format!("{count} images"),
        Language::Id => format!("{count} frame"),
    }
}

pub fn tr_edit_4d_title(name: &str) -> String {
    match current_language() {
        Language::En => format!("Edit 4D Animation — {name}"),
        Language::Isv => format!("Уредити 4D анимацију — {name}"),
        Language::Ru => format!("Редактировать 4D анимацию — {name}"),
        Language::ZhCn => format!("编辑 4D 动画 — {name}"),
        Language::Ja => format!("4D アニメーションを編集 — {name}"),
        Language::Es => format!("Editar animación 4D — {name}"),
        Language::Pt => format!("Editar animação 4D — {name}"),
        Language::Fr => format!("Modifier l'animation 4D — {name}"),
        Language::Id => format!("Edit Animasi 4D — {name}"),
    }
}

pub fn tr_remove_from_win_confirm(obj_name: &str, wid: usize) -> String {
    match current_language() {
        Language::En => format!("Remove \"{obj_name}\" from Window #{wid}?"),
        Language::Isv => format!("Уклонити «{obj_name}» из окна #{wid}?"),
        Language::Ru => format!("Удалить «{obj_name}» из окна #{wid}?"),
        Language::ZhCn => format!("确定从窗口 #{wid} 中移除“{obj_name}”吗？"),
        Language::Ja => format!("ウィンドウ #{wid} から「{obj_name}」を削除しますか？"),
        Language::Es => format!("¿Quitar \"{obj_name}\" de la ventana #{wid}?"),
        Language::Pt => format!("Remover \"{obj_name}\" da janela #{wid}?"),
        Language::Fr => format!("Retirer « {obj_name} » de la fenêtre #{wid} ?"),
        Language::Id => format!("Hapus \"{obj_name}\" dari Jendela #{wid}?"),
    }
}

pub fn tr_quick_connect(q: &str) -> String {
    match current_language() {
        Language::En => format!("Quick Connect: {q}"),
        Language::Isv => format!("Быстро подкључење: {q}"),
        Language::Ru => format!("Быстрое подключение: {q}"),
        Language::ZhCn => format!("快速连接：{q}"),
        Language::Ja => format!("クイック接続: {q}"),
        Language::Es => format!("Conexión rápida: {q}"),
        Language::Pt => format!("Conexão rápida: {q}"),
        Language::Fr => format!("Connexion rapide : {q}"),
        Language::Id => format!("Koneksi Cepat: {q}"),
    }
}

pub fn tr_cache_dir(dir: &std::path::Path) -> String {
    match current_language() {
        Language::En => format!("Cache dir: {}", dir.display()),
        Language::Isv => format!("Папка кеша: {}", dir.display()),
        Language::Ru => format!("Папка кэша: {}", dir.display()),
        Language::ZhCn => format!("缓存目录：{}", dir.display()),
        Language::Ja => format!("キャッシュディレクトリ: {}", dir.display()),
        Language::Es => format!("Directorio de caché: {}", dir.display()),
        Language::Pt => format!("Diretório de cache: {}", dir.display()),
        Language::Fr => format!("Répertoire de cache : {}", dir.display()),
        Language::Id => format!("Direktori cache: {}", dir.display()),
    }
}

pub fn tr_ram_lru(used_mb: f32, budget_mb: f32, entries: usize, hit_pct: f32) -> String {
    match current_language() {
        Language::En => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} slices, hit {hit_pct:.1}%)"),
        Language::Isv => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} срєзов, попад. {hit_pct:.1}%)"),
        Language::Ru => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} МБ ({entries} срезов, попадания {hit_pct:.1}%)"),
        Language::ZhCn => format!("内存 LRU：{used_mb:.1} / {budget_mb:.0} MB（{entries} 个切片，命中率 {hit_pct:.1}%）"),
        Language::Ja => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB（{entries} スライス、ヒット率 {hit_pct:.1}%）"),
        Language::Es => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} cortes, aciertos {hit_pct:.1}%)"),
        Language::Pt => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} seções, acertos {hit_pct:.1}%)"),
        Language::Fr => format!("RAM LRU : {used_mb:.1} / {budget_mb:.0} Mo ({entries} coupes, succès {hit_pct:.1}%)"),
        Language::Id => format!("RAM LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} irisan, hit {hit_pct:.1}%)"),
    }
}

pub fn tr_disk_lru(used_mb: f32, budget_mb: f32, entries: usize) -> String {
    match current_language() {
        Language::En => format!("Disk LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} entries)"),
        Language::Isv => format!("Диск LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} записеј)"),
        Language::Ru => format!("Диск LRU: {used_mb:.1} / {budget_mb:.0} МБ ({entries} записей)"),
        Language::ZhCn => format!("磁盘 LRU：{used_mb:.1} / {budget_mb:.0} MB（{entries} 条目）"),
        Language::Ja => format!("ディスク LRU: {used_mb:.1} / {budget_mb:.0} MB（{entries} 件）"),
        Language::Es => format!("Disco LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} entradas)"),
        Language::Pt => format!("Disco LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} entradas)"),
        Language::Fr => format!("Disque LRU : {used_mb:.1} / {budget_mb:.0} Mo ({entries} entrées)"),
        Language::Id => format!("Disk LRU: {used_mb:.1} / {budget_mb:.0} MB ({entries} entri)"),
    }
}

pub fn tr_net_stats(net_mb: f32, rate_mb: f32, reqs: u64, active: usize) -> String {
    match current_language() {
        Language::En => format!("Downloaded: {net_mb:.2} MB  |  Rate: {rate_mb:.2} MB/s  |  Requests: {reqs} (active: {active})"),
        Language::Isv => format!("Скачано: {net_mb:.2} MB  |  Скорость: {rate_mb:.2} MB/s  |  Запросы: {reqs} (акт.: {active})"),
        Language::Ru => format!("Загружено: {net_mb:.2} МБ  |  Скорость: {rate_mb:.2} МБ/с  |  Запросы: {reqs} (акт.: {active})"),
        Language::ZhCn => format!("已下载：{net_mb:.2} MB  |  速率：{rate_mb:.2} MB/s  |  请求数：{reqs}（进行中：{active}）"),
        Language::Ja => format!("ダウンロード済: {net_mb:.2} MB  |  速度: {rate_mb:.2} MB/s  |  リクエスト: {reqs}（実行中: {active}）"),
        Language::Es => format!("Descargado: {net_mb:.2} MB  |  Tasa: {rate_mb:.2} MB/s  |  Solicitudes: {reqs} (activas: {active})"),
        Language::Pt => format!("Baixado: {net_mb:.2} MB  |  Taxa: {rate_mb:.2} MB/s  |  Requisições: {reqs} (ativas: {active})"),
        Language::Fr => format!("Téléchargé : {net_mb:.2} Mo  |  Débit : {rate_mb:.2} Mo/s  |  Requêtes : {reqs} (actives : {active})"),
        Language::Id => format!("Diunduh: {net_mb:.2} MB  |  Kecepatan: {rate_mb:.2} MB/s  |  Permintaan: {reqs} (aktif: {active})"),
    }
}

pub fn tr_detect_banner(name: &str, b_il: u16, b_xl: u16, nx: usize, ny: usize) -> String {
    match current_language() {
        Language::En => format!("{name}: Inline/crossline not found in standard bytes (189/193). Found a 3D grid using bytes {b_il} / {b_xl} (est. {nx} × {ny})."),
        Language::Isv => format!("{name}: Инлајн/крослајн не најдены у стандартных бајтах (189/193). Најдена 3D-сєтка у бајтах {b_il} / {b_xl} (прибл. {nx} × {ny})."),
        Language::Ru => format!("{name}: Инлайн/кросслайн не найдены в стандартных байтах (189/193). Обнаружена 3D-сетка в байтах {b_il} / {b_xl} (прибл. {nx} × {ny})."),
        Language::ZhCn => format!("{name}：在标准字节（189/193）未找到主/联络测线号。在字节 {b_il} / {b_xl} 检测到 3D 网格（约 {nx} × {ny}）。"),
        Language::Ja => format!("{name}: 標準バイト (189/193) にインライン/クロスラインが見つかりませんでした。バイト {b_il} / {b_xl} で 3D グリッドを検出しました（約 {nx} × {ny}）。"),
        Language::Es => format!("{name}: Inline/crossline no encontrados en bytes estándar (189/193). Se detectó una malla 3D en bytes {b_il} / {b_xl} (est. {nx} × {ny})."),
        Language::Pt => format!("{name}: Inline/crossline não encontrados nos bytes padrão (189/193). Grade 3D detectada nos bytes {b_il} / {b_xl} (est. {nx} × {ny})."),
        Language::Fr => format!("{name} : Inline/crossline introuvables aux octets standard (189/193). Grille 3D détectée aux octets {b_il} / {b_xl} (est. {nx} × {ny})."),
        Language::Id => format!("{name}: Inline/crossline tidak ditemukan pada byte standar (189/193). Grid 3D terdeteksi pada byte {b_il} / {b_xl} (est. {nx} × {ny})."),
    }
}

pub fn tr_trace_headers_count(n: usize) -> String {
    match current_language() {
        Language::En => format!("Trace Headers ({n} traces)"),
        Language::Isv => format!("Заглавја трас ({n} трас)"),
        Language::Ru => format!("Заголовки трасс ({n} трасс)"),
        Language::ZhCn => format!("道头列表（{n} 道）"),
        Language::Ja => format!("トレースヘッダー（{n} トレース）"),
        Language::Es => format!("Encabezados de traza ({n} trazas)"),
        Language::Pt => format!("Cabeçalhos de traço ({n} traços)"),
        Language::Fr => format!("En-têtes de traces ({n} traces)"),
        Language::Id => format!("Header Trace ({n} trace)"),
    }
}

pub fn tr_coord_index_count(n: usize) -> String {
    match current_language() {
        Language::En => format!("Coordinate & Trace Index ({n} traces)"),
        Language::Isv => format!("Индекс координат и трас ({n} трас)"),
        Language::Ru => format!("Индекс координат и трасс ({n} трасс)"),
        Language::ZhCn => format!("坐标与地震道索引（{n} 道）"),
        Language::Ja => format!("座標・トレース索引（{n} トレース）"),
        Language::Es => format!("Índice de coordenadas y trazas ({n} trazas)"),
        Language::Pt => format!("Índice de coordenadas e traços ({n} traços)"),
        Language::Fr => format!("Index des coordonnées et traces ({n} traces)"),
        Language::Id => format!("Indeks Koordinat & Trace ({n} trace)"),
    }
}

pub fn tr_indexing_pct(pct: f32) -> String {
    match current_language() {
        Language::En => format!("Indexing {pct:.0}%"),
        Language::Isv => format!("Индексација {pct:.0}%"),
        Language::Ru => format!("Индексация {pct:.0}%"),
        Language::ZhCn => format!("正在索引 {pct:.0}%"),
        Language::Ja => format!("インデックス作成中 {pct:.0}%"),
        Language::Es => format!("Indexando {pct:.0}%"),
        Language::Pt => format!("Indexando {pct:.0}%"),
        Language::Fr => format!("Indexation {pct:.0}%"),
        Language::Id => format!("Mengindeks {pct:.0}%"),
    }
}

pub fn tr_varying(summary: &str) -> String {
    match current_language() {
        Language::En => format!("Varying: {summary}"),
        Language::Isv => format!("Перемєнне: {summary}"),
        Language::Ru => format!("Переменные: {summary}"),
        Language::ZhCn => format!("变化字段：{summary}"),
        Language::Ja => format!("変化する項目: {summary}"),
        Language::Es => format!("Variables: {summary}"),
        Language::Pt => format!("Variáveis: {summary}"),
        Language::Fr => format!("Variables : {summary}"),
        Language::Id => format!("Bervariasi: {summary}"),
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
        assert_eq!(Language::from_code("pt"), Some(Language::Pt));
        assert_eq!(Language::from_code("jp"), Some(Language::Ja));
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
            "Open Local Folder...",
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
    fn embedded_fonts_render_interslavic_chinese_and_japanese_glyphs() {
        use eframe::egui;

        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "noto_sans".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/fonts/NotoSans-Regular.ttf"
            ))),
        );
        fonts.font_data.insert(
            "noto_sans_sc".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/fonts/NotoSansSC-Regular.otf"
            ))),
        );
        fonts.font_data.insert(
            "noto_sans_jp".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/fonts/NotoSansJP-Regular.otf"
            ))),
        );
        let prop = fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap();
        prop.insert(0, "noto_sans".to_owned());
        prop.push("noto_sans_sc".to_owned());
        prop.push("noto_sans_jp".to_owned());
        ctx.set_fonts(fonts);

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts(|f| {
                let font_id = egui::FontId::proportional(14.0);
                for sample in [
                    "Меджусловјанскы: ј љ њ є",
                    "Русский: сейсмический просмотрщик",
                    "简体中文：地震数据浏览器",
                    "日本語：地震データビューア（ひらがな・カタカナ）",
                    "Español / Português / Français: áéíóúñçãõê",
                ] {
                    let g = f.layout_no_wrap(
                        sample.to_owned(),
                        font_id.clone(),
                        egui::Color32::BLACK,
                    );
                    assert!(g.size().x > 20.0, "zero-width layout for {sample}");
                }
            });
        });
    }
}
