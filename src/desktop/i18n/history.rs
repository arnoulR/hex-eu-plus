//! History's strings, keyed by the English source string like [`super::TRANSLATIONS`].

/// The strings by their English source, in the six columns of
/// [`super::TRANSLATIONS`]: Polish, Chinese (Simplified), Japanese, German,
/// Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Dictations", ["Dyktowania", "听写", "音声入力", "Diktate", "Dictados", "Диктування"]),
    ("Type", ["Typ", "类型", "種類", "Typ", "Tipo", "Тип"]),
    ("Clear dictation history…", ["Wyczyść historię dyktowania…", "清除听写历史记录…", "音声入力履歴を消去…", "Diktatverlauf löschen…", "Borrar historial de dictados…", "Очистити історію диктування…"]),
    ("Words", ["Słowa", "字词", "単語", "Wörter", "Palabras", "Слова"]),
    ("Words per minute", ["Słowa na minutę", "每分钟字词", "毎分の単語数", "Wörter pro Minute", "Palabras por minuto", "Слів за хвилину"]),
    ("Daily streak", ["Seria dni", "连续天数", "連続日数", "Tage in Folge", "Días seguidos", "Днів поспіль"]),
    ("Top apps", ["Najczęstsze aplikacje", "常用应用", "よく使うアプリ", "Häufigste Apps", "Apps principales", "Найчастіші програми"]),
    ("Time saved", ["Zaoszczędzony czas", "节省的时间", "節約できた時間", "Gesparte Zeit", "Tiempo ahorrado", "Зекономлений час"]),
    ("Typing speed", ["Szybkość pisania", "打字速度", "タイピング速度", "Tippgeschwindigkeit", "Velocidad de escritura", "Швидкість друку"]),
    ("Dictations by hour: busiest at {hour}", ["Dyktowania według godziny: najwięcej o {hour}", "按小时听写：最多在 {hour}", "時間帯別の音声入力: 最も多いのは {hour}", "Diktate nach Stunde: am meisten um {hour}", "Dictados por hora: más a las {hour}", "Диктування за годиною: найбільше о {hour}"]),
];
