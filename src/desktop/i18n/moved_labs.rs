//! The rows of features that left Labs: General's Indicator section and
//! Add shortcut, and Output's Spoken text and Finished dictations. Also the
//! numbered speakers of meetings saved with the removed Speaker diarization.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Indicator", ["Wskaźnik", "指示器", "インジケーター", "Anzeige", "Indicador", "Індикатор"]),
    ("Indicator style", ["Styl wskaźnika", "指示器样式", "インジケーターのスタイル", "Stil der Anzeige", "Estilo del indicador", "Стиль індикатора"]),
    ("Standard", ["Standardowy", "标准", "標準", "Standard", "Estándar", "Стандартний"]),
    ("Notch", ["Wcięcie ekranu", "刘海", "ノッチ", "Notch", "Muesca", "Виріз екрана"]),
    ("Classic", ["Klasyczny", "经典", "クラシック", "Klassisch", "Clásico", "Класичний"]),
    ("Liquid Glass", ["Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass", "Liquid Glass"]),
    ("Finished dictations", ["Gotowe dyktowania", "完成的听写", "完了した音声入力", "Fertige Diktate", "Dictados terminados", "Готові диктування"]),
    ("Paste", ["Wklej", "粘贴", "ペースト", "Einfügen", "Pegar", "Вставити"]),
    ("Paste and keep on clipboard", ["Wklej i zostaw w schowku", "粘贴并保留在剪贴板", "ペーストしてクリップボードにも残す", "Einfügen und in der Zwischenablage behalten", "Pegar y conservar en el portapapeles", "Вставити й залишити в буфері обміну"]),
    ("Copy only", ["Tylko kopiuj", "仅复制", "コピーのみ", "Nur kopieren", "Solo copiar", "Лише копіювати"]),
    ("Spoken text", ["Tekst mówiony", "口述文本", "話したテキスト", "Gesprochener Text", "Texto hablado", "Мовлений текст"]),
    ("Another key that dictates", ["Kolejny klawisz do dyktowania", "另一个用于听写的按键", "音声入力に使う別のキー", "Eine weitere Taste zum Diktieren", "Otra tecla para dictar", "Ще одна клавіша для диктування"]),
    ("Speaker {}", ["Rozmówca {}", "发言人 {}", "話者 {}", "Sprecher {}", "Interlocutor {}", "Мовець {}"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Indicator", "Indicateur"),
    ("Indicator style", "Style de l'indicateur"),
    ("Standard", "Standard"),
    ("Notch", "Encoche"),
    ("Classic", "Classique"),
    ("Liquid Glass", "Liquid Glass"),
    ("Finished dictations", "Dictées terminées"),
    ("Paste", "Coller"),
    ("Paste and keep on clipboard", "Coller et garder dans le presse-papiers"),
    ("Copy only", "Copier seulement"),
    ("Spoken text", "Texte parlé"),
    ("Another key that dictates", "Une autre touche pour dicter"),
    ("Speaker {}", "Intervenant {}"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Indicator", "Indicador"),
    ("Indicator style", "Estilo do indicador"),
    ("Standard", "Padrão"),
    ("Notch", "Entalhe"),
    ("Classic", "Clássico"),
    ("Liquid Glass", "Liquid Glass"),
    ("Finished dictations", "Ditados concluídos"),
    ("Paste", "Colar"),
    ("Paste and keep on clipboard", "Colar e manter na área de transferência"),
    ("Copy only", "Só copiar"),
    ("Spoken text", "Texto falado"),
    ("Another key that dictates", "Outra tecla para ditar"),
    ("Speaker {}", "Participante {}"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Indicator", "Индикатор"),
    ("Indicator style", "Стиль индикатора"),
    ("Standard", "Стандартный"),
    ("Notch", "Вырез экрана"),
    ("Classic", "Классический"),
    ("Liquid Glass", "Liquid Glass"),
    ("Finished dictations", "Готовые диктовки"),
    ("Paste", "Вставить"),
    ("Paste and keep on clipboard", "Вставить и оставить в буфере обмена"),
    ("Copy only", "Только копировать"),
    ("Spoken text", "Произнесённый текст"),
    ("Another key that dictates", "Ещё одна клавиша для диктовки"),
    ("Speaker {}", "Говорящий {}"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Indicator", "Jelző"),
    ("Indicator style", "Jelző stílusa"),
    ("Standard", "Szokásos"),
    ("Notch", "Kijelzőbevágás"),
    ("Classic", "Klasszikus"),
    ("Liquid Glass", "Liquid Glass"),
    ("Finished dictations", "Kész diktálások"),
    ("Paste", "Beillesztés"),
    ("Paste and keep on clipboard", "Beillesztés és megtartás a vágólapon"),
    ("Copy only", "Csak másolás"),
    ("Spoken text", "Kimondott szöveg"),
    ("Another key that dictates", "Még egy billentyű a diktáláshoz"),
    ("Speaker {}", "{}. beszélő"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Indicator", "Gösterge"),
    ("Indicator style", "Gösterge stili"),
    ("Standard", "Standart"),
    ("Notch", "Çentik"),
    ("Classic", "Klasik"),
    ("Liquid Glass", "Liquid Glass"),
    ("Finished dictations", "Biten dikteler"),
    ("Paste", "Yapıştır"),
    ("Paste and keep on clipboard", "Yapıştır ve panoda tut"),
    ("Copy only", "Yalnızca kopyala"),
    ("Spoken text", "Söylenen metin"),
    ("Another key that dictates", "Dikte için başka bir tuş"),
    ("Speaker {}", "Konuşmacı {}"),
];
